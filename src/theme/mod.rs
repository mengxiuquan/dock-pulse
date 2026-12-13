// 高奢视觉主题引擎（15 套典藏与物理拟物实体器物风格一键轮换）

pub mod metrics;
pub mod palette;
pub mod palette_craft;
pub mod palette_skeuo;

/// 内置十五套灵动岛实体器物与极致拟物光影主题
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
    /// 12. 实验室铝 · 阶梯亚克力（CNC 铝座 C 型抱圆 + 透明阶梯亚克力 + 凹槽声波盒）
    LabAcrylic,
    /// 13. 琥珀液滴 · 吹制玻璃（葫芦吹制透明暖琥珀玻璃 + 阳光焦散光斑 + 古铜微表）
    AmberDrop,
    /// 14. 机械翻页 · 拉丝铝表（拉丝铝机身 + 滚花红宝镜头 + 双叶折缝翻页窗 + 暖钨丝声波）
    FlipClock,
    /// 15. 新月冰弧 · 悬浮玻璃（上扬微笑弯月冰透玻璃 + 弧形微表 + 底部悬浮玻璃水滴坠）
    CrescentGlass,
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
            Self::LabAcrylic => "lab_acrylic",
            Self::AmberDrop => "amber_drop",
            Self::FlipClock => "flip_clock",
            Self::CrescentGlass => "crescent_glass",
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
            Self::LabAcrylic => "实验室铝 · 阶梯亚克力",
            Self::AmberDrop => "琥珀液滴 · 吹制玻璃",
            Self::FlipClock => "机械翻页 · 拉丝铝表",
            Self::CrescentGlass => "新月冰弧 · 悬浮玻璃",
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
            Self::LabAcrylic => "亚克",
            Self::AmberDrop => "琥珀",
            Self::FlipClock => "翻页",
            Self::CrescentGlass => "新月",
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
            "lab_acrylic" | "acrylic_lab" => Self::LabAcrylic,
            "amber_drop" | "amber" => Self::AmberDrop,
            "flip_clock" | "flip" => Self::FlipClock,
            "crescent_glass" | "crescent" => Self::CrescentGlass,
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
            Self::MechaFrost => Self::LabAcrylic,
            Self::LabAcrylic => Self::AmberDrop,
            Self::AmberDrop => Self::FlipClock,
            Self::FlipClock => Self::CrescentGlass,
            Self::CrescentGlass => Self::MechaAmber,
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

    /// 每款物理拟物器物的专属黄金纵横比本体尺寸 (width, height) DIP
    /// 注：7 款高精烘焙皮肤按权威设计画布 × 0.90 减去透明留白边距，确保窗口画布与设计稿 1:1 同比例零拉伸！
    pub fn compact_body_size(self) -> (f32, f32) {
        match self {
            Self::AmberDrop => (460.0, 108.0),       // 564×162 * 0.90 = 508×146 画布
            Self::FlipClock => (463.0, 101.0),       // 568×154 * 0.90 = 511×139 画布
            Self::LabAcrylic => (456.0, 101.0),      // 560×154 * 0.90 = 504×139 画布
            Self::OpticalGlass => (456.0, 102.0),    // 560×156 * 0.90 = 504×140 画布
            Self::MechaFrost => (474.0, 102.0),      // 580×156 * 0.90 = 522×140 画布
            Self::MechaAmber => (474.0, 90.0),       // 580×142 * 0.90 = 522×128 画布
            Self::CrescentGlass => (456.0, 115.0),   // 560×170 * 0.90 = 504×153 画布
            Self::SwissHorology => (508.0, 76.0),
            Self::WedgwoodPorcelain => (504.0, 72.0),
            Self::EmeraldCrystal => (500.0, 72.0),
            Self::LiquidSplit => (504.0, 68.0),
            _ => (498.0, 66.0),
        }
    }

    /// 每款皮肤是否已由 3D 光追底座渲染左端精雕光学镜头/凝珠（避免 2D 前景圆圈覆盖 3D 镜头！）
    pub fn has_pbr_left_lens(self) -> bool {
        !matches!(self, Self::TravertineVilla | Self::EuropeanWalnut | Self::VacuumTube | Self::EmeraldCrystal)
    }
}
