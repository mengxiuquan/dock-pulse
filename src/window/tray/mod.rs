// 系统托盘图标注册、任务栏重启自愈（TaskbarCreated）与 RAII 自动销毁

pub mod icon;
pub mod menu;

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};

use icon::{create_tray_icon, OwnedIcon};

const TRAY_UID: u32 = 1;

pub struct TrayHost {
    hwnd: HWND,
    callback_msg: u32,
    icon: Option<OwnedIcon>,
}

impl TrayHost {
    /// 创建并向 Windows 托盘区注册图标
    pub fn new(hwnd: HWND, callback_msg: u32) -> Self {
        let icon = create_tray_icon();
        let host = Self { hwnd, callback_msg, icon };
        host.register();
        host
    }

    /// 注册或重建托盘图标（用于启动及 Explorer 重启收到 TaskbarCreated 时调用）
    pub fn register(&self) {
        let mut data = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: TRAY_UID,
            uFlags: NIF_MESSAGE | NIF_TIP | NIF_ICON,
            uCallbackMessage: self.callback_msg,
            ..Default::default()
        };
        if let Some(ref ic) = self.icon {
            data.hIcon = ic.0;
        }
        let tip = "Dock Pulse · 轻量桌面氛围与硬件遥测";
        for (dst, src) in data.szTip.iter_mut().zip(tip.encode_utf16()) {
            *dst = src;
        }
        unsafe {
            let _ = Shell_NotifyIconW(NIM_ADD, &data);
        }
    }
}

impl Drop for TrayHost {
    fn drop(&mut self) {
        let data = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: TRAY_UID,
            ..Default::default()
        };
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &data);
        }
    }
}
