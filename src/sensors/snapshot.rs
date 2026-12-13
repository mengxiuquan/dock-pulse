// 全栈定长硬件遥测快照（严格实现 Copy + Default，零堆分配）

use crate::core::ring_buffer::RingBuffer;

/// 单块物理磁盘/外接硬盘盒实时快照（定长栈结构）
#[derive(Clone, Copy)]
#[allow(dead_code)]
pub struct DiskDriveMetrics {
    pub index: u8,
    pub bus_kind: DiskBusKind,
    pub name: [u8; 32],
    pub name_len: u8,
    pub read_kbps: f32,
    pub write_kbps: f32,
    pub temp_c: Option<f32>,
}

impl Default for DiskDriveMetrics {
    fn default() -> Self {
        Self {
            index: 0,
            bus_kind: DiskBusKind::Other,
            name: [0; 32],
            name_len: 0,
            read_kbps: 0.0,
            write_kbps: 0.0,
            temp_c: None,
        }
    }
}

impl DiskDriveMetrics {
    pub fn name_str(&self) -> &str {
        let len = (self.name_len as usize).min(self.name.len());
        std::str::from_utf8(&self.name[..len]).unwrap_or("Disk")
    }

    pub fn set_name(&mut self, s: &str) {
        let bytes = s.trim().as_bytes();
        let mut len = bytes.len().min(self.name.len());
        // 避免在多字节 UTF-8 字符中间截断
        while len > 0 && !s.is_char_boundary(len) {
            len -= 1;
        }
        self.name[..len].copy_from_slice(&bytes[..len]);
        self.name_len = len as u8;
    }
}

/// 磁盘总线类型（用于精准标注内置 NVMe / SATA 与外接 USB 硬盘盒）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiskBusKind {
    Nvme,
    Sata,
    UsbExternal,
    Other,
}

impl DiskBusKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Nvme => "NVMe",
            Self::Sata => "SATA",
            Self::UsbExternal => "USB 外接",
            Self::Other => "DISK",
        }
    }
}

/// 活跃传感器数据源位掩码（供托盘菜单展示当前真实数据源）
#[derive(Clone, Copy, Default, Debug)]
pub struct SourceMask(pub u8);

impl SourceMask {
    pub const WIN32: u8 = 1 << 0;
    pub const NVML: u8 = 1 << 1;
    pub const AMD_ADL: u8 = 1 << 2;
    pub const HWINFO: u8 = 1 << 3;
    pub const PAWNIO: u8 = 1 << 4;

    pub fn set(&mut self, flag: u8) {
        self.0 |= flag;
    }

    pub fn has(self, flag: u8) -> bool {
        (self.0 & flag) != 0
    }

    /// 格式化简短中文来源摘要
    pub fn summary_zh(self) -> String {
        let mut parts = vec!["原生"];
        if self.has(Self::NVML) { parts.push("NVML"); }
        if self.has(Self::AMD_ADL) { parts.push("AMD"); }
        if self.has(Self::HWINFO) { parts.push("HWiNFO"); }
        if self.has(Self::PAWNIO) { parts.push("PawnIO"); }
        parts.join(" + ")
    }
}

/// 硬件遥测全量快照（全栈定长，无任何堆内存分配）
#[derive(Clone, Copy)]
pub struct MetricsSnapshot {
    pub cpu_temp_c: Option<f32>,
    pub cpu_usage_pct: f32,
    pub gpu_temp_c: Option<f32>,
    pub gpu_usage_pct: Option<f32>,
    pub gpu_power_w: Option<f32>,
    pub ram_usage_pct: f32,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub net_down_kbps: f32,
    pub net_up_kbps: f32,
    pub disk_read_kbps: f32,
    pub disk_write_kbps: f32,
    pub disks: [DiskDriveMetrics; 6],
    pub disk_count: u8,
    pub cpu_history: RingBuffer<u8, 30>,
    pub gpu_history: RingBuffer<u8, 30>,
    pub sources: SourceMask,
    pub pulse_tick: u32,
}

impl Default for MetricsSnapshot {
    fn default() -> Self {
        Self {
            cpu_temp_c: None,
            cpu_usage_pct: 0.0,
            gpu_temp_c: None,
            gpu_usage_pct: None,
            gpu_power_w: None,
            ram_usage_pct: 0.0,
            ram_used_gb: 0.0,
            ram_total_gb: 0.0,
            net_down_kbps: 0.0,
            net_up_kbps: 0.0,
            disk_read_kbps: 0.0,
            disk_write_kbps: 0.0,
            disks: [DiskDriveMetrics::default(); 6],
            disk_count: 0,
            cpu_history: RingBuffer::new(),
            gpu_history: RingBuffer::new(),
            sources: SourceMask::default(),
            pulse_tick: 0,
        }
    }
}
