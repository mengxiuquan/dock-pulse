// 通知通道 1：Win32 RegisterShellHookWindow 任务栏闪烁与后台角标更新侦测
// 微信 4.0 / 3.x / QQ / 飞书 / 钉钉 在后台收到消息时必然触发 HSHELL_FLASH (0x8006) 或角标重绘 HSHELL_REDRAW (0x0006)。

use std::time::{Duration, Instant};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    DeregisterShellHookWindow, GetForegroundWindow, RegisterShellHookWindow, RegisterWindowMessageW,
    HSHELL_HIGHBIT, HSHELL_REDRAW, HSHELL_WINDOWACTIVATED,
};

use super::toast_uia::try_read_wechat_unread_summary;
use super::{match_im_process, read_hwnd_proc_lower, IslandNotification, NotifyKind};

/// Windows SDK 宏定义：HSHELL_FLASH = HSHELL_REDRAW | HSHELL_HIGHBIT (0x8006)
const HSHELL_FLASH: u32 = HSHELL_REDRAW | HSHELL_HIGHBIT;

/// RAII 封装的 ShellHook 守护器（注册于主 UI 窗口，进程退出自动注销零泄漏）
pub struct ShellHookGuard {
    hwnd: HWND,
    pub shellhook_msg: u32,
    registered: bool,
    last_fg_switch: Instant,
    last_fire: Instant,
}

impl ShellHookGuard {
    pub fn install(hwnd: HWND) -> Self {
        let name: Vec<u16> = "SHELLHOOK\0".encode_utf16().collect();
        let (shellhook_msg, registered) = unsafe {
            let ok = RegisterShellHookWindow(hwnd).as_bool();
            let msg = RegisterWindowMessageW(PCWSTR(name.as_ptr()));
            (msg, ok)
        };
        let past = Instant::now() - Duration::from_secs(10);
        Self {
            hwnd,
            shellhook_msg,
            registered,
            last_fg_switch: past,
            last_fire: past,
        }
    }

    /// 处理一条 SHELLHOOK 消息；若命中 IM 任务栏闪烁或后台角标更新，尝试附带只读无障碍发件人摘要
    pub fn handle_message(
        &mut self,
        wparam: WPARAM,
        lparam: LPARAM,
        privacy_mode: bool,
    ) -> Option<IslandNotification> {
        let code = wparam.0 as u32;

        if code == HSHELL_WINDOWACTIVATED || code == (HSHELL_WINDOWACTIVATED | 0x8000) {
            self.last_fg_switch = Instant::now();
            return None;
        }

        let is_flash = code == HSHELL_FLASH;
        let is_redraw = code == HSHELL_REDRAW;
        if !is_flash && !is_redraw {
            return None;
        }

        let target = HWND(lparam.0 as *mut _);
        if target.0.is_null() {
            return None;
        }

        let proc_name = read_hwnd_proc_lower(target);
        let (kind, app_name) = match_im_process(&proc_name)?;

        if is_redraw {
            let fg = unsafe { GetForegroundWindow() };
            if fg == target || self.last_fg_switch.elapsed() < Duration::from_millis(1200) {
                return None;
            }
        }

        if self.last_fire.elapsed() < Duration::from_millis(2500) {
            return None;
        }
        self.last_fire = Instant::now();

        // 非隐私模式下，对微信 3.x / 开启无障碍的微信尝试零侵入只读提取未读会话的「发件人 + 摘要」
        if !privacy_mode && kind == NotifyKind::WeChat {
            if let Some((sender, content)) = unsafe { try_read_wechat_unread_summary(target) } {
                return Some(IslandNotification::detailed(
                    kind,
                    app_name,
                    Some(sender),
                    content,
                    Some(target),
                ));
            }
        }

        Some(IslandNotification::generic(kind, app_name, Some(target)))
    }
}

impl Drop for ShellHookGuard {
    fn drop(&mut self) {
        if self.registered {
            unsafe { let _ = DeregisterShellHookWindow(self.hwnd); }
        }
    }
}
