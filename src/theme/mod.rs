// 高奢视觉主题引擎（11 套典藏与实体器物风格一键轮换）

pub mod metrics;
pub mod palette;
pub mod palette_craft;

/// 内置十一套灵动岛实体器物与典藏视觉主题
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemePreset {
    /// 1. 黑钛机甲 · 琥珀仪表（八角斜切装甲 + 微螺钉 + 琥珀背光与刻度）
    MechaAmber,
    /// 2. 液态水银 · 悬浮分体（三体分离有机收腰玻璃 + 冰蓝连接光束）
    LiquidSplit,
    /// 3. 赛博玻璃 · 真空灯管（两端滚花金属旋钮 + 玻璃圆管高光 + 橘紫双辉）
    VacuumTube,
    /// 4. 翡翠棱镜 · 黑曜水晶（多面钻石切面折射 + 祖母绿棱边）
    EmeraldCrystal,
    /// 5. 德系博朗 · 陶瓷铝壳（阳极银铝外框 + 暖白陶瓷槽 + 亮橙圆钮）
    BraunCeramic,
    /// 6. 瑞士制表 · 珍珠母贝（银金巴洛克表框 + 母贝雕花 + 蓝钢指针温表）
    SwissHorology,
    /// 7. 皇家瓷蓝 · 鎏金浮雕（韦奇伍德雾霾蓝瓷 + 珍珠滚边 + 月桂叶浮雕）
    WedgwoodPorcelain,
    /// 8. 意式洞石 · 实木格栅（两端胡桃木百叶格栅 + 意大利洞石面板 + 香槟金框）
    TravertineVilla,
    /// 9. 欧式胡桃木 · 复古黄铜（真实微距深胡桃木瘤纹 + 双金丝黄铜嵌边）
    EuropeanWalnut,
    /// 10. 光学液玻 · 钛白镜圈（香槟钛拉丝环 + 通透白玻璃焦散 + 徕卡红宝石镜头）
    OpticalGlass,
    /// 11. 白瓷机甲 · 冰晶分体（四体分离斜切冰透装甲 + 钴蓝声波舱 + 底部独立展开耳）
    MechaFrost,
}

impl Default for ThemePreset {
    fn default() -> Self {
        Self::MechaAmber
    }
}

impl ThemePreset {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MechaAmber => "mecha_amber",
            Self::LiquidSplit => "liquid_split",
            Self::VacuumTube => "vacuum_tube",
            Self::EmeraldCrystal => "emerald_crystal",
            Self::BraunCeramic => "braun_ceramic",
            Self::SwissHorology => "swiss_horology",
            Self::WedgwoodPorcelain => "wedgwood_porcelain",
            Self::TravertineVilla => "travertine_villa",
            Self::EuropeanWalnut => "european_walnut",
            Self::OpticalGlass => "optical_glass",
            Self::MechaFrost => "mecha_frost",
        }
    }

    pub fn display_name_zh(self) -> &'static str {
        match self {
            Self::MechaAmber => "黑钛机甲 · 琥珀仪表",
            Self::LiquidSplit => "液态水银 · 悬浮分体",
            Self::VacuumTube => "赛博玻璃 · 真空灯管",
            Self::EmeraldCrystal => "翡翠棱镜 · 黑曜水晶",
            Self::BraunCeramic => "德系博朗 · 陶瓷铝壳",
            Self::SwissHorology => "瑞士制表 · 珍珠母贝",
            Self::WedgwoodPorcelain => "皇家瓷蓝 · 鎏金浮雕",
            Self::TravertineVilla => "意式洞石 · 实木格栅",
            Self::EuropeanWalnut => "欧式胡桃木 · 复古黄铜",
            Self::OpticalGlass => "光学液玻 · 钛白镜圈",
            Self::MechaFrost => "白瓷机甲 · 冰晶分体",
        }
    }

    pub fn short_label_zh(self) -> &'static str {
        match self {
            Self::MechaAmber => "机甲",
            Self::LiquidSplit => "液态",
            Self::VacuumTube => "灯管",
            Self::EmeraldCrystal => "翡翠",
            Self::BraunCeramic => "博朗",
            Self::SwissHorology => "制表",
            Self::WedgwoodPorcelain => "瓷蓝",
            Self::TravertineVilla => "洞石",
            Self::EuropeanWalnut => "胡桃",
            Self::OpticalGlass => "液玻",
            Self::MechaFrost => "白甲",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "mecha_amber" | "mecha" => Self::MechaAmber,
            "liquid_split" | "liquid" => Self::LiquidSplit,
            "vacuum_tube" | "tube" => Self::VacuumTube,
            "emerald_crystal" | "crystal" => Self::EmeraldCrystal,
            "braun_ceramic" | "braun" => Self::BraunCeramic,
            "swiss_horology" | "swiss" => Self::SwissHorology,
            "wedgwood_porcelain" | "wedgwood" => Self::WedgwoodPorcelain,
            "travertine_villa" | "travertine" => Self::TravertineVilla,
            "european_walnut" | "walnut" => Self::EuropeanWalnut,
            "optical_glass" | "optical" => Self::OpticalGlass,
            "mecha_frost" | "frost" => Self::MechaFrost,
            _ => Self::MechaAmber,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::MechaAmber => Self::LiquidSplit,
            Self::LiquidSplit => Self::VacuumTube,
            Self::VacuumTube => Self::EmeraldCrystal,
            Self::EmeraldCrystal => Self::BraunCeramic,
            Self::BraunCeramic => Self::SwissHorology,
            Self::SwissHorology => Self::WedgwoodPorcelain,
            Self::WedgwoodPorcelain => Self::TravertineVilla,
            Self::TravertineVilla => Self::EuropeanWalnut,
            Self::EuropeanWalnut => Self::OpticalGlass,
            Self::OpticalGlass => Self::MechaFrost,
            Self::MechaFrost => Self::MechaAmber,
        }
    }

    pub fn prefers_dark_chrome(self) -> bool {
        matches!(
            self,
            Self::MechaAmber
                | Self::LiquidSplit
                | Self::VacuumTube
                | Self::EmeraldCrystal
                | Self::EuropeanWalnut
        )
    }

    /// 展开态大数字是否优先使用古典衬线字体
    pub fn uses_serif_figures(self) -> bool {
        matches!(
            self,
            Self::SwissHorology | Self::WedgwoodPorcelain | Self::EuropeanWalnut
        )
    }
}
