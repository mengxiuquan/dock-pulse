// 通用无边框 DirectComposition 浮窗基类
// 统一封装 WS_POPUP + WS_EX_TOPMOST + WS_EX_TOOLWINDOW + WS_EX_NOREDIRECTIONBITMAP，
// 复用于徕卡水印硬件条、顶边澎湃音乐焦点胶囊、按需排行浮层与底部悬浮 Dock。

use windows::core::{PCWSTR, Result};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, GetWindowRect, RegisterClassW, SetWindowPos, ShowWindow,
    WNDCLASSW, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER, SW_HIDE,
    SW_SHOWNOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use super::backdrop::apply_backdrop;
use super::dpi::{dip_to_phys, window_dpi};
use super::interaction::set_click_through;
use crate::config::BackdropMode;
use crate::render::device::{GraphicsShared, WindowSurface};

pub type WndProcFn = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

/// 可复用的无边框透明浮窗
pub struct FloatingWindow {
    pub hwnd: HWND,
    pub surface: WindowSurface,
    pub dip_w: f32,
    pub dip_h: f32,
}

impl FloatingWindow {
    /// 创建并初始化一个独立无边框 DirectComposition 浮窗
    pub fn new(
        shared: &GraphicsShared,
        class_name: &str,
        wndproc: WndProcFn,
        x: i32,
        y: i32,
        dip_w: f32,
        dip_h: f32,
        backdrop: BackdropMode,
        dark_chrome: bool,
        click_through: bool,
        visible: bool,
    ) -> Result<Self> {
        unsafe {
            let hinst = GetModuleHandleW(None)?;
            let cls: Vec<u16> = class_name.encode_utf16().chain(std::iter::once(0)).collect();
            let wc = WNDCLASSW {
                lpfnWndProc: Some(wndproc),
                hInstance: hinst.into(),
                lpszClassName: PCWSTR(cls.as_ptr()),
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);

            let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP;
            let hwnd = CreateWindowExW(
                ex,
                PCWSTR(cls.as_ptr()),
                PCWSTR::null(),
                WS_POPUP,
                x,
                y,
                dip_w.ceil() as i32,
                dip_h.ceil() as i32,
                None,
                None,
                hinst,
                None,
            )?;

            let dpi = window_dpi(hwnd);
            let phys_w = dip_to_phys(dip_w, dpi);
            let phys_h = dip_to_phys(dip_h, dpi);
            let _ = SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                x,
                y,
                phys_w,
                phys_h,
                SWP_NOACTIVATE,
            );

            apply_backdrop(hwnd, backdrop, dark_chrome);
            set_click_through(hwnd, click_through);

            let surface = WindowSurface::new(shared, hwnd, phys_w as u32, phys_h as u32, dpi)?;
            let _ = ShowWindow(hwnd, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE });

            Ok(Self { hwnd, surface, dip_w, dip_h })
        }
    }

    /// 按新的逻辑 DIP 尺寸同步窗口与 SwapChain 物理尺寸（支持灵动岛弹性变形动画）
    pub fn set_dip_bounds(&mut self, x: Option<i32>, y: Option<i32>, dip_w: f32, dip_h: f32) -> Result<()> {
        self.dip_w = dip_w;
        self.dip_h = dip_h;
        let dpi = window_dpi(self.hwnd);
        let pw = dip_to_phys(dip_w, dpi);
        let ph = dip_to_phys(dip_h, dpi);
        let mut flags = SWP_NOACTIVATE | SWP_NOZORDER;
        let (nx, ny) = match (x, y) {
            (Some(px), Some(py)) => (px, py),
            _ => {
                flags |= SWP_NOMOVE;
                (0, 0)
            }
        };
        unsafe {
            let _ = SetWindowPos(self.hwnd, None, nx, ny, pw, ph, flags);
        }
        self.surface.resize(pw as u32, ph as u32, dpi)
    }

    /// 查询当前屏幕物理矩形
    pub fn window_rect(&self) -> RECT {
        let mut r = RECT::default();
        unsafe { let _ = GetWindowRect(self.hwnd, &mut r); }
        r
    }

    /// 设备丢失后重建 DirectComposition 表面
    pub fn recreate_surface(&mut self, shared: &GraphicsShared) -> Result<()> {
        let dpi = window_dpi(self.hwnd);
        let pw = dip_to_phys(self.dip_w, dpi) as u32;
        let ph = dip_to_phys(self.dip_h, dpi) as u32;
        self.surface = WindowSurface::new(shared, self.hwnd, pw, ph, dpi)?;
        Ok(())
    }
}

impl Drop for FloatingWindow {
    fn drop(&mut self) {
        unsafe { let _ = DestroyWindow(self.hwnd); }
    }
}
