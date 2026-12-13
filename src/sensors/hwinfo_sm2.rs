// HWiNFO64 共享内存（Global\HWiNFO_SENS_SM2）只读采集器
// 特性：Magic 校验、动态结构步长偏移（兼容不同版本 HWiNFO）、索引缓存 O(1) 读取、
// poll_time 超时自动断开与低频重连热切换。

use std::ffi::c_void;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Memory::{
    MapViewOfFile, OpenFileMappingW, UnmapViewOfFile, FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS,
};

use super::snapshot::{MetricsSnapshot, SourceMask};
use super::SensorProvider;

const HWINFO_MAGIC: u32 = 0x5369_5748; // "HWiS"
const SENSOR_TYPE_TEMP: u32 = 1;
const HEADER_SIZE: usize = 44;

/// HWiNFO64 SM2 共享内存头部解析结果
#[derive(Clone, Copy, Debug)]
struct Sm2Header {
    _magic: u32,
    poll_time: i64,
    reading_offset: usize,
    reading_size: usize,
    reading_count: usize,
}

#[derive(Default)]
struct CachedIndices {
    reading_count: usize,
    cpu_temp_idx: Option<usize>,
    gpu_temp_idx: Option<usize>,
    disk_temp_idx: Option<usize>,
}

struct MappedSm2 {
    handle: HANDLE,
    view: MEMORY_MAPPED_VIEW_ADDRESS,
    mapped_bytes: usize,
}

// SAFETY: 仅由后台单线程传感器采集器持有访问
unsafe impl Send for MappedSm2 {}

impl Drop for MappedSm2 {
    fn drop(&mut self) {
        unsafe {
            let _ = UnmapViewOfFile(self.view);
            let _ = CloseHandle(self.handle);
        }
    }
}

pub struct HwinfoSm2Provider {
    mapped: Option<MappedSm2>,
    cache: CachedIndices,
    last_poll_time: i64,
    stale_ticks: u8,
    retry_countdown: u8,
}

impl HwinfoSm2Provider {
    pub fn new() -> Self {
        Self {
            mapped: None,
            cache: CachedIndices::default(),
            last_poll_time: 0,
            stale_ticks: 0,
            retry_countdown: 0,
        }
    }

    fn try_connect(&mut self) {
        let name: Vec<u16> = "Global\\HWiNFO_SENS_SM2\0".encode_utf16().collect();
        unsafe {
            let Ok(handle) = OpenFileMappingW(FILE_MAP_READ.0, false, PCWSTR(name.as_ptr())) else {
                return;
            };
            // 先映射头部以读取总大小，避免猜测固定长度越界
            let hdr_view = MapViewOfFile(handle, FILE_MAP_READ, 0, 0, HEADER_SIZE);
            if hdr_view.Value.is_null() {
                let _ = CloseHandle(handle);
                return;
            }
            let hdr_slice = std::slice::from_raw_parts(hdr_view.Value as *const u8, HEADER_SIZE);
            let header = parse_header(hdr_slice);
            let _ = UnmapViewOfFile(hdr_view);

            let Some(h) = header else {
                let _ = CloseHandle(handle);
                return;
            };
            let total = h.reading_offset.saturating_add(h.reading_size.saturating_mul(h.reading_count));
            if total == 0 || total > 16 * 1024 * 1024 {
                let _ = CloseHandle(handle);
                return;
            }
            let full_view = MapViewOfFile(handle, FILE_MAP_READ, 0, 0, total);
            if full_view.Value.is_null() {
                let _ = CloseHandle(handle);
                return;
            }
            self.mapped = Some(MappedSm2 { handle, view: full_view, mapped_bytes: total });
            self.cache = CachedIndices::default();
            self.stale_ticks = 0;
        }
    }
}

impl SensorProvider for HwinfoSm2Provider {
    fn poll(&mut self, out: &mut MetricsSnapshot) {
        if self.mapped.is_none() {
            if self.retry_countdown == 0 {
                self.try_connect();
                self.retry_countdown = 10;
            } else {
                self.retry_countdown -= 1;
            }
        }
        let Some(map) = self.mapped.as_ref() else {
            return;
        };
        let bytes = unsafe { std::slice::from_raw_parts(map.view.Value as *const u8, map.mapped_bytes) };
        let Some(hdr) = parse_header(bytes) else {
            self.mapped = None;
            return;
        };

        // 检测 HWiNFO 是否退出停止刷新（连续 6 秒时间戳无变化则断开释放并回退）
        if hdr.poll_time == self.last_poll_time {
            self.stale_ticks = self.stale_ticks.saturating_add(1);
            if self.stale_ticks >= 6 {
                self.mapped = None;
                self.retry_countdown = 10;
                return;
            }
        } else {
            self.last_poll_time = hdr.poll_time;
            self.stale_ticks = 0;
        }

        if self.cache.reading_count != hdr.reading_count {
            self.cache = scan_indices(bytes, hdr);
        }

        let mut any = false;
        if let Some(t) = self.cache.cpu_temp_idx.and_then(|i| read_value_at(bytes, hdr, i)) {
            if (5.0..=140.0).contains(&t) {
                out.cpu_temp_c = Some(t);
                any = true;
            }
        }
        if let Some(t) = self.cache.gpu_temp_idx.and_then(|i| read_value_at(bytes, hdr, i)) {
            if (5.0..=140.0).contains(&t) {
                out.gpu_temp_c = Some(t);
                any = true;
            }
        }
        if let Some(t) = self.cache.disk_temp_idx.and_then(|i| read_value_at(bytes, hdr, i)) {
            if (5.0..=110.0).contains(&t) && out.disk_count > 0 {
                out.disks[0].temp_c = Some(t);
            }
        }
        if any {
            out.sources.set(SourceMask::HWINFO);
        }
    }
}

/// 纯函数解析 SM2 头部（便于离屏单元测试）
fn parse_header(buf: &[u8]) -> Option<Sm2Header> {
    if buf.len() < HEADER_SIZE {
        return None;
    }
    let magic = u32::from_le_bytes(buf[0..4].try_into().ok()?);
    if magic != HWINFO_MAGIC {
        return None;
    }
    let poll_time = i64::from_le_bytes(buf[12..20].try_into().ok()?);
    let reading_offset = u32::from_le_bytes(buf[32..36].try_into().ok()?) as usize;
    let reading_size = u32::from_le_bytes(buf[36..40].try_into().ok()?) as usize;
    let reading_count = u32::from_le_bytes(buf[40..44].try_into().ok()?) as usize;
    // 标准 reading 元素至少需覆盖到 double Value 字段（偏移 284..292）
    if reading_size < 292 || reading_count == 0 {
        return None;
    }
    Some(Sm2Header { _magic: magic, poll_time, reading_offset, reading_size, reading_count })
}

fn scan_indices(buf: &[u8], hdr: Sm2Header) -> CachedIndices {
    let mut cache = CachedIndices { reading_count: hdr.reading_count, ..Default::default() };
    for i in 0..hdr.reading_count {
        let Some(base) = hdr.reading_offset.checked_add(i.checked_mul(hdr.reading_size).unwrap_or(usize::MAX)) else {
            break;
        };
        if base + 292 > buf.len() {
            break;
        }
        let rtype = u32::from_le_bytes(buf[base..base + 4].try_into().unwrap_or([0; 4]));
        if rtype != SENSOR_TYPE_TEMP {
            continue;
        }
        // szLabelOrig 位于偏移 12..140
        let raw_label = &buf[base + 12..base + 140];
        let end = raw_label.iter().position(|&b| b == 0).unwrap_or(raw_label.len());
        let label = String::from_utf8_lossy(&raw_label[..end]).to_ascii_lowercase();

        if cache.cpu_temp_idx.is_none()
            && (label.contains("cpu (tctl/tdie)")
                || label.contains("cpu package")
                || label.contains("cpu die")
                || label == "cpu")
        {
            cache.cpu_temp_idx = Some(i);
        } else if cache.gpu_temp_idx.is_none()
            && (label == "gpu temperature" || label.contains("gpu core"))
        {
            cache.gpu_temp_idx = Some(i);
        } else if cache.disk_temp_idx.is_none()
            && (label.contains("drive temperature") || label.contains("ssd temperature"))
        {
            cache.disk_temp_idx = Some(i);
        }
    }
    cache
}

fn read_value_at(buf: &[u8], hdr: Sm2Header, idx: usize) -> Option<f32> {
    let base = hdr.reading_offset.checked_add(idx.checked_mul(hdr.reading_size)?)?;
    // double Value 位于偏移 284..292（4+4+4 + 128 + 128 + 16 = 284）
    if base + 292 > buf.len() {
        return None;
    }
    let val = f64::from_le_bytes(buf[base + 284..base + 292].try_into().ok()?);
    if val.is_finite() { Some(val as f32) } else { None }
}

// 消除未使用 c_void 警告（供未来结构扩展）
const _: Option<*const c_void> = None;

#[cfg(test)]
mod tests {
    use super::*;

    fn build_mock_sm2(entries: &[(&str, f64)]) -> Vec<u8> {
        let elem_size = 316usize; // 模拟较新版本 HWiNFO 扩展步长
        let offset = 64usize;
        let mut buf = vec![0u8; offset + elem_size * entries.len()];
        buf[0..4].copy_from_slice(&HWINFO_MAGIC.to_le_bytes());
        buf[12..20].copy_from_slice(&1700000001i64.to_le_bytes());
        buf[32..36].copy_from_slice(&(offset as u32).to_le_bytes());
        buf[36..40].copy_from_slice(&(elem_size as u32).to_le_bytes());
        buf[40..44].copy_from_slice(&(entries.len() as u32).to_le_bytes());
        for (i, (label, val)) in entries.iter().enumerate() {
            let base = offset + i * elem_size;
            buf[base..base + 4].copy_from_slice(&SENSOR_TYPE_TEMP.to_le_bytes());
            let lb = label.as_bytes();
            buf[base + 12..base + 12 + lb.len()].copy_from_slice(lb);
            buf[base + 284..base + 292].copy_from_slice(&val.to_le_bytes());
        }
        buf
    }

    #[test]
    fn test_sm2_amd_and_gpu_parse() {
        let raw = build_mock_sm2(&[
            ("CPU (Tctl/Tdie)", 57.5),
            ("GPU Temperature", 46.0),
            ("Drive Temperature", 39.0),
        ]);
        let hdr = parse_header(&raw).expect("应成功解析 SM2 头部");
        let idx = scan_indices(&raw, hdr);
        assert_eq!(read_value_at(&raw, hdr, idx.cpu_temp_idx.unwrap()), Some(57.5));
        assert_eq!(read_value_at(&raw, hdr, idx.gpu_temp_idx.unwrap()), Some(46.0));
        assert_eq!(read_value_at(&raw, hdr, idx.disk_temp_idx.unwrap()), Some(39.0));
    }

    #[test]
    fn test_sm2_corrupt_header_safe() {
        assert!(parse_header(&[0u8; 20]).is_none());
        let mut bad = build_mock_sm2(&[("CPU Package", 60.0)]);
        bad[0] = 0x00; // 破坏 Magic
        assert!(parse_header(&bad).is_none());
    }
}
