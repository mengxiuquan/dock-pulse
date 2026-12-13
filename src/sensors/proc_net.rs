// 按需进程网速排行控制器（零后台常驻开销）
// 仅当用户展开「进程网速」浮层时动态激活：
// - 管理员权限：启动原生 ETW 内核网络追踪获取每进程精确 TCP/UDP KB/s；
// - 普通权限：零强弹 UAC，回退展示活跃 TCP/UDP 联网进程排行并提供一键按需提权。

use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{
    GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use super::proc_net_etw::EtwNetSession;
use super::proc_net_fallback::sample_active_connections;

/// 单个进程的网速/连接排行项
#[derive(Clone, Debug, Default)]
#[allow(dead_code)]
pub struct ProcessNetEntry {
    pub pid: u32,
    pub name: String,
    pub down_kbps: f32,
    pub up_kbps: f32,
    pub tcp_conns: u32,
    pub udp_endpoints: u32,
}

/// 进程网速排行榜快照
#[derive(Clone, Debug, Default)]
#[allow(dead_code)]
pub struct ProcessNetSnapshot {
    pub is_elevated: bool,
    pub etw_active: bool,
    pub entries: Vec<ProcessNetEntry>,
}

/// 按需管理的进程网速监控器
pub struct ProcessNetMonitor {
    elevated: bool,
    etw: Option<EtwNetSession>,
    latest: ProcessNetSnapshot,
}

impl ProcessNetMonitor {
    pub fn new() -> Self {
        let elevated = is_process_elevated();
        Self {
            elevated,
            etw: None,
            latest: ProcessNetSnapshot {
                is_elevated: elevated,
                etw_active: false,
                entries: Vec::new(),
            },
        }
    }

    #[allow(dead_code)]
    pub fn is_elevated(&self) -> bool {
        self.elevated
    }

    /// 浮层展开时按需启动采集
    pub fn activate(&mut self) {
        if self.elevated && self.etw.is_none() {
            self.etw = EtwNetSession::try_start();
        }
        self.refresh();
    }

    /// 浮层收起时立即停止 ETW 并释放全部线程与系统会话句柄
    pub fn deactivate(&mut self) {
        self.etw = None;
        self.latest.etw_active = false;
    }

    /// 每 1 秒刷新一次排行数据（仅在浮层展开时调用）
    pub fn refresh(&mut self) {
        if let Some(etw) = self.etw.as_mut() {
            self.latest = ProcessNetSnapshot {
                is_elevated: true,
                etw_active: true,
                entries: etw.take_ranked_top(6),
            };
        } else {
            self.latest = ProcessNetSnapshot {
                is_elevated: self.elevated,
                etw_active: false,
                entries: sample_active_connections(6),
            };
        }
    }

    pub fn snapshot(&self) -> &ProcessNetSnapshot {
        &self.latest
    }
}

/// 检测当前进程是否拥有管理员权限
pub fn is_process_elevated() -> bool {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut elev = TOKEN_ELEVATION::default();
        let mut ret_len = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            Some(&mut elev as *mut _ as *mut _),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        )
        .is_ok();
        let _ = CloseHandle(token);
        ok && elev.TokenIsElevated != 0
    }
}

/// 用户主动点击「以管理员身份启用精确网速排行」时触发按需 UAC 提权重启
pub fn relaunch_as_admin() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let verb: Vec<u16> = "runas\0".encode_utf16().collect();
    let file: Vec<u16> = format!("{}\0", exe.display()).encode_utf16().collect();
    let args: Vec<u16> = "--elevated-net\0".encode_utf16().collect();
    unsafe {
        let inst = ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(file.as_ptr()),
            PCWSTR(args.as_ptr()),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
        (inst.0 as isize) > 32
    }
}
