// 应用配置数据模型与默认值
// 聚焦单窗体高奢灵动岛：支持绿色便携同目录 config.toml 持久化，只读目录自动回退 %APPDATA%。

pub mod autostart;
pub mod codec;

use crate::theme::ThemePreset;

/// 窗口背景材质偏好（默认 SolidAlpha 以完整支持高奢连续圆角、柔阴影与渐变玻璃）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackdropMode {
    Acrylic,
    SolidAlpha,
}

impl Default for BackdropMode {
    fn default() -> Self {
        Self::SolidAlpha
    }
}

impl BackdropMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Acrylic => "acrylic",
            Self::SolidAlpha => "solid_alpha",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "acrylic" => Self::Acrylic,
            _ => Self::SolidAlpha,
        }
    }
}

/// 主程序完整配置
#[derive(Clone, Debug, PartialEq)]
pub struct AppConfig {
    /// 灵动岛锚点（以胶囊本体水平中心 X 与顶边 Y 记录，-1 表示自动顶边正居中）
    pub center_x: i32,
    pub top_y: i32,
    pub auto_center_top: bool,

    /// 视觉主题、窗口行为与通知隐私保护
    pub theme: ThemePreset,
    pub backdrop: BackdropMode,
    pub click_through: bool,
    pub edge_snap: bool,
    pub enable_audio_wave: bool,
    pub notify_privacy_mode: bool,

    /// 传感器采集与温控阈值
    pub interval_ms: u64,
    pub warn_temp_c: f32,
    pub crit_temp_c: f32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            center_x: -1,
            top_y: -1,
            auto_center_top: true,
            theme: ThemePreset::EuropeanWalnut,
            backdrop: BackdropMode::SolidAlpha,
            click_through: false,
            edge_snap: true,
            enable_audio_wave: true,
            notify_privacy_mode: false,
            interval_ms: 1000,
            warn_temp_c: 65.0,
            crit_temp_c: 80.0,
        }
    }
}
