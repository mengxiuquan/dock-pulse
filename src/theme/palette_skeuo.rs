// 4 款极致拟物光影主题色盘（实验室铝亚克力 / 琥珀吹制玻璃 / 机械翻页铝表 / 新月悬浮冰弧）

use super::palette::{Rgba, ThemePalette};

impl ThemePalette {
    /// 12. 实验室铝 · 阶梯亚克力：CNC 哑光银白铝座 + 厚透明亚克力折光盖 + 暖橘点阵 + 亮钴蓝上行
    pub const fn lab_acrylic() -> Self {
        Self {
            bg_top: Rgba::from_rgb(246, 246, 244, 0.94),
            bg_bottom: Rgba::from_rgb(228, 229, 226, 0.97),
            border_top: Rgba::from_rgb(255, 255, 255, 0.98),
            border_bottom: Rgba::from_rgb(148, 148, 144, 0.88),
            top_sheen: Rgba::from_rgb(255, 255, 255, 0.90),
            shadow_color: Rgba::from_rgb(48, 42, 34, 1.0),
            shadow_strength: 0.34,

            subcard_bg: Rgba::from_rgb(38, 38, 36, 0.045),
            subcard_border: Rgba::from_rgb(138, 138, 134, 0.24),
            pill_active_bg: Rgba::from_rgb(48, 102, 224, 0.14),
            divider: Rgba::from_rgb(146, 146, 142, 0.20),
            track_bg: Rgba::from_rgb(168, 168, 166, 0.42),

            text_primary: Rgba::from_rgb(18, 20, 22, 0.98),
            text_secondary: Rgba::from_rgb(48, 102, 224, 0.98),    // 精密亮钴蓝 ↑
            text_muted: Rgba::from_rgb(112, 114, 118, 0.92),

            accent: Rgba::from_rgb(48, 102, 224, 1.0),
            accent_soft: Rgba::from_rgb(48, 102, 224, 0.16),
            wave_primary: Rgba::from_rgb(70, 72, 76, 0.94),
            wave_secondary: Rgba::from_rgb(190, 192, 196, 0.56),
            warn: Rgba::from_rgb(226, 98, 62, 1.0),                // 实验室橘红点阵
            crit: Rgba::from_rgb(232, 68, 32, 1.0),                // 橙红穹顶主钮
            wechat_green: Rgba::from_rgb(22, 176, 96, 1.0),
            system_blue: Rgba::from_rgb(48, 102, 224, 1.0),
        }
    }

    /// 13. 琥珀液滴 · 吹制玻璃：暖焦糖透明吹制玻璃体 + 阳光焦散光斑 + 琥珀古铜微仪表
    pub const fn amber_drop() -> Self {
        Self {
            bg_top: Rgba::from_rgb(252, 242, 228, 0.88),
            bg_bottom: Rgba::from_rgb(232, 206, 174, 0.92),
            border_top: Rgba::from_rgb(255, 250, 242, 0.96),
            border_bottom: Rgba::from_rgb(146, 98, 56, 0.84),
            top_sheen: Rgba::from_rgb(255, 252, 244, 0.94),
            shadow_color: Rgba::from_rgb(92, 64, 38, 1.0),
            shadow_strength: 0.30,

            subcard_bg: Rgba::from_rgb(118, 72, 34, 0.065),
            subcard_border: Rgba::from_rgb(164, 116, 70, 0.28),
            pill_active_bg: Rgba::from_rgb(206, 118, 48, 0.18),
            divider: Rgba::from_rgb(164, 116, 70, 0.22),
            track_bg: Rgba::from_rgb(164, 118, 76, 0.36),

            text_primary: Rgba::from_rgb(56, 34, 18, 0.98),        // 烘焙深琥珀棕字
            text_secondary: Rgba::from_rgb(208, 112, 38, 0.98),    // 焦糖琥珀橘 ↑
            text_muted: Rgba::from_rgb(138, 100, 66, 0.92),

            accent: Rgba::from_rgb(208, 112, 38, 1.0),
            accent_soft: Rgba::from_rgb(208, 112, 38, 0.18),
            wave_primary: Rgba::from_rgb(162, 102, 52, 0.94),      // 暖古铜声波柱
            wave_secondary: Rgba::from_rgb(212, 176, 138, 0.56),
            warn: Rgba::from_rgb(232, 126, 44, 1.0),
            crit: Rgba::from_rgb(206, 68, 42, 1.0),
            wechat_green: Rgba::from_rgb(36, 168, 92, 1.0),
            system_blue: Rgba::from_rgb(76, 132, 186, 1.0),
        }
    }

    /// 14. 机械翻页 · 拉丝铝表：CNC 阳极拉丝银铝机身 + 深黑翻页数字视窗 + 暖钨丝声波
    pub const fn flip_clock() -> Self {
        Self {
            bg_top: Rgba::from_rgb(232, 236, 240, 0.98),
            bg_bottom: Rgba::from_rgb(196, 202, 208, 0.99),
            border_top: Rgba::from_rgb(255, 255, 255, 0.96),
            border_bottom: Rgba::from_rgb(112, 118, 126, 0.92),
            top_sheen: Rgba::from_rgb(255, 255, 255, 0.85),
            shadow_color: Rgba::from_rgb(32, 40, 50, 1.0),
            shadow_strength: 0.36,

            subcard_bg: Rgba::from_rgb(24, 28, 34, 0.075),
            subcard_border: Rgba::from_rgb(122, 128, 136, 0.36),
            pill_active_bg: Rgba::from_rgb(56, 74, 98, 0.16),
            divider: Rgba::from_rgb(138, 144, 152, 0.42),
            track_bg: Rgba::from_rgb(96, 102, 110, 0.36),

            text_primary: Rgba::from_rgb(24, 28, 34, 0.98),        // 面板金属字
            text_secondary: Rgba::from_rgb(136, 184, 232, 0.98),   // 机械窗冰蓝 ↑
            text_muted: Rgba::from_rgb(44, 48, 56, 0.96),          // 拉丝铝蚀刻深石墨标签

            accent: Rgba::from_rgb(242, 166, 86, 1.0),             // 暖钨丝刻度光
            accent_soft: Rgba::from_rgb(242, 166, 86, 0.20),
            wave_primary: Rgba::from_rgb(255, 212, 142, 0.98),     // 暖白琥珀钨丝灯柱
            wave_secondary: Rgba::from_rgb(52, 54, 58, 0.88),      // 深黑机械灯槽
            warn: Rgba::from_rgb(244, 146, 58, 1.0),
            crit: Rgba::from_rgb(206, 42, 46, 1.0),
            wechat_green: Rgba::from_rgb(28, 178, 98, 1.0),
            system_blue: Rgba::from_rgb(118, 174, 228, 1.0),
        }
    }

    /// 15. 新月冰弧 · 悬浮玻璃：优雅上扬弯月高透冰玻璃翼 + 蓝紫渐变声波 + 悬浮水滴展开坠
    pub const fn crescent_glass() -> Self {
        Self {
            bg_top: Rgba::from_rgb(248, 251, 255, 0.86),
            bg_bottom: Rgba::from_rgb(226, 236, 248, 0.90),
            border_top: Rgba::from_rgb(255, 255, 255, 0.98),
            border_bottom: Rgba::from_rgb(152, 172, 198, 0.86),
            top_sheen: Rgba::from_rgb(255, 255, 255, 0.94),
            shadow_color: Rgba::from_rgb(56, 74, 102, 1.0),
            shadow_strength: 0.24,

            subcard_bg: Rgba::from_rgb(54, 78, 122, 0.05),
            subcard_border: Rgba::from_rgb(144, 166, 202, 0.28),
            pill_active_bg: Rgba::from_rgb(66, 118, 232, 0.15),
            divider: Rgba::from_rgb(152, 170, 198, 0.24),
            track_bg: Rgba::from_rgb(176, 192, 218, 0.56),

            text_primary: Rgba::from_rgb(22, 28, 40, 0.98),
            text_secondary: Rgba::from_rgb(54, 116, 224, 0.98),    // 天空海蓝 ↑
            text_muted: Rgba::from_rgb(110, 124, 146, 0.92),

            accent: Rgba::from_rgb(64, 122, 236, 1.0),
            accent_soft: Rgba::from_rgb(64, 122, 236, 0.16),
            wave_primary: Rgba::from_rgb(96, 102, 224, 0.96),      // 靛蓝紫声波
            wave_secondary: Rgba::from_rgb(146, 182, 242, 0.86),
            warn: Rgba::from_rgb(242, 106, 78, 1.0),               // 暖珊瑚弧光
            crit: Rgba::from_rgb(242, 68, 58, 1.0),
            wechat_green: Rgba::from_rgb(24, 176, 98, 1.0),
            system_blue: Rgba::from_rgb(64, 122, 236, 1.0),
        }
    }
}
