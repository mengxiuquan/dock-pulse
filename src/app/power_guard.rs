// 锁屏、显示器息屏与任务栏重启（TaskbarCreated）电源与自愈守护
// 收到锁屏或息屏通知时，自动挂起后台采集线程、音频监听与动画渲染，达成极低功耗。

use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Power::{
    RegisterPowerSettingNotification, UnregisterPowerSettingNotification,
    HPOWERNOTIFY, POWERBROADCAST_SETTING,
};
use windows::Win32::System::RemoteDesktop::{
    WTSRegisterSessionNotification, WTSUnRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION,
};
use windows::Win32::System::SystemServices::GUID_CONSOLE_DISPLAY_STATE;
use windows::Win32::UI::WindowsAndMessaging::{
    RegisterWindowMessageW, DEVICE_NOTIFY_WINDOW_HANDLE, PBT_POWERSETTINGCHANGE,
};

pub const WTS_SESSION_LOCK_CODE: usize = 0x7;
pub const WTS_SESSION_UNLOCK_CODE: usize = 0x8;

pub struct PowerAndShellGuard {
    hwnd: HWND,
    power_notify: Option<HPOWERNOTIFY>,
    wts_registered: bool,
    pub taskbar_created_msg: u32,
}

impl PowerAndShellGuard {
    pub fn install(hwnd: HWND) -> Self {
        let tb_name: Vec<u16> = "TaskbarCreated\0".encode_utf16().collect();
        unsafe {
            let taskbar_created_msg = RegisterWindowMessageW(PCWSTR(tb_name.as_ptr()));
            let wts_registered =
                WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION).is_ok();
            let power_notify = RegisterPowerSettingNotification(
                windows::Win32::Foundation::HANDLE(hwnd.0),
                &GUID_CONSOLE_DISPLAY_STATE,
                DEVICE_NOTIFY_WINDOW_HANDLE,
            )
            .ok();

            Self {
                hwnd,
                power_notify,
                wts_registered,
                taskbar_created_msg,
            }
        }
    }

    /// 解析 WM_POWERBROADCAST 是否为显示器熄灭/点亮事件（Some(true) = 息屏休眠）
    pub fn parse_display_off(wparam: usize, lparam: isize) -> Option<bool> {
        if wparam as u32 != PBT_POWERSETTINGCHANGE || lparam == 0 {
            return None;
        }
        unsafe {
            let setting = &*(lparam as *const POWERBROADCAST_SETTING);
            if setting.PowerSetting == GUID_CONSOLE_DISPLAY_STATE && setting.DataLength >= 4 {
                let state = *(setting.Data.as_ptr() as *const u32);
                // 0 = 显示器关闭，1 = 显示器点亮，2 = 显示器变暗
                return Some(state == 0);
            }
        }
        None
    }
}

impl Drop for PowerAndShellGuard {
    fn drop(&mut self) {
        unsafe {
            if let Some(h) = self.power_notify {
                let _ = UnregisterPowerSettingNotification(h);
            }
            if self.wts_registered {
                let _ = WTSUnRegisterSessionNotification(self.hwnd);
            }
        }
    }
}
