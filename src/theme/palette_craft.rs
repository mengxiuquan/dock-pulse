// 10 款传奇实体器物主题色盘扩展模块（保持 palette.rs 精短高内聚）

use super::palette::{Rgba, ThemePalette};

impl ThemePalette {
    /// 1. 黑钛机甲 · 琥珀仪表：枪灰钛合金装甲 + 温暖琥珀背光与精密刻度
    pub const fn mecha_amber() -> Self {
        Self {
            bg_top: Rgba::from_rgb(36, 38, 42, 0.97),
            bg_bottom: Rgba::from_rgb(16, 17, 20, 0.99),
            border_top: Rgba::from_rgb(142, 136, 126, 0.55),
            border_bottom: Rgba::from_rgb(56, 54, 52, 0.75),
            top_sheen: Rgba::from_rgb(255, 204, 128, 0.28),
            shadow_color: Rgba::from_rgb(20, 12, 4, 1.0),
            shadow_strength: 0.46,

            subcard_bg: Rgba::from_rgb(12, 13, 15, 0.72),
            subcard_border: Rgba::from_rgb(232, 178, 102, 0.22),
            pill_active_bg: Rgba::from_rgb(238, 176, 94, 0.22),
            divider: Rgba::from_rgb(238, 178, 104, 0.18),
            track_bg: Rgba::from_rgb(255, 224, 178, 0.12),

            text_primary: Rgba::from_rgb(246, 242, 234, 0.98),
            text_secondary: Rgba::from_rgb(218, 184, 136, 0.92),
            text_muted: Rgba::from_rgb(142, 138, 132, 0.90),

            accent: Rgba::from_rgb(244, 178, 92, 1.0),          // 琥珀仪光
            accent_soft: Rgba::from_rgb(244, 178, 92, 0.18),
            wave_primary: Rgba::from_rgb(248, 188, 104, 0.98),
            wave_secondary: Rgba::from_rgb(255, 234, 198, 0.85),
            warn: Rgba::from_rgb(246, 174, 62, 1.0),
            crit: Rgba::from_rgb(232, 68, 56, 1.0),
            wechat_green: Rgba::from_rgb(38, 196, 114, 1.0),
            system_blue: Rgba::from_rgb(96, 178, 248, 1.0),
        }
    }

    /// 2. 液态水银 · 悬浮分体：烟熏深雾蓝灰有机玻璃 + 冰蓝连桥微光 + 珊瑚红核
    pub const fn liquid_split() -> Self {
        Self {
            bg_top: Rgba::from_rgb(30, 36, 46, 0.94),
            bg_bottom: Rgba::from_rgb(14, 18, 26, 0.97),
            border_top: Rgba::from_rgb(176, 214, 248, 0.42),
            border_bottom: Rgba::from_rgb(88, 124, 168, 0.24),
            top_sheen: Rgba::from_rgb(198, 232, 255, 0.24),
            shadow_color: Rgba::from_rgb(8, 18, 34, 1.0),
            shadow_strength: 0.44,

            subcard_bg: Rgba::from_rgb(18, 24, 34, 0.62),
            subcard_border: Rgba::from_rgb(132, 184, 232, 0.22),
            pill_active_bg: Rgba::from_rgb(98, 182, 246, 0.22),
            divider: Rgba::from_rgb(148, 188, 228, 0.16),
            track_bg: Rgba::from_rgb(210, 232, 255, 0.12),

            text_primary: Rgba::from_rgb(242, 247, 254, 0.98),
            text_secondary: Rgba::from_rgb(172, 206, 238, 0.90),
            text_muted: Rgba::from_rgb(122, 146, 172, 0.88),

            accent: Rgba::from_rgb(98, 194, 252, 1.0),          // 冰蓝水银光
            accent_soft: Rgba::from_rgb(98, 194, 252, 0.18),
            wave_primary: Rgba::from_rgb(138, 214, 255, 0.96),
            wave_secondary: Rgba::from_rgb(232, 244, 255, 0.88),
            warn: Rgba::from_rgb(246, 152, 92, 1.0),
            crit: Rgba::from_rgb(244, 82, 74, 1.0),
            wechat_green: Rgba::from_rgb(44, 208, 128, 1.0),
            system_blue: Rgba::from_rgb(98, 194, 252, 1.0),
        }
    }

    /// 3. 赛博玻璃 · 真空灯管：高透黑曜灯管 + 左暖橘红右魅惑紫辉 + 冰青数据
    pub const fn vacuum_tube() -> Self {
        Self {
            bg_top: Rgba::from_rgb(24, 24, 30, 0.94),
            bg_bottom: Rgba::from_rgb(10, 10, 14, 0.97),
            border_top: Rgba::from_rgb(212, 224, 242, 0.44),
            border_bottom: Rgba::from_rgb(120, 132, 162, 0.26),
            top_sheen: Rgba::from_rgb(255, 255, 255, 0.34),
            shadow_color: Rgba::from_rgb(18, 6, 24, 1.0),
            shadow_strength: 0.46,

            subcard_bg: Rgba::from_rgb(12, 14, 20, 0.68),
            subcard_border: Rgba::from_rgb(120, 210, 242, 0.24),
            pill_active_bg: Rgba::from_rgb(102, 218, 246, 0.22),
            divider: Rgba::from_rgb(168, 196, 228, 0.16),
            track_bg: Rgba::from_rgb(255, 255, 255, 0.11),

            text_primary: Rgba::from_rgb(234, 248, 255, 0.98),
            text_secondary: Rgba::from_rgb(250, 152, 106, 0.95), // 暖橘上行
            text_muted: Rgba::from_rgb(150, 164, 184, 0.88),

            accent: Rgba::from_rgb(108, 224, 248, 1.0),          // 冰青电光
            accent_soft: Rgba::from_rgb(108, 224, 248, 0.18),
            wave_primary: Rgba::from_rgb(108, 224, 248, 0.98),
            wave_secondary: Rgba::from_rgb(250, 132, 86, 0.92),
            warn: Rgba::from_rgb(250, 146, 84, 1.0),
            crit: Rgba::from_rgb(246, 76, 86, 1.0),
            wechat_green: Rgba::from_rgb(56, 218, 142, 1.0),
            system_blue: Rgba::from_rgb(108, 224, 248, 1.0),
        }
    }

    /// 4. 翡翠棱镜 · 黑曜水晶：深墨绿黑曜水晶切面 + 翡翠冰晶棱光
    pub const fn emerald_crystal() -> Self {
        Self {
            bg_top: Rgba::from_rgb(18, 30, 28, 0.95),
            bg_bottom: Rgba::from_rgb(8, 14, 14, 0.98),
            border_top: Rgba::from_rgb(148, 246, 214, 0.62),
            border_bottom: Rgba::from_rgb(48, 128, 106, 0.38),
            top_sheen: Rgba::from_rgb(186, 255, 232, 0.24),
            shadow_color: Rgba::from_rgb(4, 22, 16, 1.0),
            shadow_strength: 0.45,

            subcard_bg: Rgba::from_rgb(10, 20, 18, 0.64),
            subcard_border: Rgba::from_rgb(108, 228, 188, 0.26),
            pill_active_bg: Rgba::from_rgb(92, 224, 178, 0.22),
            divider: Rgba::from_rgb(112, 224, 188, 0.22),
            track_bg: Rgba::from_rgb(198, 255, 236, 0.11),

            text_primary: Rgba::from_rgb(238, 252, 246, 0.98),
            text_secondary: Rgba::from_rgb(142, 226, 194, 0.92),
            text_muted: Rgba::from_rgb(118, 152, 144, 0.88),

            accent: Rgba::from_rgb(106, 234, 186, 1.0),          // 翡翠晶光
            accent_soft: Rgba::from_rgb(106, 234, 186, 0.18),
            wave_primary: Rgba::from_rgb(106, 234, 186, 0.98),
            wave_secondary: Rgba::from_rgb(236, 255, 248, 0.90),
            warn: Rgba::from_rgb(244, 182, 76, 1.0),
            crit: Rgba::from_rgb(246, 86, 82, 1.0),
            wechat_green: Rgba::from_rgb(82, 228, 156, 1.0),
            system_blue: Rgba::from_rgb(102, 212, 240, 1.0),
        }
    }

    /// 5. 德系博朗 · 陶瓷铝壳：阳极银铝 + 哑光奶白陶瓷 + Dieter Rams 工业橘红
    pub const fn braun_ceramic() -> Self {
        Self {
            bg_top: Rgba::from_rgb(246, 244, 238, 0.97),
            bg_bottom: Rgba::from_rgb(234, 231, 224, 0.98),
            border_top: Rgba::from_rgb(255, 255, 255, 0.95),
            border_bottom: Rgba::from_rgb(164, 162, 156, 0.72),
            top_sheen: Rgba::from_rgb(255, 255, 255, 0.75),
            shadow_color: Rgba::from_rgb(42, 38, 32, 1.0),
            shadow_strength: 0.24,

            subcard_bg: Rgba::from_rgb(36, 34, 30, 0.045),
            subcard_border: Rgba::from_rgb(36, 34, 30, 0.12),
            pill_active_bg: Rgba::from_rgb(36, 34, 30, 0.10),
            divider: Rgba::from_rgb(36, 34, 30, 0.12),
            track_bg: Rgba::from_rgb(36, 34, 30, 0.10),

            text_primary: Rgba::from_rgb(26, 26, 25, 0.96),
            text_secondary: Rgba::from_rgb(94, 92, 86, 0.92),
            text_muted: Rgba::from_rgb(130, 128, 122, 0.90),

            accent: Rgba::from_rgb(226, 86, 46, 1.0),            // 博朗工业橘红
            accent_soft: Rgba::from_rgb(226, 86, 46, 0.15),
            wave_primary: Rgba::from_rgb(56, 56, 54, 0.92),
            wave_secondary: Rgba::from_rgb(226, 86, 46, 0.92),
            warn: Rgba::from_rgb(214, 128, 32, 1.0),
            crit: Rgba::from_rgb(212, 52, 42, 1.0),
            wechat_green: Rgba::from_rgb(16, 176, 92, 1.0),
            system_blue: Rgba::from_rgb(42, 124, 212, 1.0),
        }
    }

    /// 6. 瑞士制表 · 珍珠母贝：银金双嵌经典表框 + 珍珠母贝白盘 + 蓝钢指针
    pub const fn swiss_horology() -> Self {
        Self {
            bg_top: Rgba::from_rgb(248, 246, 242, 0.98),
            bg_bottom: Rgba::from_rgb(232, 229, 222, 0.99),
            border_top: Rgba::from_rgb(218, 192, 134, 0.92),
            border_bottom: Rgba::from_rgb(142, 126, 98, 0.78),
            top_sheen: Rgba::from_rgb(255, 255, 255, 0.80),
            shadow_color: Rgba::from_rgb(34, 28, 20, 1.0),
            shadow_strength: 0.28,

            subcard_bg: Rgba::from_rgb(36, 48, 72, 0.045),
            subcard_border: Rgba::from_rgb(186, 158, 102, 0.34),
            pill_active_bg: Rgba::from_rgb(44, 78, 122, 0.12),
            divider: Rgba::from_rgb(186, 158, 102, 0.30),
            track_bg: Rgba::from_rgb(44, 78, 122, 0.12),

            text_primary: Rgba::from_rgb(24, 34, 52, 0.98),      // 深墨蓝钢字
            text_secondary: Rgba::from_rgb(56, 86, 128, 0.92),   // 烤蓝钢针色
            text_muted: Rgba::from_rgb(112, 118, 132, 0.90),

            accent: Rgba::from_rgb(44, 86, 140, 1.0),            // 瑞士烤蓝钢
            accent_soft: Rgba::from_rgb(44, 86, 140, 0.15),
            wave_primary: Rgba::from_rgb(44, 86, 140, 0.96),
            wave_secondary: Rgba::from_rgb(188, 154, 92, 0.90),
            warn: Rgba::from_rgb(198, 128, 32, 1.0),
            crit: Rgba::from_rgb(186, 36, 56, 1.0),              // 宝石红
            wechat_green: Rgba::from_rgb(20, 168, 92, 1.0),
            system_blue: Rgba::from_rgb(44, 86, 140, 1.0),
        }
    }

    /// 7. 皇家瓷蓝 · 鎏金浮雕：韦奇伍德莫兰迪瓷蓝 + 奶白瓷釉内盘 + 鎏金细节
    pub const fn wedgwood_porcelain() -> Self {
        Self {
            bg_top: Rgba::from_rgb(252, 249, 242, 0.98),
            bg_bottom: Rgba::from_rgb(242, 237, 226, 0.99),
            border_top: Rgba::from_rgb(212, 182, 116, 0.92),
            border_bottom: Rgba::from_rgb(156, 128, 72, 0.80),
            top_sheen: Rgba::from_rgb(255, 255, 255, 0.78),
            shadow_color: Rgba::from_rgb(44, 62, 84, 1.0),
            shadow_strength: 0.25,

            subcard_bg: Rgba::from_rgb(122, 148, 178, 0.09),
            subcard_border: Rgba::from_rgb(196, 166, 104, 0.36),
            pill_active_bg: Rgba::from_rgb(122, 148, 178, 0.20),
            divider: Rgba::from_rgb(196, 166, 104, 0.38),
            track_bg: Rgba::from_rgb(122, 148, 178, 0.16),

            text_primary: Rgba::from_rgb(38, 46, 58, 0.96),
            text_secondary: Rgba::from_rgb(76, 112, 152, 0.92),
            text_muted: Rgba::from_rgb(128, 134, 142, 0.90),

            accent: Rgba::from_rgb(92, 128, 168, 1.0),           // 韦奇伍德瓷蓝
            accent_soft: Rgba::from_rgb(118, 148, 182, 0.18),
            wave_primary: Rgba::from_rgb(62, 72, 84, 0.92),
            wave_secondary: Rgba::from_rgb(196, 162, 98, 0.92),
            warn: Rgba::from_rgb(198, 128, 38, 1.0),
            crit: Rgba::from_rgb(216, 92, 74, 1.0),              // 珊瑚朱红
            wechat_green: Rgba::from_rgb(24, 168, 96, 1.0),
            system_blue: Rgba::from_rgb(92, 128, 168, 1.0),
        }
    }

    /// 8. 意式洞石 · 实木格栅：暖白意大利洞石大理石 + 深胡桃百叶 + 古铜暖金
    pub const fn travertine_villa() -> Self {
        Self {
            bg_top: Rgba::from_rgb(242, 235, 222, 0.98),
            bg_bottom: Rgba::from_rgb(226, 215, 198, 0.99),
            border_top: Rgba::from_rgb(214, 196, 168, 0.92),
            border_bottom: Rgba::from_rgb(142, 122, 96, 0.80),
            top_sheen: Rgba::from_rgb(255, 250, 240, 0.65),
            shadow_color: Rgba::from_rgb(56, 42, 28, 1.0),
            shadow_strength: 0.28,

            subcard_bg: Rgba::from_rgb(82, 58, 38, 0.06),
            subcard_border: Rgba::from_rgb(156, 128, 96, 0.30),
            pill_active_bg: Rgba::from_rgb(138, 102, 68, 0.16),
            divider: Rgba::from_rgb(142, 118, 92, 0.28),
            track_bg: Rgba::from_rgb(96, 72, 48, 0.12),

            text_primary: Rgba::from_rgb(44, 34, 26, 0.96),
            text_secondary: Rgba::from_rgb(142, 92, 56, 0.94),   // 暖陶土铜
            text_muted: Rgba::from_rgb(138, 122, 106, 0.90),

            accent: Rgba::from_rgb(158, 104, 62, 1.0),           // 意式陶土古铜
            accent_soft: Rgba::from_rgb(158, 104, 62, 0.16),
            wave_primary: Rgba::from_rgb(104, 72, 48, 0.94),
            wave_secondary: Rgba::from_rgb(176, 134, 92, 0.90),
            warn: Rgba::from_rgb(196, 122, 34, 1.0),
            crit: Rgba::from_rgb(206, 72, 54, 1.0),
            wechat_green: Rgba::from_rgb(28, 166, 94, 1.0),
            system_blue: Rgba::from_rgb(76, 126, 172, 1.0),
        }
    }

    /// 10. 光学液玻 · 钛白镜圈：通透液态白光学玻璃 + 香槟钛拉丝外环 + 石板雾霾蓝上行 + 暖赤橙游标点
    pub const fn optical_glass() -> Self {
        Self {
            bg_top: Rgba::from_rgb(250, 251, 252, 0.91),
            bg_bottom: Rgba::from_rgb(232, 234, 238, 0.94),
            border_top: Rgba::from_rgb(255, 255, 255, 0.96),
            border_bottom: Rgba::from_rgb(164, 156, 144, 0.88),
            top_sheen: Rgba::from_rgb(255, 255, 255, 0.88),
            shadow_color: Rgba::from_rgb(76, 68, 56, 1.0),
            shadow_strength: 0.22,

            subcard_bg: Rgba::from_rgb(32, 36, 44, 0.042),
            subcard_border: Rgba::from_rgb(142, 138, 132, 0.20),
            pill_active_bg: Rgba::from_rgb(98, 120, 152, 0.14),
            divider: Rgba::from_rgb(128, 132, 138, 0.16),
            track_bg: Rgba::from_rgb(132, 136, 142, 0.34),

            text_primary: Rgba::from_rgb(18, 21, 26, 0.97),       // 锐利光学墨黑
            text_secondary: Rgba::from_rgb(98, 118, 148, 0.96),   // 高级石板雾霾蓝
            text_muted: Rgba::from_rgb(122, 124, 128, 0.90),

            accent: Rgba::from_rgb(98, 120, 152, 1.0),            // 石板雾霾蓝
            accent_soft: Rgba::from_rgb(98, 120, 152, 0.15),
            wave_primary: Rgba::from_rgb(74, 78, 84, 0.94),       // 精密深石墨
            wave_secondary: Rgba::from_rgb(180, 184, 190, 0.52),  // 极浅银灰底槽
            warn: Rgba::from_rgb(218, 110, 74, 1.0),              // 暖赤橙游标圆点
            crit: Rgba::from_rgb(198, 46, 52, 1.0),               // 深邃宝石红
            wechat_green: Rgba::from_rgb(22, 178, 98, 1.0),
            system_blue: Rgba::from_rgb(74, 118, 168, 1.0),
        }
    }

    /// 11. 白瓷机甲 · 冰晶分体：冷白透明冰晶装甲 + 亮钴蓝能量声波 + 珊瑚红核
    pub const fn mecha_frost() -> Self {
        Self {
            bg_top: Rgba::from_rgb(248, 251, 255, 0.93),
            bg_bottom: Rgba::from_rgb(228, 236, 246, 0.96),
            border_top: Rgba::from_rgb(255, 255, 255, 0.98),
            border_bottom: Rgba::from_rgb(154, 168, 186, 0.90),
            top_sheen: Rgba::from_rgb(255, 255, 255, 0.92),
            shadow_color: Rgba::from_rgb(54, 72, 98, 1.0),
            shadow_strength: 0.24,

            subcard_bg: Rgba::from_rgb(48, 72, 112, 0.045),
            subcard_border: Rgba::from_rgb(138, 158, 188, 0.24),
            pill_active_bg: Rgba::from_rgb(56, 108, 230, 0.14),
            divider: Rgba::from_rgb(142, 158, 182, 0.22),
            track_bg: Rgba::from_rgb(184, 198, 224, 0.55),

            text_primary: Rgba::from_rgb(18, 22, 30, 0.98),        // 锐利黑曜字
            text_secondary: Rgba::from_rgb(54, 106, 228, 0.98),    // 皇家科技钴蓝（↑上行）
            text_muted: Rgba::from_rgb(112, 122, 138, 0.92),

            accent: Rgba::from_rgb(58, 110, 232, 1.0),             // 皇家钴蓝
            accent_soft: Rgba::from_rgb(58, 110, 232, 0.16),
            wave_primary: Rgba::from_rgb(56, 108, 230, 0.96),      // 右舱钴蓝声波柱
            wave_secondary: Rgba::from_rgb(198, 210, 228, 0.65),   // 浅冰灰蓝声波底槽
            warn: Rgba::from_rgb(236, 104, 82, 1.0),               // 珊瑚橘红温曲线
            crit: Rgba::from_rgb(228, 56, 52, 1.0),                // 珊瑚发光核心红
            wechat_green: Rgba::from_rgb(22, 178, 98, 1.0),
            system_blue: Rgba::from_rgb(58, 110, 232, 1.0),
        }
    }
}
