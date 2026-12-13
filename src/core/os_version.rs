// 通过 ntdll!RtlGetVersion 获取真实 Windows Build 号
// 用于在运行时安全适配 Win10 1903+ / Win11 21H2 / Win11 22H2+ / Win11 24H2+ 特性。

use std::sync::OnceLock;
use windows::core::s;
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};

#[repr(C)]
struct RtlOsVersionInfoW {
    os_version_info_size: u32,
    major_version: u32,
    minor_version: u32,
    build_number: u32,
    platform_id: u32,
    csd_version: [u16; 128],
}

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct WindowsVersion {
    pub major: u32,
    pub minor: u32,
    pub build: u32,
}

impl WindowsVersion {
    /// 是否支持 Windows 11 原生系统圆角（Build >= 22000）
    pub fn supports_win11_corners(&self) -> bool {
        self.build >= 22000
    }

    /// 是否支持 Windows 11 22H2+ 原生 DWMWA_SYSTEMBACKDROP_TYPE Acrylic（Build >= 22621）
    pub fn supports_system_backdrop(&self) -> bool {
        self.build >= 22621
    }

    /// 是否为 Windows 11 24H2+（调整了桌面 WorkerW 层级结构，Build >= 26100）
    #[allow(dead_code)]
    pub fn is_win11_24h2_or_newer(&self) -> bool {
        self.build >= 26100
    }
}

static CACHED_VERSION: OnceLock<WindowsVersion> = OnceLock::new();

/// 获取当前系统真实版本（进程内仅查询一次）
pub fn current_windows_version() -> WindowsVersion {
    *CACHED_VERSION.get_or_init(query_rtl_version)
}

fn query_rtl_version() -> WindowsVersion {
    unsafe {
        let Ok(ntdll) = GetModuleHandleA(s!("ntdll.dll")) else {
            return WindowsVersion { major: 10, minor: 0, build: 19041 };
        };
        let Some(proc_addr) = GetProcAddress(ntdll, s!("RtlGetVersion")) else {
            return WindowsVersion { major: 10, minor: 0, build: 19041 };
        };
        type RtlGetVersionFn = unsafe extern "system" fn(*mut RtlOsVersionInfoW) -> i32;
        let func: RtlGetVersionFn = std::mem::transmute(proc_addr);
        let mut info = RtlOsVersionInfoW {
            os_version_info_size: std::mem::size_of::<RtlOsVersionInfoW>() as u32,
            major_version: 0,
            minor_version: 0,
            build_number: 0,
            platform_id: 0,
            csd_version: [0; 128],
        };
        if func(&mut info) == 0 {
            WindowsVersion {
                major: info.major_version,
                minor: info.minor_version,
                build: info.build_number,
            }
        } else {
            WindowsVersion { major: 10, minor: 0, build: 19041 }
        }
    }
}
