// 高奢视觉主题引擎（默认欧式典藏胡桃木 × 复古黄铜，内置 5 套材质风格一键轮换）

pub mod metrics;
pub mod palette;

/// 内置五套灵动岛视觉主题
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemePreset {
    /// 欧式典藏胡桃木 × 复古黄铜（默认）：真实欧式黑胡桃木纹 + 双金线黄铜镶嵌 + 古典衬线表盘
    EuropeanWalnut,
    /// 黑曜水滴 · 冰蓝跑马灯：纯黑液态水滴表面 + 冰蓝环绕跑马灯 + 动态水波涟漪
    DropletBlue,
    /// 曜石高奢黑瓷：深曜石静态微渐变 + 顶边亮白菲涅尔高光 + 徕卡朱红点睛（极致省电）
    ObsidianPro,
    /// 暖米澎湃瓷釉：温润象牙陶瓷渐变 + 发丝暖灰描边 + 徕卡小红点
    EditorialAlabaster,
    /// 暗夜酒红高定：深勃艮第丝绒黑曜 + 香槟金光学高光环与双色流体声波
    CoutureNoir,
}

impl Default for ThemePreset {
    fn default() -> Self {
        Self::EuropeanWalnut
    }
}

impl ThemePreset {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::EuropeanWalnut => "european_walnut",
            Self::DropletBlue => "droplet_blue",
            Self::ObsidianPro => "obsidian_pro",
            Self::EditorialAlabaster => "editorial_alabaster",
            Self::CoutureNoir => "couture_noir",
        }
    }

    pub fn display_name_zh(self) -> &'static str {
        match self {
            Self::EuropeanWalnut => "欧式胡桃木 · 复古黄铜（默认）",
            Self::DropletBlue => "黑曜水滴 · 冰蓝跑马灯",
            Self::ObsidianPro => "曜石高奢黑瓷（静音省电）",
            Self::EditorialAlabaster => "暖米澎湃瓷釉",
            Self::CoutureNoir => "暗夜酒红高定",
        }
    }

    pub fn short_label_zh(self) -> &'static str {
        match self {
            Self::EuropeanWalnut => "胡桃木",
            Self::DropletBlue => "水滴",
            Self::ObsidianPro => "曜石",
            Self::EditorialAlabaster => "瓷釉",
            Self::CoutureNoir => "高定",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "droplet_blue" | "droplet" => Self::DropletBlue,
            "obsidian_pro" | "obsidian" => Self::ObsidianPro,
            "editorial_alabaster" | "alabaster" | "light" => Self::EditorialAlabaster,
            "couture_noir" | "noir" => Self::CoutureNoir,
            _ => Self::EuropeanWalnut,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::EuropeanWalnut => Self::DropletBlue,
            Self::DropletBlue => Self::ObsidianPro,
            Self::ObsidianPro => Self::EditorialAlabaster,
            Self::EditorialAlabaster => Self::CoutureNoir,
            Self::CoutureNoir => Self::EuropeanWalnut,
        }
    }

    pub fn prefers_dark_chrome(self) -> bool {
        !matches!(self, Self::EditorialAlabaster)
    }

    /// 是否启用欧式实木木纹与复古黄铜双嵌边工艺
    pub fn is_european_walnut(self) -> bool {
        matches!(self, Self::EuropeanWalnut)
    }

    /// 是否启用持续冰蓝跑马灯与液态水滴动态特效
    pub fn has_droplet_marquee(self) -> bool {
        matches!(self, Self::DropletBlue)
    }
}
