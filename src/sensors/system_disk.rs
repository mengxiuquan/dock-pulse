// 免管理员权限物理磁盘与外接 USB 硬盘盒实时读写采集器
// 使用原生 kernel32 IOCTL_DISK_PERFORMANCE 与 IOCTL_STORAGE_QUERY_PROPERTY，
// 无需 PDH 性能计数器（零额外内存开销），每 10 秒自动扫描热插拔的外接 USB 硬盘盒。

use std::time::Instant;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::Ioctl::{
    IOCTL_DISK_PERFORMANCE, IOCTL_STORAGE_QUERY_PROPERTY,
};
use windows::Win32::System::IO::DeviceIoControl;

use super::snapshot::{DiskBusKind, DiskDriveMetrics, MetricsSnapshot};
use super::SensorProvider;

const MAX_PROBE_DRIVES: u8 = 8;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct StoragePropertyQuery {
    property_id: u32,
    query_type: u32,
    additional_parameters: [u8; 4],
}

#[derive(Clone, Copy)]
struct TrackedDisk {
    index: u8,
    bus_kind: DiskBusKind,
    name: [u8; 32],
    name_len: u8,
    prev_read: u64,
    prev_write: u64,
    prev_time: Option<Instant>,
}

pub struct SystemDiskProvider {
    drives: Vec<TrackedDisk>,
    rescan_countdown: u8,
}

impl SystemDiskProvider {
    pub fn new() -> Self {
        let mut p = Self {
            drives: Vec::with_capacity(6),
            rescan_countdown: 0,
        };
        p.rescan_drives();
        p
    }

    /// 扫描本机物理磁盘（含内置 NVMe/SATA 及热插拔的外接 USB 硬盘盒）
    fn rescan_drives(&mut self) {
        let old = self.drives.clone();
        self.drives.clear();
        for idx in 0..MAX_PROBE_DRIVES {
            if self.drives.len() >= 6 {
                break;
            }
            let Some((r, w)) = probe_disk_io(idx) else {
                continue;
            };
            let (bus, label) = probe_disk_descriptor(idx);
            let prev = old.iter().find(|d| d.index == idx);
            let mut item = TrackedDisk {
                index: idx,
                bus_kind: bus,
                name: [0; 32],
                name_len: 0,
                prev_read: prev.map_or(r, |d| d.prev_read),
                prev_write: prev.map_or(w, |d| d.prev_write),
                prev_time: prev.and_then(|d| d.prev_time).or_else(|| Some(Instant::now())),
            };
            let mut tmp = DiskDriveMetrics::default();
            tmp.set_name(&label);
            item.name = tmp.name;
            item.name_len = tmp.name_len;
            self.drives.push(item);
        }
    }
}

impl SensorProvider for SystemDiskProvider {
    fn poll(&mut self, out: &mut MetricsSnapshot) {
        if self.rescan_countdown == 0 {
            self.rescan_drives();
            self.rescan_countdown = 10;
        } else {
            self.rescan_countdown -= 1;
        }

        let now = Instant::now();
        let mut sum_read = 0.0f32;
        let mut sum_write = 0.0f32;
        let mut count = 0usize;

        for drv in &mut self.drives {
            let Some((r_bytes, w_bytes)) = probe_disk_io(drv.index) else {
                continue;
            };
            let (mut r_kbps, mut w_kbps) = (0.0f32, 0.0f32);
            if let Some(prev_t) = drv.prev_time {
                let dt = now.duration_since(prev_t).as_secs_f64();
                if dt > 0.05 {
                    r_kbps = (r_bytes.saturating_sub(drv.prev_read) as f64 / 1024.0 / dt) as f32;
                    w_kbps = (w_bytes.saturating_sub(drv.prev_write) as f64 / 1024.0 / dt) as f32;
                }
            }
            drv.prev_read = r_bytes;
            drv.prev_write = w_bytes;
            drv.prev_time = Some(now);

            sum_read += r_kbps;
            sum_write += w_kbps;
            if count < out.disks.len() {
                out.disks[count] = DiskDriveMetrics {
                    index: drv.index,
                    bus_kind: drv.bus_kind,
                    name: drv.name,
                    name_len: drv.name_len,
                    read_kbps: r_kbps,
                    write_kbps: w_kbps,
                    temp_c: None,
                };
                count += 1;
            }
        }

        out.disk_count = count as u8;
        out.disk_read_kbps = sum_read;
        out.disk_write_kbps = sum_write;
    }
}

fn open_physical_drive_readonly(index: u8) -> Option<HANDLE> {
    let path: Vec<u16> = format!("\\\\.\\PhysicalDrive{index}\0").encode_utf16().collect();
    unsafe {
        let handle = CreateFileW(
            PCWSTR(path.as_ptr()),
            0, // 0 访问掩码即可查询磁盘属性与性能计数器，完全免管理员权限
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        )
        .ok()?;
        if handle == INVALID_HANDLE_VALUE {
            None
        } else {
            Some(handle)
        }
    }
}

/// 读取物理磁盘累计读写字节（DISK_PERFORMANCE 前 16 字节为 BytesRead / BytesWritten）
fn probe_disk_io(index: u8) -> Option<(u64, u64)> {
    let handle = open_physical_drive_readonly(index)?;
    let mut buf = [0u8; 128];
    let mut returned = 0u32;
    let ok = unsafe {
        DeviceIoControl(
            handle,
            IOCTL_DISK_PERFORMANCE,
            None,
            0,
            Some(buf.as_mut_ptr() as *mut _),
            buf.len() as u32,
            Some(&mut returned),
            None,
        )
        .is_ok()
    };
    unsafe { let _ = CloseHandle(handle); }
    if !ok || returned < 16 {
        return None;
    }
    let read_bytes = u64::from_le_bytes(buf[0..8].try_into().ok()?);
    let write_bytes = u64::from_le_bytes(buf[8..16].try_into().ok()?);
    Some((read_bytes, write_bytes))
}

/// 读取磁盘总线类型（识别 USB 外接硬盘盒 / NVMe / SATA）及产品型号
fn probe_disk_descriptor(index: u8) -> (DiskBusKind, String) {
    let fallback = (DiskBusKind::Other, format!("Disk {index}"));
    let Some(handle) = open_physical_drive_readonly(index) else {
        return fallback;
    };
    let query = StoragePropertyQuery { property_id: 0, query_type: 0, additional_parameters: [0; 4] };
    let mut buf = [0u8; 512];
    let mut returned = 0u32;
    let ok = unsafe {
        DeviceIoControl(
            handle,
            IOCTL_STORAGE_QUERY_PROPERTY,
            Some(&query as *const _ as *const _),
            std::mem::size_of::<StoragePropertyQuery>() as u32,
            Some(buf.as_mut_ptr() as *mut _),
            buf.len() as u32,
            Some(&mut returned),
            None,
        )
        .is_ok()
    };
    unsafe { let _ = CloseHandle(handle); }
    if !ok || returned < 36 {
        return fallback;
    }
    let bus_type = u32::from_le_bytes(buf[28..32].try_into().unwrap_or([0; 4]));
    let bus_kind = match bus_type {
        7 => DiskBusKind::UsbExternal, // BusTypeUsb（外接 USB 移动硬盘/硬盘盒）
        17 => DiskBusKind::Nvme,       // BusTypeNvme
        11 => DiskBusKind::Sata,       // BusTypeSata
        _ => DiskBusKind::Other,
    };
    let prod_off = u32::from_le_bytes(buf[16..20].try_into().unwrap_or([0; 4])) as usize;
    let name = if prod_off > 0 && prod_off < returned as usize {
        let slice = &buf[prod_off..returned as usize];
        let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
        let text = String::from_utf8_lossy(&slice[..end]).trim().to_string();
        if text.is_empty() { format!("Disk {index}") } else { text }
    } else {
        format!("Disk {index}")
    };
    (bus_kind, name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_physical_drive_probe_no_panic() {
        // 在 Windows 主机上验证普通权限枚举至少不发生 panic（有盘时应能识别）
        let mut p = SystemDiskProvider::new();
        let mut snap = MetricsSnapshot::default();
        p.poll(&mut snap);
        assert!(snap.disk_count <= 6);
    }
}
