// 管理员权限下按需启停的原生 ETW 内核网络流量追踪器
// 监听 TCP/UDP 收发内核事件并按 PID 累计上下行字节，浮层关闭时 Drop 自动停会并销毁线程。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Instant;
use windows::core::{GUID, PWSTR};
use windows::Win32::System::Diagnostics::Etw::{
    CloseTrace, ControlTraceW, OpenTraceW, ProcessTrace, StartTraceW, CONTROLTRACE_HANDLE,
    EVENT_RECORD, EVENT_TRACE_CONTROL_STOP, EVENT_TRACE_FLAG_NETWORK_TCPIP,
    EVENT_TRACE_LOGFILEW, EVENT_TRACE_PROPERTIES, EVENT_TRACE_REAL_TIME_MODE,
    PROCESS_TRACE_MODE_EVENT_RECORD, PROCESS_TRACE_MODE_REAL_TIME,
};

use super::proc_net::ProcessNetEntry;
use super::proc_net_fallback::query_process_name;

// 标准内核网络事件 GUID（TCPIP / UDPIP）与会话名
const KERNEL_LOGGER_NAME: &str = "NT Kernel Logger";
const SYSTEM_TRACE_CONTROL_GUID: GUID = GUID::from_u128(0x9e814aad_3204_11d2_9a82_006008a86939);
const TCPIP_EVENT_GUID: GUID = GUID::from_u128(0x9a280ac0_c8e0_11d1_84e2_00c04fb998a2);
const UDPIP_EVENT_GUID: GUID = GUID::from_u128(0xbf3a50c5_a9c9_4988_a005_2df0b7c80f80);

type PidCounters = Arc<Mutex<HashMap<u32, (u64, u64)>>>;

static ACTIVE_COUNTERS: Mutex<Option<PidCounters>> = Mutex::new(None);

pub struct EtwNetSession {
    session_handle: u64,
    trace_handle: u64,
    counters: PidCounters,
    last_sample: Instant,
    name_cache: HashMap<u32, String>,
    worker: Option<JoinHandle<()>>,
}

impl EtwNetSession {
    /// 尝试启动实时内核网络 ETW 会话（仅管理员权限成功，失败返回 None 自动回退）
    pub fn try_start() -> Option<Self> {
        let mut prop_buf = build_trace_properties();
        let name_wide: Vec<u16> = KERNEL_LOGGER_NAME.encode_utf16().chain(std::iter::once(0)).collect();
        let mut session_handle = CONTROLTRACE_HANDLE::default();

        unsafe {
            let props = prop_buf.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES;
            // 若残留同名旧会话先尝试安全清理，或直接启动实时追踪
            let err = StartTraceW(&mut session_handle, PWSTR(name_wide.as_ptr() as *mut _), props);
            if err.0 != 0 && err.0 != 183 {
                return None;
            }
        }

        let counters: PidCounters = Arc::new(Mutex::new(HashMap::new()));
        if let Ok(mut slot) = ACTIVE_COUNTERS.lock() {
            *slot = Some(Arc::clone(&counters));
        }

        let mut logger_name = name_wide;
        let mut logfile = EVENT_TRACE_LOGFILEW::default();
        logfile.LoggerName = PWSTR(logger_name.as_mut_ptr());
        logfile.Anonymous1.ProcessTraceMode = PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD;
        logfile.Anonymous2.EventRecordCallback = Some(etw_event_callback);

        let trace_handle = unsafe { OpenTraceW(&mut logfile) };
        if trace_handle.Value == u64::MAX {
            stop_kernel_trace(session_handle.Value);
            return None;
        }

        let th_val = trace_handle.Value;
        let worker = thread::Builder::new()
            .name("dock-pulse-etw".into())
            .spawn(move || {
                let handles = [windows::Win32::System::Diagnostics::Etw::PROCESSTRACE_HANDLE { Value: th_val }];
                unsafe {
                    let _ = ProcessTrace(&handles, None, None);
                }
            })
            .ok();

        Some(Self {
            session_handle: session_handle.Value,
            trace_handle: trace_handle.Value,
            counters,
            last_sample: Instant::now(),
            name_cache: HashMap::new(),
            worker,
        })
    }

    /// 取出本周期累计的各进程精确下载/上传 KB/s 并排序返回 Top N
    pub fn take_ranked_top(&mut self, limit: usize) -> Vec<ProcessNetEntry> {
        let now = Instant::now();
        let dt = now.duration_since(self.last_sample).as_secs_f64().max(0.2);
        self.last_sample = now;

        let drained = {
            let Ok(mut guard) = self.counters.lock() else {
                return Vec::new();
            };
            std::mem::take(&mut *guard)
        };

        let mut list: Vec<ProcessNetEntry> = drained
            .into_iter()
            .filter(|&(_, (rx, tx))| rx + tx > 0)
            .map(|(pid, (rx, tx))| {
                let name = self
                    .name_cache
                    .entry(pid)
                    .or_insert_with(|| query_process_name(pid))
                    .clone();
                ProcessNetEntry {
                    pid,
                    name,
                    down_kbps: (rx as f64 / 1024.0 / dt) as f32,
                    up_kbps: (tx as f64 / 1024.0 / dt) as f32,
                    tcp_conns: 0,
                    udp_endpoints: 0,
                }
            })
            .collect();

        list.sort_by(|a, b| {
            (b.down_kbps + b.up_kbps)
                .partial_cmp(&(a.down_kbps + a.up_kbps))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        list.truncate(limit);
        list
    }
}

impl Drop for EtwNetSession {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseTrace(windows::Win32::System::Diagnostics::Etw::PROCESSTRACE_HANDLE {
                Value: self.trace_handle,
            });
        }
        stop_kernel_trace(self.session_handle);
        if let Ok(mut slot) = ACTIVE_COUNTERS.lock() {
            *slot = None;
        }
        if let Some(h) = self.worker.take() {
            let _ = h.join();
        }
    }
}

fn build_trace_properties() -> Vec<u8> {
    let base = std::mem::size_of::<EVENT_TRACE_PROPERTIES>();
    let name_bytes = (KERNEL_LOGGER_NAME.len() + 1) * 2;
    let total = base + name_bytes + 64;
    let mut buf = vec![0u8; total];
    unsafe {
        let p = &mut *(buf.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES);
        p.Wnode.BufferSize = total as u32;
        p.Wnode.Guid = SYSTEM_TRACE_CONTROL_GUID;
        p.Wnode.ClientContext = 1; // QPC 高精度时钟
        p.Wnode.Flags = 0x0002_0000; // WNODE_FLAG_TRACED_GUID
        p.EnableFlags = EVENT_TRACE_FLAG_NETWORK_TCPIP;
        p.LogFileMode = EVENT_TRACE_REAL_TIME_MODE;
        p.LoggerNameOffset = base as u32;
    }
    buf
}

fn stop_kernel_trace(handle: u64) {
    let mut prop_buf = build_trace_properties();
    let name_wide: Vec<u16> = KERNEL_LOGGER_NAME.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let _ = ControlTraceW(
            CONTROLTRACE_HANDLE { Value: handle },
            PWSTR(name_wide.as_ptr() as *mut _),
            prop_buf.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES,
            EVENT_TRACE_CONTROL_STOP,
        );
    }
}

unsafe extern "system" fn etw_event_callback(record: *mut EVENT_RECORD) {
    if record.is_null() {
        return;
    }
    let rec = &*record;
    let guid = rec.EventHeader.ProviderId;
    if guid != TCPIP_EVENT_GUID && guid != UDPIP_EVENT_GUID {
        return;
    }
    if rec.UserData.is_null() || rec.UserDataLength < 8 {
        return;
    }
    // 标准 TcpIp/UdpIp TypeGroup 载荷前 8 字节：u32 PID + u32 size
    let data = std::slice::from_raw_parts(rec.UserData as *const u8, 8);
    let pid = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    let size = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as u64;
    let opcode = rec.EventHeader.EventDescriptor.Opcode;
    // Opcode 10/26 = Send (IPv4/IPv6), Opcode 11/27 = Recv (IPv4/IPv6)
    let is_send = matches!(opcode, 10 | 26);
    let is_recv = matches!(opcode, 11 | 27);
    if !is_send && !is_recv {
        return;
    }
    if let Ok(slot) = ACTIVE_COUNTERS.lock() {
        if let Some(counters) = slot.as_ref() {
            if let Ok(mut map) = counters.lock() {
                let entry = map.entry(pid).or_default();
                if is_recv { entry.0 += size; } else { entry.1 += size; }
            }
        }
    }
}
