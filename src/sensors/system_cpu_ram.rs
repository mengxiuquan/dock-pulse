// Win32 原生 CPU 总占用率与系统物理内存采集器
// 无需管理员权限、零驱动依赖，永不失效的基础采集基座。

use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;

use super::snapshot::{MetricsSnapshot, SourceMask};
use super::SensorProvider;

pub struct SystemCpuRamProvider {
    prev_idle: u64,
    prev_kernel: u64,
    prev_user: u64,
    initialized: bool,
}

impl SystemCpuRamProvider {
    pub fn new() -> Self {
        let mut p = Self {
            prev_idle: 0,
            prev_kernel: 0,
            prev_user: 0,
            initialized: false,
        };
        let _ = p.read_cpu_usage();
        p
    }

    fn filetime_to_u64(ft: FILETIME) -> u64 {
        ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
    }

    fn read_cpu_usage(&mut self) -> Option<f32> {
        let mut idle = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        unsafe {
            GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).ok()?;
        }
        let idle_u = Self::filetime_to_u64(idle);
        let kernel_u = Self::filetime_to_u64(kernel);
        let user_u = Self::filetime_to_u64(user);

        if !self.initialized {
            self.prev_idle = idle_u;
            self.prev_kernel = kernel_u;
            self.prev_user = user_u;
            self.initialized = true;
            return Some(0.0);
        }

        let d_idle = idle_u.saturating_sub(self.prev_idle);
        let d_kernel = kernel_u.saturating_sub(self.prev_kernel);
        let d_user = user_u.saturating_sub(self.prev_user);

        self.prev_idle = idle_u;
        self.prev_kernel = kernel_u;
        self.prev_user = user_u;

        // 注意：Windows 的 kernel 时间已包含 idle 时间
        let total = d_kernel.saturating_add(d_user);
        if total == 0 {
            return Some(0.0);
        }
        let busy = total.saturating_sub(d_idle);
        Some(((busy as f64 / total as f64) * 100.0).clamp(0.0, 100.0) as f32)
    }

    fn read_memory(&self) -> Option<(f32, f32, f32)> {
        let mut mem = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        unsafe {
            GlobalMemoryStatusEx(&mut mem).ok()?;
        }
        const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
        let total_gb = (mem.ullTotalPhys as f64 / GIB) as f32;
        let used_bytes = mem.ullTotalPhys.saturating_sub(mem.ullAvailPhys);
        let used_gb = (used_bytes as f64 / GIB) as f32;
        let pct = if mem.ullTotalPhys > 0 {
            ((used_bytes as f64 / mem.ullTotalPhys as f64) * 100.0) as f32
        } else {
            mem.dwMemoryLoad as f32
        };
        Some((pct.clamp(0.0, 100.0), used_gb, total_gb))
    }
}

impl SensorProvider for SystemCpuRamProvider {
    fn poll(&mut self, out: &mut MetricsSnapshot) {
        out.sources.set(SourceMask::WIN32);
        if let Some(cpu) = self.read_cpu_usage() {
            out.cpu_usage_pct = cpu;
        }
        if let Some((pct, used_gb, total_gb)) = self.read_memory() {
            out.ram_usage_pct = pct;
            out.ram_used_gb = used_gb;
            out.ram_total_gb = total_gb;
        }
    }
}
