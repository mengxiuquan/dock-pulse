// 灵动岛多通道零侵入通知子系统（支持发件人/内容预览与「隐私防窥模式」一键切换）
// 100% 进程外公开系统接口（零 DLL 注入、免管理员权限、免 MSIX 打包）：
// - 通道 1 (shell_hook)：Win32 RegisterShellHookWindow 捕获任务栏闪烁 HSHELL_FLASH 与后台角标重绘
// - 通道 2 (audio_alert)：WASAPI IAudioSessionManager2 捕获 IM 提示音瞬态脉冲
// - 通道 3 (wpn_toast)：只读共享增量解析 Win10/11 通知中心 wpndatabase.db-wal 的真实发件人与正文
// - 通道 4 (toast_uia)：Win10/11 原生 Toast UIA 与微信只读无障碍摘要回退探测

pub mod audio_alert;
pub mod listener;
pub mod shell_hook;
pub mod toast_uia;
pub mod wpn_toast;

use std::time::{Duration, Instant};
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;

/// 通知来源类别（决定灵动岛点睛徽标色、氛围光与点击直达目标）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotifyKind {
    WeChat,
    Qq,
    System,
}

/// 一条待在灵动岛展示的瞬时通知（结构化拆分应用名、发件人与正文，天然支持隐私模式即时切换）
#[derive(Clone, Debug)]
pub struct IslandNotification {
    pub kind: NotifyKind,
    /// 始终保留的脱敏来源名（如 "微信" / "QQ" / "系统通知"）
    pub app_name: String,
    /// 真实发件人或通知标题（隐私模式下自动隐藏）
    pub sender: Option<String>,
    /// 真实消息正文预览（隐私模式下自动隐藏）
    pub content: Option<String>,
    pub target_hwnd: Option<isize>,
    pub created_at: Instant,
    pub duration: Duration,
}

impl IslandNotification {
    /// 构造通用无正文提醒（例如仅捕获到任务栏闪烁或提示音）
    pub fn generic(kind: NotifyKind, app_name: impl Into<String>, target_hwnd: Option<HWND>) -> Self {
        Self {
            kind,
            app_name: app_name.into(),
            sender: None,
            content: None,
            target_hwnd: target_hwnd.map(|h| h.0 as isize),
            created_at: Instant::now(),
            duration: Duration::from_secs(5),
        }
    }

    /// 构造包含发件人与内容预览的完整通知
    pub fn detailed(
        kind: NotifyKind,
        app_name: impl Into<String>,
        sender: Option<String>,
        content: Option<String>,
        target_hwnd: Option<HWND>,
    ) -> Self {
        let clean_sender = sender.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let clean_content = content.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        Self {
            kind,
            app_name: app_name.into(),
            sender: clean_sender,
            content: clean_content,
            target_hwnd: target_hwnd.map(|h| h.0 as isize),
            created_at: Instant::now(),
            duration: Duration::from_secs(5),
        }
    }

    /// 是否包含真实的发件人或正文详情
    pub fn has_details(&self) -> bool {
        self.sender.is_some() || self.content.is_some()
    }

    /// 依据当前「隐私模式」生成待展示的 (顶行标题, 底行正文)
    pub fn display_lines(&self, privacy_mode: bool) -> (String, String) {
        if privacy_mode {
            let body = match self.kind {
                NotifyKind::WeChat => "收到 1 条新消息 · 隐私模式已隐藏内容",
                NotifyKind::Qq => "收到 1 条 QQ 新消息 · 隐私模式已隐藏内容",
                NotifyKind::System => "收到 1 条新通知 · 隐私模式已隐藏内容",
            };
            return (self.app_name.clone(), body.to_string());
        }

        let title = match self.sender.as_deref() {
            Some(s) if s != self.app_name => format!("{} · {}", self.app_name, s),
            _ => self.app_name.clone(),
        };
        let body = match self.content.as_deref() {
            Some(c) => c.to_string(),
            None => match self.kind {
                NotifyKind::WeChat => "收到新的微信消息 · 点击直达聊天".to_string(),
                NotifyKind::Qq => "收到新的 QQ 消息 · 点击查看".to_string(),
                NotifyKind::System => "收到新通知 · 点击查看".to_string(),
            },
        };
        (title, body)
    }

    pub fn is_expired(&self) -> bool {
        self.created_at.elapsed() >= self.duration
    }
}

/// 依据可执行文件名（小写）匹配常见即时通讯软件，返回 (类别, 中文显示名)
pub fn match_im_process(exe_lower: &str) -> Option<(NotifyKind, &'static str)> {
    match exe_lower {
        "weixin.exe" | "wechat.exe" => Some((NotifyKind::WeChat, "微信")),
        "wxwork.exe" => Some((NotifyKind::WeChat, "企业微信")),
        "qq.exe" | "tim.exe" => Some((NotifyKind::Qq, "QQ")),
        "feishu.exe" | "lark.exe" => Some((NotifyKind::System, "飞书")),
        "dingtalk.exe" => Some((NotifyKind::System, "钉钉")),
        _ => None,
    }
}

/// 依据应用名或包名分类通知类别
pub fn classify_app_kind(app: &str) -> NotifyKind {
    let low = app.to_ascii_lowercase();
    if app.contains("微信") || low.contains("wechat") || low.contains("weixin") || low.contains("wxwork") {
        NotifyKind::WeChat
    } else if low.contains("qq") || low.contains("tim") {
        NotifyKind::Qq
    } else {
        NotifyKind::System
    }
}

/// 由 PID 安全读取进程可执行文件名（小写）
pub fn read_proc_basename_lower(pid: u32) -> String {
    if pid == 0 {
        return String::new();
    }
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 260];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
        let _ = CloseHandle(h);
        if !ok || len == 0 {
            return String::new();
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        full.rsplit('\\').next().unwrap_or(&full).to_ascii_lowercase()
    }
}

/// 由窗口句柄读取所属进程可执行文件名（小写）
pub fn read_hwnd_proc_lower(hwnd: HWND) -> String {
    if hwnd.0.is_null() {
        return String::new();
    }
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)); }
    read_proc_basename_lower(pid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_privacy_mode_display_toggle() {
        let note = IslandNotification::detailed(
            NotifyKind::WeChat,
            "微信",
            Some("林清许".into()),
            Some("晚上七点一起吃饭吗？".into()),
            None,
        );
        let (t_open, b_open) = note.display_lines(false);
        assert_eq!(t_open, "微信 · 林清许");
        assert_eq!(b_open, "晚上七点一起吃饭吗？");

        let (t_priv, b_priv) = note.display_lines(true);
        assert_eq!(t_priv, "微信");
        assert!(b_priv.contains("隐私模式"));
        assert!(!b_priv.contains("林清许"));
        assert!(!b_priv.contains("吃饭"));
    }

    #[test]
    fn test_im_process_classification() {
        assert_eq!(match_im_process("weixin.exe"), Some((NotifyKind::WeChat, "微信")));
        assert_eq!(match_im_process("qq.exe"), Some((NotifyKind::Qq, "QQ")));
        assert!(match_im_process("chrome.exe").is_none());
    }
}
