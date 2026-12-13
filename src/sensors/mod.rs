// 插件式多源硬件传感器采集子系统

pub mod amd_adl;
pub mod hwinfo_sm2;
pub mod nvml;
pub mod pawnio;
pub mod proc_net;
pub mod proc_net_etw;
pub mod proc_net_fallback;
pub mod snapshot;
pub mod system_cpu_ram;
pub mod system_disk;
pub mod system_net;
pub mod worker;

use snapshot::{MetricsSnapshot, SourceMask};

/// 统一传感器采集器接口（所有采集源运行在后台单线程，要求 Send）
pub trait SensorProvider: Send {
    fn poll(&mut self, out: &mut MetricsSnapshot);
}

/// 按优先级组合的多源传感器聚合器
pub struct SensorHub {
    cpu_ram: system_cpu_ram::SystemCpuRamProvider,
    net: system_net::SystemNetProvider,
    disk: system_disk::SystemDiskProvider,
    nvml: nvml::NvmlProvider,
    amd_adl: amd_adl::AmdAdlProvider,
    hwinfo: hwinfo_sm2::HwinfoSm2Provider,
    pawnio: pawnio::PawnIoProvider,
}

impl SensorHub {
    /// 初始化全部传感器采集源（无硬件或未装驱动的采集源自动静默降级，绝不报错阻塞启动）
    pub fn new() -> Self {
        Self {
            cpu_ram: system_cpu_ram::SystemCpuRamProvider::new(),
            net: system_net::SystemNetProvider::new(),
            disk: system_disk::SystemDiskProvider::new(),
            nvml: nvml::NvmlProvider::try_init(),
            amd_adl: amd_adl::AmdAdlProvider::try_init(),
            hwinfo: hwinfo_sm2::HwinfoSm2Provider::new(),
            pawnio: pawnio::PawnIoProvider::try_init(),
        }
    }

    /// 执行一次完整采集并更新历史环形缓冲
    pub fn poll_all(&mut self, snapshot: &mut MetricsSnapshot) {
        snapshot.sources = SourceMask::default();
        snapshot.cpu_temp_c = None;
        snapshot.gpu_temp_c = None;
        snapshot.gpu_usage_pct = None;
        snapshot.gpu_power_w = None;

        // 1. 永不失效的 Win32 原生基座（CPU占用/内存/整机网速/本地盘与外接USB硬盘盒）
        self.cpu_ram.poll(snapshot);
        self.net.poll(snapshot);
        self.disk.poll(snapshot);

        // 2. 显卡厂商免权限原生库（NVIDIA NVML / AMD ADL）
        self.nvml.poll(snapshot);
        if snapshot.gpu_temp_c.is_none() {
            self.amd_adl.poll(snapshot);
        }

        // 3. HWiNFO64 SM2 共享内存（若检测到正在运行则接管全平台高精度温度）
        self.hwinfo.poll(snapshot);

        // 4. 可选 PawnIO 独立驱动兜底 CPU 温度
        if snapshot.cpu_temp_c.is_none() {
            self.pawnio.poll(snapshot);
        }

        // 记录历史曲线样本与心跳脉冲
        let cpu_u8 = snapshot.cpu_usage_pct.clamp(0.0, 100.0).round() as u8;
        snapshot.cpu_history.push(cpu_u8);
        if let Some(gpu_pct) = snapshot.gpu_usage_pct {
            snapshot.gpu_history.push(gpu_pct.clamp(0.0, 100.0).round() as u8);
        }
        snapshot.pulse_tick = snapshot.pulse_tick.wrapping_add(1);
    }
}
