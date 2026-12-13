// 通知通道 3：Win10 / Win11 系统通知中心 wpndatabase.db-wal 实时增量解析器
// 免管理员权限、零第三方依赖、使用 FILE_SHARE_READ|WRITE|DELETE 纯只读共享打开；
// 仅在 WAL 文件修改时间或长度变更时增量解析新增 <toast> XML，提取真实发件人与消息正文。

use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::os::windows::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::time::SystemTime;

use super::toast_uia::find_im_main_window;
use super::{classify_app_kind, IslandNotification, NotifyKind};

const SHARE_ALL: u32 = 0x1 | 0x2 | 0x4;

pub struct WpnWalWatcher {
    path: Option<PathBuf>,
    last_mod: Option<SystemTime>,
    last_len: u64,
    last_hash: u64,
}

impl WpnWalWatcher {
    /// 初始化监控器并将水印对齐至当前 WAL 文件末尾（绝不重放启动前的历史通知）
    pub fn new() -> Self {
        let path = std::env::var_os("LOCALAPPDATA").map(|p| {
            PathBuf::from(p)
                .join("Microsoft")
                .join("Windows")
                .join("Notifications")
                .join("wpndatabase.db-wal")
        });
        let (last_mod, last_len) = path
            .as_ref()
            .and_then(|p| fs::metadata(p).ok())
            .map(|m| (m.modified().ok(), m.len()))
            .unwrap_or((None, 0));

        Self { path, last_mod, last_len, last_hash: 0 }
    }

    /// 检查 WAL 是否有新增通知写入；无变化时仅一次 metadata 查询（几乎 0% CPU）
    pub fn poll(&mut self) -> Option<IslandNotification> {
        let path = self.path.as_ref()?;
        let meta = fs::metadata(path).ok()?;
        let cur_mod = meta.modified().ok();
        let cur_len = meta.len();

        if cur_mod == self.last_mod && cur_len == self.last_len {
            return None;
        }

        // 若 WAL 刚被 SQLite Checkpoint 截断缩小，则从头扫描尾部 32KB；否则仅读新增区 + 4KB 重叠区
        let read_start = if cur_len > self.last_len {
            self.last_len.saturating_sub(4096)
        } else {
            cur_len.saturating_sub(32 * 1024)
        };
        let to_read = (cur_len.saturating_sub(read_start)).min(128 * 1024) as usize;
        self.last_mod = cur_mod;
        self.last_len = cur_len;

        if to_read < 20 {
            return None;
        }

        let mut file = OpenOptions::new().read(true).share_mode(SHARE_ALL).open(path).ok()?;
        file.seek(SeekFrom::Start(read_start)).ok()?;
        let mut buf = vec![0u8; to_read];
        let n = file.read(&mut buf).ok()?;
        buf.truncate(n);

        let text = String::from_utf8_lossy(&buf);
        let parsed = extract_latest_toast_xml(&text)?;
        let sig = fnv1a_hash(&parsed.raw_sig);
        if sig == self.last_hash {
            return None;
        }
        self.last_hash = sig;

        let jump = find_im_main_window(parsed.kind);
        Some(IslandNotification::detailed(
            parsed.kind,
            parsed.app_name,
            parsed.sender,
            parsed.content,
            jump,
        ))
    }
}

struct ParsedToast {
    kind: NotifyKind,
    app_name: String,
    sender: Option<String>,
    content: Option<String>,
    raw_sig: String,
}

/// 从 WAL 增量文本末尾提取最新一条标准 Windows Toast XML 的应用来源、发件人与消息内容
fn extract_latest_toast_xml(chunk: &str) -> Option<ParsedToast> {
    let end_tag = "</toast>";
    let end_idx = chunk.rfind(end_tag)?;
    let prefix = &chunk[..end_idx];
    let start_idx = prefix.rfind("<toast")?;
    let xml = &chunk[start_idx..end_idx + end_tag.len()];

    let texts = extract_xml_text_nodes(xml);
    if texts.is_empty() {
        return None;
    }

    // 结合 XML 与其前面 256 字节中的 AppId/包名线索判别通知来源
    let ctx_start = start_idx.saturating_sub(256);
    let ctx_slice = &chunk[ctx_start..end_idx + end_tag.len()];
    let (kind, app_name) = detect_source_from_context(ctx_slice, &texts[0]);

    let (sender, content) = if texts.len() >= 2 {
        let joined = texts[1..].join(" · ");
        (Some(texts[0].clone()), Some(joined))
    } else {
        (None, Some(texts[0].clone()))
    };

    Some(ParsedToast {
        kind,
        app_name,
        sender,
        content,
        raw_sig: format!("{}|{}", texts[0], texts.get(1).map(|s| s.as_str()).unwrap_or("")),
    })
}

fn detect_source_from_context(ctx: &str, first_text: &str) -> (NotifyKind, String) {
    let low = ctx.to_ascii_lowercase();
    if ctx.contains("微信") || low.contains("weixin") || low.contains("wechat") {
        (NotifyKind::WeChat, "微信".into())
    } else if low.contains("wxwork") || ctx.contains("企业微信") {
        (NotifyKind::WeChat, "企业微信".into())
    } else if low.contains("tencent.qq") || low.contains("\\qq.exe") || ctx.contains("QQ") {
        (NotifyKind::Qq, "QQ".into())
    } else if low.contains("feishu") || low.contains("lark") || ctx.contains("飞书") {
        (NotifyKind::System, "飞书".into())
    } else if low.contains("dingtalk") || ctx.contains("钉钉") {
        (NotifyKind::System, "钉钉".into())
    } else {
        let k = classify_app_kind(first_text);
        let name = match k {
            NotifyKind::WeChat => "微信",
            NotifyKind::Qq => "QQ",
            NotifyKind::System => "系统通知",
        };
        (k, name.into())
    }
}

fn extract_xml_text_nodes(xml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(open) = rest.find("<text") {
        rest = &rest[open + 5..];
        let Some(gt) = rest.find('>') else { break };
        let header = &rest[..gt];
        rest = &rest[gt + 1..];
        if header.ends_with('/') {
            continue;
        }
        let Some(close) = rest.find("</text>") else { break };
        let decoded = decode_xml_entities(rest[..close].trim());
        if !decoded.is_empty() && !out.contains(&decoded) {
            out.push(decoded);
        }
        rest = &rest[close + 7..];
        if out.len() >= 4 {
            break;
        }
    }
    out
}

fn decode_xml_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

fn fnv1a_hash(s: &str) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for &b in s.as_bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_wechat_toast_xml_sender_and_content() {
        let sample = r#"xxWeixin.exeyy<toast launch="chat"><visual><binding template="ToastGeneric"><text>林清许</text><text>晚上 7 点 &amp; 一起吃饭吗？</text></binding></visual></toast>"#;
        let parsed = extract_latest_toast_xml(sample).expect("应成功提取 Toast XML");
        assert_eq!(parsed.kind, NotifyKind::WeChat);
        assert_eq!(parsed.app_name, "微信");
        assert_eq!(parsed.sender.as_deref(), Some("林清许"));
        assert_eq!(parsed.content.as_deref(), Some("晚上 7 点 & 一起吃饭吗？"));
    }
}
