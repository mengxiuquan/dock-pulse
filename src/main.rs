// Dock Pulse 主程序入口（无控制台黑窗、PerMonitorV2 DPI 双保险、单实例互斥锁）
#![windows_subsystem = "windows"]

mod anim;
mod app;
mod audio;
mod config;
mod core;
mod notify;
mod render;
mod sensors;
mod theme;
mod window;

use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};

fn main() {
    // 入口双保险：显式声明 Per-Monitor DPI Aware V2 并初始化主线程 COM（供 WIC 专辑封面解码）
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }

    // 单实例保护：已有实例运行时静默退出（支持按需管理员提权重启参数跳过瞬时竞争）
    let elevated_restart = std::env::args().any(|a| a == "--elevated-net");
    let mut _guard = app::messages::SingleInstanceGuard::acquire();
    if _guard.is_none() && elevated_restart {
        std::thread::sleep(std::time::Duration::from_millis(600));
        _guard = app::messages::SingleInstanceGuard::acquire();
    }
    if _guard.is_none() {
        unsafe { CoUninitialize(); }
        return;
    }

    let _ = app::run();
    unsafe { CoUninitialize(); }
}
