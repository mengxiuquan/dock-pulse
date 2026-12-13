// Win11 原生 DWM Acrylic 毛玻璃/系统圆角 与 Win10/连续超椭圆纯透明切换策略
// 运行时依据 RtlGetVersion Build 号自适应降级，避免旧版 Windows 报错或黑框。

use std::ffi::c_void;
use windows::Win32::Foundation::{BOOL, HWND};
use windows::Win32::Graphics::Dwm::{
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMWA_SYSTEMBACKDROP_TYPE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
    DWMWCP_ROUND,
};
use windows::Win32::UI::Controls::MARGINS;

use crate::config::BackdropMode;
use crate::core::os_version::current_windows_version;

const DWMSBT_NONE: u32 = 1;
const DWMSBT_TRANSIENTWINDOW: u32 = 3; // Win11 原生 Acrylic 瞬态毛玻璃

/// 将材质策略安全应用于无边框 DirectComposition 窗口
pub fn apply_backdrop(hwnd: HWND, mode: BackdropMode, dark_chrome: bool) {
    let ver = current_windows_version();
    unsafe {
        let dark_val = BOOL(if dark_chrome { 1 } else { 0 });
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_val as *const _ as *const c_void,
            std::mem::size_of::<BOOL>() as u32,
        );

        let use_acrylic = mode == BackdropMode::Acrylic && ver.supports_system_backdrop();
        if use_acrylic {
            // 方案 A：将 DWM 玻璃帧扩展至全客户区，配合系统圆角与 Acrylic 毛玻璃
            let margins = MARGINS {
                cxLeftWidth: -1,
                cxRightWidth: -1,
                cyTopHeight: -1,
                cyBottomHeight: -1,
            };
            let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
            let corner = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &corner as *const _ as *const c_void,
                std::mem::size_of_val(&corner) as u32,
            );
            let backdrop = DWMSBT_TRANSIENTWINDOW;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                &backdrop as *const _ as *const c_void,
                std::mem::size_of_val(&backdrop) as u32,
            );
        } else {
            // 方案 B：关闭系统毛玻璃与强制小圆角，由 DirectComposition + Premultiplied Alpha
            // 自由绘制任意连续超椭圆大圆角与透明边缘（完美覆盖 Win10 与 Win11）
            if ver.supports_system_backdrop() {
                let none = DWMSBT_NONE;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_SYSTEMBACKDROP_TYPE,
                    &none as *const _ as *const c_void,
                    std::mem::size_of_val(&none) as u32,
                );
            }
            if ver.supports_win11_corners() {
                let no_round = DWMWCP_DONOTROUND;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE,
                    &no_round as *const _ as *const c_void,
                    std::mem::size_of_val(&no_round) as u32,
                );
            }
            let zero_margins = MARGINS::default();
            let _ = DwmExtendFrameIntoClientArea(hwnd, &zero_margins);
        }
    }
}
