// 自定义 Win32 消息 ID、按需计时器 ID、全局热键与单实例互斥锁 RAII

use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
};
use windows::Win32::UI::WindowsAndMessaging::WM_APP;

/// 后台传感器快照就绪通知消息
pub const WM_APP_DATA_READY: u32 = WM_APP + 1;
/// 系统托盘图标回调消息
pub const WM_APP_TRAY: u32 = WM_APP + 2;
/// 灵动岛收到新通知（微信 / QQ / 系统 Toast）
pub const WM_APP_NOTIFY: u32 = WM_APP + 3;

/// 60fps 自适应动画推进计时器（静止时立即 KillTimer 归 0% CPU）
pub const TIMER_ANIM_ID: usize = 1;
/// 控制台展开且处于「进程网速」Tab 时的 1Hz 刷新计时器（收起即销毁）
pub const TIMER_EXPANDED_NET_ID: usize = 2;
/// 通知横幅到期清理计时器（仅在有通知显示时启用，到期自动销毁）
pub const TIMER_NOTIFY_EXPIRE_ID: usize = 3;

/// 全局热键：Ctrl+Alt+L 一键切换锁定鼠标穿透 / 允许拖拽
pub const HOTKEY_TOGGLE_LOCK: i32 = 1;
/// 全局热键：Ctrl+Alt+N 一键展开 / 收起一体化灵动岛控制台
pub const HOTKEY_TOGGLE_EXPAND: i32 = 2;
/// 全局热键：Ctrl+Alt+P 一键切换通知隐私模式（隐藏/显示发件人与内容）
pub const HOTKEY_TOGGLE_PRIVACY: i32 = 3;

/// 进程级单实例互斥锁（防止重复启动多份浮窗）
pub struct SingleInstanceGuard(HANDLE);

impl SingleInstanceGuard {
    pub fn acquire() -> Option<Self> {
        let name: Vec<u16> = "Global\\DockPulse_SingleInstance_Mutex_v1\0"
            .encode_utf16()
            .collect();
        unsafe {
            let h = CreateMutexW(None, true, PCWSTR(name.as_ptr())).ok()?;
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = CloseHandle(h);
                return None;
            }
            Some(Self(h))
        }
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        unsafe { let _ = CloseHandle(self.0); }
    }
}

/// 全局热键 RAII 注册表
pub struct HotkeyGuard {
    hwnd: HWND,
}

impl HotkeyGuard {
    pub fn register(hwnd: HWND) -> Self {
        let mods = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
        unsafe {
            let _ = RegisterHotKey(hwnd, HOTKEY_TOGGLE_LOCK, mods, b'L' as u32);
            let _ = RegisterHotKey(hwnd, HOTKEY_TOGGLE_EXPAND, mods, b'N' as u32);
            let _ = RegisterHotKey(hwnd, HOTKEY_TOGGLE_PRIVACY, mods, b'P' as u32);
        }
        Self { hwnd }
    }
}

impl Drop for HotkeyGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = UnregisterHotKey(self.hwnd, HOTKEY_TOGGLE_LOCK);
            let _ = UnregisterHotKey(self.hwnd, HOTKEY_TOGGLE_EXPAND);
            let _ = UnregisterHotKey(self.hwnd, HOTKEY_TOGGLE_PRIVACY);
        }
    }
}
