// 高奢光学玻璃主题色彩系统（RGBA 0.0..1.0，无损转 Direct2D D2D1_COLOR_F）
// 包含顶部/底部垂直玻璃渐变、菲涅尔高光环渐变、内嵌子卡表面、柔阴影强度与平滑语义温控色。

use super::ThemePreset;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    pub const fn from_rgb(r: u8, g: u8, b: u8, a: f32) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a,
        }
    }

    pub const fn with_alpha(self, a: f32) -> Self {
        Self { a, ..self }
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        let k = t.clamp(0.0, 1.0);
        Self {
            r: self.r + (other.r - self.r) * k,
            g: self.g + (other.g - self.g) * k,
            b: self.b + (other.b - self.b) * k,
            a: self.a + (other.a - self.a) * k,
        }
    }
}

/// 单窗体高奢灵动岛色盘
#[derive(Clone, Copy, Debug)]
pub struct ThemePalette {
    // 灵动岛主体垂直光学渐变玻璃
    pub bg_top: Rgba,
    pub bg_bottom: Rgba,
    // 顶部到低部菲涅尔光学高光描边渐变
    pub border_top: Rgba,
    pub border_bottom: Rgba,
    // 顶部内部极细光泽切面
    pub top_sheen: Rgba,
    // 投影主色与最大接触阴影不透明度
    pub shadow_color: Rgba,
    pub shadow_strength: f32,

    // 展开态内嵌次级卡片与交互微按钮表面
    pub subcard_bg: Rgba,
    pub subcard_border: Rgba,
    pub pill_active_bg: Rgba,
    pub divider: Rgba,
    pub track_bg: Rgba,

    // 文字三级视觉阶梯
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_muted: Rgba,

    // 品牌点睛、声波双色与温控/通知语义色
    pub accent: Rgba,
    pub accent_soft: Rgba,
    pub wave_primary: Rgba,
    pub wave_secondary: Rgba,
    pub warn: Rgba,
    pub crit: Rgba,
    pub wechat_green: Rgba,
    pub system_blue: Rgba,
}

impl ThemePalette {
    pub fn for_preset(preset: ThemePreset) -> Self {
        match preset {
            ThemePreset::EuropeanWalnut => Self::european_walnut(),
            ThemePreset::DropletBlue => Self::droplet_blue(),
            ThemePreset::ObsidianPro => Self::obsidian_pro(),
            ThemePreset::EditorialAlabaster => Self::editorial_alabaster(),
            ThemePreset::CoutureNoir => Self::couture_noir(),
        }
    }

    /// 欧式典藏胡桃木 × 复古黄铜（默认）：劳斯莱斯实木仪表台 × 瑞士机械表盘色阶，零电子塑料感
    pub const fn european_walnut() -> Self {
        Self {
            bg_top: Rgba::from_rgb(46, 30, 20, 0.96),
            bg_bottom: Rgba::from_rgb(24, 15, 10, 0.98),
            border_top: Rgba::from_rgb(234, 198, 134, 0.74),    // 受光面拉丝复古黄铜
            border_bottom: Rgba::from_rgb(108, 78, 36, 0.56),   // 背光面沉稳古铜
            top_sheen: Rgba::from_rgb(255, 240, 214, 0.16),     // 法国虫胶清漆温润反光
            shadow_color: Rgba::from_rgb(12, 6, 2, 1.0),
            shadow_strength: 0.44,

            subcard_bg: Rgba::from_rgb(16, 10, 6, 0.48),        // 实木凹槽表盘底
            subcard_border: Rgba::from_rgb(214, 174, 104, 0.24),
            pill_active_bg: Rgba::from_rgb(214, 174, 104, 0.22),
            divider: Rgba::from_rgb(216, 176, 108, 0.20),
            track_bg: Rgba::from_rgb(245, 228, 198, 0.12),

            text_primary: Rgba::from_rgb(246, 236, 218, 0.98),  // 暖象牙羊皮纸白
            text_secondary: Rgba::from_rgb(206, 184, 150, 0.92),
            text_muted: Rgba::from_rgb(154, 130, 98, 0.90),

            accent: Rgba::from_rgb(217, 176, 106, 1.0),         // 锻造复古黄铜金
            accent_soft: Rgba::from_rgb(217, 176, 106, 0.20),
            wave_primary: Rgba::from_rgb(224, 182, 110, 0.96),
            wave_secondary: Rgba::from_rgb(244, 232, 210, 0.86),
            warn: Rgba::from_rgb(228, 156, 58, 1.0),
            crit: Rgba::from_rgb(216, 82, 68, 1.0),             // 深红玛瑙警戒色
            wechat_green: Rgba::from_rgb(34, 178, 102, 1.0),    // 沉稳祖母绿（融入木质调性）
            system_blue: Rgba::from_rgb(106, 166, 218, 1.0),
        }
    }

    /// 黑曜水滴 · 冰蓝跑马灯（默认）：纯黑 OLED 液态底色 + 冰晶电蓝流光 + 极清冷白读数
    pub const fn droplet_blue() -> Self {
        Self {
            bg_top: Rgba::from_rgb(5, 7, 11, 0.99),
            bg_bottom: Rgba::from_rgb(0, 0, 0, 0.995),
            border_top: Rgba::from_rgb(42, 168, 255, 0.32),
            border_bottom: Rgba::from_rgb(12, 92, 224, 0.18),
            top_sheen: Rgba::from_rgb(180, 232, 255, 0.20),
            shadow_color: Rgba::from_rgb(0, 6, 18, 1.0),
            shadow_strength: 0.50,

            subcard_bg: Rgba::from_rgb(20, 44, 78, 0.20),
            subcard_border: Rgba::from_rgb(56, 172, 255, 0.20),
            pill_active_bg: Rgba::from_rgb(38, 152, 255, 0.24),
            divider: Rgba::from_rgb(64, 168, 255, 0.16),
            track_bg: Rgba::from_rgb(255, 255, 255, 0.09),

            text_primary: Rgba::from_rgb(242, 248, 255, 0.99),
            text_secondary: Rgba::from_rgb(172, 200, 228, 0.90),
            text_muted: Rgba::from_rgb(112, 140, 170, 0.88),

            accent: Rgba::from_rgb(42, 178, 255, 1.0),          // 冰晶电蓝
            accent_soft: Rgba::from_rgb(34, 156, 255, 0.20),
            wave_primary: Rgba::from_rgb(46, 188, 255, 0.98),
            wave_secondary: Rgba::from_rgb(186, 238, 255, 0.92),
            warn: Rgba::from_rgb(245, 176, 65, 1.0),
            crit: Rgba::from_rgb(255, 92, 92, 1.0),
            wechat_green: Rgba::from_rgb(16, 204, 108, 1.0),
            system_blue: Rgba::from_rgb(58, 184, 255, 1.0),
        }
    }

    /// 曜石高奢黑瓷（默认）：深邃微冷黑曜垂直渐变 + 亮白顶边菲涅尔光泽 + 徕卡朱红点睛
    pub const fn obsidian_pro() -> Self {
        Self {
            bg_top: Rgba::from_rgb(38, 40, 46, 0.93),
            bg_bottom: Rgba::from_rgb(17, 18, 22, 0.96),
            border_top: Rgba::from_rgb(255, 255, 255, 0.24),
            border_bottom: Rgba::from_rgb(255, 255, 255, 0.06),
            top_sheen: Rgba::from_rgb(255, 255, 255, 0.14),
            shadow_color: Rgba::from_rgb(0, 0, 0, 1.0),
            shadow_strength: 0.42,

            subcard_bg: Rgba::from_rgb(255, 255, 255, 0.05),
            subcard_border: Rgba::from_rgb(255, 255, 255, 0.09),
            pill_active_bg: Rgba::from_rgb(255, 255, 255, 0.12),
            divider: Rgba::from_rgb(255, 255, 255, 0.09),
            track_bg: Rgba::from_rgb(255, 255, 255, 0.10),

            text_primary: Rgba::from_rgb(245, 243, 238, 0.98),
            text_secondary: Rgba::from_rgb(186, 190, 198, 0.88),
            text_muted: Rgba::from_rgb(134, 138, 148, 0.85),

            accent: Rgba::from_rgb(228, 76, 52, 1.0),          // 徕卡朱红
            accent_soft: Rgba::from_rgb(228, 76, 52, 0.18),
            wave_primary: Rgba::from_rgb(236, 92, 66, 0.96),
            wave_secondary: Rgba::from_rgb(244, 238, 228, 0.88),
            warn: Rgba::from_rgb(245, 176, 65, 1.0),
            crit: Rgba::from_rgb(255, 92, 92, 1.0),
            wechat_green: Rgba::from_rgb(16, 198, 102, 1.0),
            system_blue: Rgba::from_rgb(78, 166, 255, 1.0),
        }
    }

    /// 暖米澎湃瓷釉：温润象牙瓷釉垂直渐变 + 珍珠白顶部折光 + 温润深墨排版
    pub const fn editorial_alabaster() -> Self {
        Self {
            bg_top: Rgba::from_rgb(251, 248, 243, 0.95),
            bg_bottom: Rgba::from_rgb(235, 229, 219, 0.96),
            border_top: Rgba::from_rgb(255, 255, 255, 0.92),
            border_bottom: Rgba::from_rgb(48, 40, 32, 0.16),
            top_sheen: Rgba::from_rgb(255, 255, 255, 0.65),
            shadow_color: Rgba::from_rgb(22, 18, 14, 1.0),
            shadow_strength: 0.26,

            subcard_bg: Rgba::from_rgb(28, 24, 20, 0.045),
            subcard_border: Rgba::from_rgb(28, 24, 20, 0.09),
            pill_active_bg: Rgba::from_rgb(28, 24, 20, 0.09),
            divider: Rgba::from_rgb(32, 26, 20, 0.10),
            track_bg: Rgba::from_rgb(32, 26, 20, 0.10),

            text_primary: Rgba::from_rgb(24, 22, 20, 0.96),
            text_secondary: Rgba::from_rgb(76, 70, 64, 0.90),
            text_muted: Rgba::from_rgb(122, 114, 106, 0.88),

            accent: Rgba::from_rgb(217, 66, 43, 1.0),
            accent_soft: Rgba::from_rgb(217, 66, 43, 0.15),
            wave_primary: Rgba::from_rgb(217, 66, 43, 0.96),
            wave_secondary: Rgba::from_rgb(64, 58, 52, 0.78),
            warn: Rgba::from_rgb(198, 125, 26, 1.0),
            crit: Rgba::from_rgb(206, 48, 42, 1.0),
            wechat_green: Rgba::from_rgb(7, 178, 88, 1.0),
            system_blue: Rgba::from_rgb(36, 126, 228, 1.0),
        }
    }

    /// 暗夜酒红高定：勃艮第丝绒黑曜渐变 + 香槟金高光边框 + 香槟金/酒红双层声浪
    pub const fn couture_noir() -> Self {
        Self {
            bg_top: Rgba::from_rgb(44, 27, 31, 0.94),
            bg_bottom: Rgba::from_rgb(19, 12, 14, 0.96),
            border_top: Rgba::from_rgb(244, 214, 174, 0.30),
            border_bottom: Rgba::from_rgb(244, 214, 174, 0.08),
            top_sheen: Rgba::from_rgb(248, 224, 190, 0.16),
            shadow_color: Rgba::from_rgb(8, 2, 4, 1.0),
            shadow_strength: 0.45,

            subcard_bg: Rgba::from_rgb(246, 226, 198, 0.055),
            subcard_border: Rgba::from_rgb(246, 226, 198, 0.11),
            pill_active_bg: Rgba::from_rgb(246, 226, 198, 0.13),
            divider: Rgba::from_rgb(236, 206, 172, 0.10),
            track_bg: Rgba::from_rgb(244, 232, 214, 0.11),

            text_primary: Rgba::from_rgb(247, 239, 228, 0.98),
            text_secondary: Rgba::from_rgb(198, 184, 168, 0.88),
            text_muted: Rgba::from_rgb(148, 134, 122, 0.85),

            accent: Rgba::from_rgb(224, 186, 136, 1.0),        // 香槟金
            accent_soft: Rgba::from_rgb(224, 186, 136, 0.18),
            wave_primary: Rgba::from_rgb(224, 186, 136, 0.96),
            wave_secondary: Rgba::from_rgb(192, 62, 78, 0.90),
            warn: Rgba::from_rgb(236, 172, 66, 1.0),
            crit: Rgba::from_rgb(238, 78, 84, 1.0),
            wechat_green: Rgba::from_rgb(26, 204, 114, 1.0),
            system_blue: Rgba::from_rgb(112, 182, 255, 1.0),
        }
    }

    /// 依据当前温度平滑插值语义颜色（正常主色 -> 暖琥珀 -> 珊瑚预警红）
    pub fn temp_color(&self, temp_c: Option<f32>, warn_c: f32, crit_c: f32) -> Rgba {
        let Some(t) = temp_c else {
            return self.text_primary;
        };
        if !t.is_finite() || t < warn_c {
            return self.text_primary;
        }
        if t >= crit_c {
            return self.crit;
        }
        let span = (crit_c - warn_c).max(1.0);
        let ratio = ((t - warn_c) / span).clamp(0.0, 1.0);
        self.warn.lerp(self.crit, ratio)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_temp_color_thresholds() {
        let p = ThemePalette::obsidian_pro();
        assert_eq!(p.temp_color(Some(50.0), 65.0, 80.0), p.text_primary);
        assert_eq!(p.temp_color(Some(65.0), 65.0, 80.0), p.warn);
        assert_eq!(p.temp_color(Some(85.0), 65.0, 80.0), p.crit);
        assert_eq!(p.temp_color(None, 65.0, 80.0), p.text_primary);
    }
}
