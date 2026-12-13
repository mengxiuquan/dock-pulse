// 主题色盘基础结构与路由（8 款实体器物色盘详见 palette_craft.rs）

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

/// 单窗体高奢灵动岛完整色盘
#[derive(Clone, Copy, Debug)]
pub struct ThemePalette {
    pub bg_top: Rgba,
    pub bg_bottom: Rgba,
    pub border_top: Rgba,
    pub border_bottom: Rgba,
    #[allow(dead_code)]
    pub top_sheen: Rgba,
    pub shadow_color: Rgba,
    pub shadow_strength: f32,

    pub subcard_bg: Rgba,
    pub subcard_border: Rgba,
    pub pill_active_bg: Rgba,
    pub divider: Rgba,
    pub track_bg: Rgba,

    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_muted: Rgba,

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
            ThemePreset::MechaAmber => Self::mecha_amber(),
            ThemePreset::LiquidSplit => Self::liquid_split(),
            ThemePreset::VacuumTube => Self::vacuum_tube(),
            ThemePreset::EmeraldCrystal => Self::emerald_crystal(),
            ThemePreset::BraunCeramic => Self::braun_ceramic(),
            ThemePreset::SwissHorology => Self::swiss_horology(),
            ThemePreset::WedgwoodPorcelain => Self::wedgwood_porcelain(),
            ThemePreset::TravertineVilla => Self::travertine_villa(),
            ThemePreset::EuropeanWalnut => Self::european_walnut(),
            ThemePreset::OpticalGlass => Self::optical_glass(),
            ThemePreset::MechaFrost => Self::mecha_frost(),
            ThemePreset::LabAcrylic => Self::lab_acrylic(),
            ThemePreset::AmberDrop => Self::amber_drop(),
            ThemePreset::FlipClock => Self::flip_clock(),
            ThemePreset::CrescentGlass => Self::crescent_glass(),
        }
    }

    /// 9. 欧式典藏胡桃木 × 复古黄铜：深烘焙黑胡桃实木纹 + 拉丝复古黄铜双嵌边
    pub const fn european_walnut() -> Self {
        Self {
            bg_top: Rgba::from_rgb(46, 30, 20, 0.96),
            bg_bottom: Rgba::from_rgb(24, 15, 10, 0.98),
            border_top: Rgba::from_rgb(234, 198, 134, 0.74),
            border_bottom: Rgba::from_rgb(108, 78, 36, 0.56),
            top_sheen: Rgba::from_rgb(255, 240, 214, 0.16),
            shadow_color: Rgba::from_rgb(12, 6, 2, 1.0),
            shadow_strength: 0.44,

            subcard_bg: Rgba::from_rgb(16, 10, 6, 0.48),
            subcard_border: Rgba::from_rgb(214, 174, 104, 0.24),
            pill_active_bg: Rgba::from_rgb(214, 174, 104, 0.22),
            divider: Rgba::from_rgb(216, 176, 108, 0.20),
            track_bg: Rgba::from_rgb(245, 228, 198, 0.12),

            text_primary: Rgba::from_rgb(246, 236, 218, 0.98),
            text_secondary: Rgba::from_rgb(206, 184, 150, 0.92),
            text_muted: Rgba::from_rgb(154, 130, 98, 0.90),

            accent: Rgba::from_rgb(217, 176, 106, 1.0),
            accent_soft: Rgba::from_rgb(217, 176, 106, 0.20),
            wave_primary: Rgba::from_rgb(224, 182, 110, 0.96),
            wave_secondary: Rgba::from_rgb(244, 232, 210, 0.86),
            warn: Rgba::from_rgb(228, 156, 58, 1.0),
            crit: Rgba::from_rgb(216, 82, 68, 1.0),
            wechat_green: Rgba::from_rgb(34, 178, 102, 1.0),
            system_blue: Rgba::from_rgb(106, 166, 218, 1.0),
        }
    }

    /// 依据温度平滑计算语义颜色（正常主色 -> 暖琥珀 -> 预警红）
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
        let p = ThemePalette::mecha_amber();
        assert_eq!(p.temp_color(Some(50.0), 65.0, 80.0), p.text_primary);
        assert_eq!(p.temp_color(Some(65.0), 65.0, 80.0), p.warn);
        assert_eq!(p.temp_color(Some(85.0), 65.0, 80.0), p.crit);
        assert_eq!(p.temp_color(None, 65.0, 80.0), p.text_primary);
    }
}
