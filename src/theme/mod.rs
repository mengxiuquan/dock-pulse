// 高奢视觉主题引擎（默认纯黑液态水滴 × 冰蓝流光跑马灯，内置 4 套风格一键轮换）

pub mod metrics;
pub mod palette;

/// 内置四套灵动岛视觉主题
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemePreset {
    /// 黑曜水滴 · 冰蓝流光（默认）：纯黑液态水滴表面 + 冰蓝环绕跑马灯 + 动态水波涟漪
    DropletBlue,
    /// 曜石高奢黑瓷：深曜石静态微渐变 + 顶边亮白菲涅尔高光 + 徕卡朱红点睛（超低功耗）
    ObsidianPro,
    /// 暖米澎湃瓷釉：温润象牙陶瓷渐变 + 发丝暖灰描边 + 徕卡小红点
    EditorialAlabaster,
    /// 暗夜酒红高定：深勃艮第丝绒黑曜 + 香槟金光学高光环与双色流体声波
    CoutureNoir,
}

impl Default for ThemePreset {
    fn default() -> Self {
        Self::DropletBlue
    }
}

impl ThemePreset {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DropletBlue => "droplet_blue",
            Self::ObsidianPro => "obsidian_pro",
            Self::EditorialAlabaster => "editorial_alabaster",
            Self::CoutureNoir => "couture_noir",
        }
    }

    pub fn display_name_zh(self) -> &'static str {
        match self {
            Self::DropletBlue => "黑曜水滴 · 冰蓝跑马灯（默认）",
            Self::ObsidianPro => "曜石高奢黑瓷（静态省电）",
            Self::EditorialAlabaster => "暖米澎湃瓷釉",
            Self::CoutureNoir => "暗夜酒红高定",
        }
    }

    pub fn short_label_zh(self) -> &'static str {
        match self {
            Self::DropletBlue => "水滴",
            Self::ObsidianPro => "曜石",
            Self::EditorialAlabaster => "瓷釉",
            Self::CoutureNoir => "高定",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "obsidian_pro" | "obsidian" => Self::ObsidianPro,
            "editorial_alabaster" | "alabaster" | "light" => Self::EditorialAlabaster,
            "couture_noir" | "noir" => Self::CoutureNoir,
            _ => Self::DropletBlue,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::DropletBlue => Self::ObsidianPro,
            Self::ObsidianPro => Self::EditorialAlabaster,
            Self::EditorialAlabaster => Self::CoutureNoir,
            Self::CoutureNoir => Self::DropletBlue,
        }
    }

    pub fn prefers_dark_chrome(self) -> bool {
        !matches!(self, Self::EditorialAlabaster)
    }

    /// 当前主题是否启用持续冰蓝跑马灯与液态水滴动态特效
    pub fn has_droplet_marquee(self) -> bool {
        matches!(self, Self::DropletBlue)
    }
}
