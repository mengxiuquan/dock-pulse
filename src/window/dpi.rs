// Per-Monitor DPI Aware V2 查询、物理像素精确换算与工作区矩形获取

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTOPRIMARY,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::Foundation::POINT;

/// 查询窗口所在显示器的精确 DPI（默认 96）
pub fn window_dpi(hwnd: HWND) -> f32 {
    let raw = unsafe { GetDpiForWindow(hwnd) };
    if raw >= 96 { raw as f32 } else { 96.0 }
}

/// 将 DIP 逻辑尺寸向上取整转换为精确物理像素（避免高 DPI 模糊或离屏裁剪）
#[inline]
pub fn dip_to_phys(dip: f32, dpi: f32) -> i32 {
    (dip * dpi / 96.0).ceil().max(1.0) as i32
}

/// 将物理像素坐标还原为 DIP 逻辑坐标（用于鼠标点击命中测试）
#[inline]
pub fn phys_to_dip(phys: i32, dpi: f32) -> f32 {
    phys as f32 * 96.0 / dpi.max(96.0)
}

/// 获取指定窗口当前所在显示器的可用工作区（不含任务栏）
pub fn monitor_work_area_for_window(hwnd: HWND) -> RECT {
    unsafe {
        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTOPRIMARY);
        query_work_area(hmon)
    }
}

/// 获取主显示器可用工作区（用于首次启动自动布局定位）
pub fn primary_work_area() -> RECT {
    unsafe {
        let hmon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        query_work_area(hmon)
    }
}

unsafe fn query_work_area(hmon: windows::Win32::Graphics::Gdi::HMONITOR) -> RECT {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(hmon, &mut info).as_bool() {
        info.rcWork
    } else {
        RECT { left: 0, top: 0, right: 1920, bottom: 1040 }
    }
}
