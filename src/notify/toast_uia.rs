// 通知通道 4：Win10/11 原生 Toast UIA 捕获、IM 独立小窗捕获与微信只读无障碍未读摘要探测

use std::thread;
use std::time::Duration;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, TreeScope_Descendants, UIA_ControlTypePropertyId,
    UIA_ListItemControlTypeId, UIA_TextControlTypeId,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetClassNameW, GetWindowRect, GetWindowTextW, EVENT_SYSTEM_ALERT,
};

use super::{classify_app_kind, match_im_process, read_hwnd_proc_lower, IslandNotification, NotifyKind};

/// 尝试将一条 WinEvent 窗口事件解析为带发件人/内容预览的灵动岛通知
pub unsafe fn inspect_win_event(event: u32, hwnd: HWND) -> Option<IslandNotification> {
    if hwnd.0.is_null() {
        return None;
    }
    let class = read_class_name(hwnd);
    let title = read_window_title(hwnd);
    let proc_lower = read_hwnd_proc_lower(hwnd);

    // 路径 A：Windows 10 / 11 (含 24H2) 原生 Toast 横幅通知
    let is_toast_host = class == "Windows.UI.Core.CoreWindow"
        && (proc_lower == "shellexperiencehost.exe" || proc_lower == "explorer.exe")
        && (title.contains("通知")
            || title.to_ascii_lowercase().contains("notification")
            || title == "DesktopWindowXamlSource");

    if is_toast_host {
        if let Some((app, sender, content)) = extract_toast_fields_with_retry(hwnd) {
            let kind = classify_app_kind(&app);
            let jump = find_im_main_window(kind);
            return Some(IslandNotification::detailed(kind, app, sender, content, jump));
        }
        return None;
    }

    // 路径 B：IM 独立提醒小弹窗
    let (kind, app_name) = match_im_process(&proc_lower)?;
    if class.starts_with("SoPY_") || class.contains("IME") || class.contains("MSCTFIME") {
        return None;
    }

    let is_explicit_alert = event == EVENT_SYSTEM_ALERT
        || class.contains("Tray")
        || class.contains("Toast")
        || class.contains("Tip")
        || title.contains("新消息")
        || title.contains("消息通知");

    let mut r = RECT::default();
    let is_small_qt_popup = if GetWindowRect(hwnd, &mut r).is_ok() {
        let w = r.right - r.left;
        let h = r.bottom - r.top;
        class.starts_with("Qt") && class.contains("Popup") && (200..=480).contains(&w) && (56..=220).contains(&h)
    } else {
        false
    };

    if is_explicit_alert || is_small_qt_popup {
        let jump = find_im_main_window(kind).or(Some(hwnd));
        if let Some((_, sender, content)) = extract_toast_fields_via_uia(hwnd) {
            return Some(IslandNotification::detailed(kind, app_name, sender, content, jump));
        }
        let sender = if !title.is_empty() && title != app_name && title != "Weixin" {
            Some(title)
        } else {
            None
        };
        return Some(IslandNotification::detailed(kind, app_name, sender, None, jump));
    }
    None
}

/// 只读探测微信公开无障碍（UIA）会话列表中的未读联系人与摘要（兼容微信 3.x 与开启无障碍的微信 4.x）
/// 若微信关闭了无障碍树（节点为空），<1ms 立即返回 None，零注入、零卡顿。
pub unsafe fn try_read_wechat_unread_summary(hwnd: HWND) -> Option<(String, Option<String>)> {
    let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()?;
    let root = uia.ElementFromHandle(hwnd).ok()?;
    let cond = uia
        .CreatePropertyCondition(
            UIA_ControlTypePropertyId,
            &windows::core::VARIANT::from(UIA_ListItemControlTypeId.0),
        )
        .ok()?;
    let items = root.FindAll(TreeScope_Descendants, &cond).ok()?;
    let count = items.Length().ok()?;
    for i in 0..count.min(20) {
        let Ok(el) = items.GetElement(i) else { continue };
        let Ok(name_bstr) = el.CurrentName() else { continue };
        let name = name_bstr.to_string();
        if name.contains("条新消息") || name.contains("条未读") {
            return parse_wechat_listitem_name(&name);
        }
    }
    None
}

fn parse_wechat_listitem_name(raw: &str) -> Option<(String, Option<String>)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    // 典型微信 3.x / 无障碍格式："林清许 1条新消息 晚上吃什么" 或 "林清许2条新消息"
    let split_pos = trimmed.find("条新消息").or_else(|| trimmed.find("条未读"))?;
    let head = trimmed[..split_pos].trim_end_matches(|c: char| c.is_ascii_digit() || c.is_whitespace());
    let tail_start = split_pos + "条新消息".len().min(trimmed.len() - split_pos);
    let tail = trimmed.get(tail_start..).unwrap_or("").trim();
    if head.is_empty() {
        return None;
    }
    let content = if tail.is_empty() { None } else { Some(tail.to_string()) };
    Some((head.to_string(), content))
}

unsafe fn extract_toast_fields_with_retry(hwnd: HWND) -> Option<(String, Option<String>, Option<String>)> {
    if let Some(res) = extract_toast_fields_via_uia(hwnd) {
        return Some(res);
    }
    thread::sleep(Duration::from_millis(45));
    extract_toast_fields_via_uia(hwnd)
}

unsafe fn extract_toast_fields_via_uia(hwnd: HWND) -> Option<(String, Option<String>, Option<String>)> {
    let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()?;
    let root = uia.ElementFromHandle(hwnd).ok()?;
    let cond = uia
        .CreatePropertyCondition(
            UIA_ControlTypePropertyId,
            &windows::core::VARIANT::from(UIA_TextControlTypeId.0),
        )
        .ok()?;
    let texts = root.FindAll(TreeScope_Descendants, &cond).ok()?;
    let count = texts.Length().ok()?;
    let mut lines = Vec::new();
    for i in 0..count.min(6) {
        if let Ok(el) = texts.GetElement(i) {
            if let Ok(name) = el.CurrentName() {
                let s = name.to_string().trim().to_string();
                if !s.is_empty() && !lines.contains(&s) {
                    lines.push(s);
                }
            }
        }
    }
    if lines.len() < 2 {
        return None;
    }
    let app = lines[0].clone();
    let (sender, content) = if lines.len() >= 3 {
        (Some(lines[1].clone()), Some(lines[2].clone()))
    } else {
        (None, Some(lines[1].clone()))
    };
    Some((app, sender, content))
}

pub fn find_im_main_window(kind: NotifyKind) -> Option<HWND> {
    let title = match kind {
        NotifyKind::WeChat => "微信\0",
        NotifyKind::Qq => "QQ\0",
        NotifyKind::System => return None,
    };
    let w: Vec<u16> = title.encode_utf16().collect();
    unsafe {
        FindWindowW(PCWSTR::null(), PCWSTR(w.as_ptr()))
            .ok()
            .filter(|h| !h.0.is_null())
    }
}

unsafe fn read_class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 96];
    let n = GetClassNameW(hwnd, &mut buf) as usize;
    String::from_utf16_lossy(&buf[..n])
}

unsafe fn read_window_title(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = GetWindowTextW(hwnd, &mut buf) as usize;
    String::from_utf16_lossy(&buf[..n])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_wechat_uia_unread_item() {
        let (sender, body) = parse_wechat_listitem_name("林清许 2条新消息 晚上七点吃饭吗").unwrap();
        assert_eq!(sender, "林清许");
        assert_eq!(body.as_deref(), Some("晚上七点吃饭吗"));
    }
}
