// Win32 IP Helper 整机实时上下行网速采集器（免管理员权限，零残留堆内存）
// 过滤软件回环与虚拟过滤层重复接口，每次采集完立即调用 FreeMibTable 释放系统缓冲。

use std::time::Instant;
use windows::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GetIfTable2, MIB_IF_TABLE2,
};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;

use super::snapshot::MetricsSnapshot;
use super::SensorProvider;

const IF_TYPE_SOFTWARE_LOOPBACK: u32 = 24;
const IF_TYPE_TUNNEL: u32 = 131;

pub struct SystemNetProvider {
    prev_in_bytes: u64,
    prev_out_bytes: u64,
    prev_time: Option<Instant>,
}

impl SystemNetProvider {
    pub fn new() -> Self {
        let mut p = Self {
            prev_in_bytes: 0,
            prev_out_bytes: 0,
            prev_time: None,
        };
        if let Some((rx, tx)) = Self::sample_totals() {
            p.prev_in_bytes = rx;
            p.prev_out_bytes = tx;
            p.prev_time = Some(Instant::now());
        }
        p
    }

    fn sample_totals() -> Option<(u64, u64)> {
        unsafe {
            let mut table_ptr: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
            if GetIfTable2(&mut table_ptr).is_err() || table_ptr.is_null() {
                return None;
            }
            let num = (*table_ptr).NumEntries as usize;
            let rows = std::slice::from_raw_parts((*table_ptr).Table.as_ptr(), num);

            let mut total_rx = 0u64;
            let mut total_tx = 0u64;
            for row in rows {
                if row.OperStatus != IfOperStatusUp {
                    continue;
                }
                if row.Type == IF_TYPE_SOFTWARE_LOOPBACK || row.Type == IF_TYPE_TUNNEL {
                    continue;
                }
                // 过滤掉 NDIS 轻量过滤驱动镜像，仅统计真实硬件/有效网卡避免双倍计数
                let flags = row.InterfaceAndOperStatusFlags._bitfield;
                let is_hardware = (flags & 0x01) != 0;
                let is_filter = (flags & 0x02) != 0;
                if is_filter || !is_hardware {
                    continue;
                }
                total_rx = total_rx.saturating_add(row.InOctets);
                total_tx = total_tx.saturating_add(row.OutOctets);
            }

            FreeMibTable(table_ptr as *const _);
            Some((total_rx, total_tx))
        }
    }
}

impl SensorProvider for SystemNetProvider {
    fn poll(&mut self, out: &mut MetricsSnapshot) {
        let Some((rx, tx)) = Self::sample_totals() else {
            return;
        };
        let now = Instant::now();
        if let Some(prev_t) = self.prev_time {
            let dt = now.duration_since(prev_t).as_secs_f64();
            if dt > 0.05 {
                let d_rx = rx.saturating_sub(self.prev_in_bytes);
                let d_tx = tx.saturating_sub(self.prev_out_bytes);
                out.net_down_kbps = (d_rx as f64 / 1024.0 / dt) as f32;
                out.net_up_kbps = (d_tx as f64 / 1024.0 / dt) as f32;
            }
        }
        self.prev_in_bytes = rx;
        self.prev_out_bytes = tx;
        self.prev_time = Some(now);
    }
}
