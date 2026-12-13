// 一体化高奢灵动岛布局总控（统一路由：极薄硬件态 / 音乐融合态 / 通知弹落态 / 展开控制台态）

pub mod island_expanded;
pub mod island_tabs;
pub mod unified_island;

use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{
    ID2D1Bitmap, ID2D1DeviceContext, ID2D1Factory1, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
};

use crate::audio::AudioSnapshot;
use crate::notify::{IslandNotification, NotifyKind};
use crate::render::primitives::droplet_fx::{
    draw_blue_marquee_border, draw_droplet_surface_fx, WaterRipple,
};
use crate::render::primitives::luxury_surface::draw_luxury_island_shell;
use crate::render::primitives::walnut_craft::draw_walnut_shell;
use crate::render::resources::SharedStrokes;
use crate::render::text::FontKit;
use crate::sensors::proc_net::ProcessNetSnapshot;
use crate::sensors::snapshot::MetricsSnapshot;
use crate::theme::metrics::{body_rect_in_canvas, island_corner_radius};
use crate::theme::palette::{Rgba, ThemePalette};
use crate::theme::ThemePreset;

/// 展开控制台底部双 Tab
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IslandTab {
    Network,
    Disk,
}

/// 单帧渲染返回的精确交互点击热区（全部为画布 DIP 坐标）
#[derive(Clone, Copy, Default)]
pub struct IslandHitZones {
    pub body_rect: D2D_RECT_F,
    pub ssd_rect: D2D_RECT_F,
    pub net_rect: D2D_RECT_F,
    pub expand_toggle_rect: D2D_RECT_F,
    pub play_pause_rect: D2D_RECT_F,
    pub privacy_btn_rect: D2D_RECT_F,
    pub theme_btn_rect: D2D_RECT_F,
    pub tab_net_rect: D2D_RECT_F,
    pub tab_disk_rect: D2D_RECT_F,
    pub elevate_btn_rect: Option<D2D_RECT_F>,
    pub notify_action_rect: Option<D2D_RECT_F>,
}

/// 一体化灵动岛全量绘制参数
pub struct IslandRenderParams<'a> {
    pub canvas_w: f32,
    pub canvas_h: f32,
    pub expanded: bool,
    pub active_tab: IslandTab,
    pub notify_privacy_mode: bool,
    pub marquee_phase: f32,
    pub ripples: &'a [WaterRipple],
    pub preset: ThemePreset,
    pub palette: &'a ThemePalette,
    pub warn_c: f32,
    pub crit_c: f32,
    pub metrics: &'a MetricsSnapshot,
    pub audio: &'a AudioSnapshot,
    pub album_cover: Option<&'a ID2D1Bitmap>,
    pub walnut_wood: Option<&'a ID2D1Bitmap>,
    pub album_accent: Option<Rgba>,
    pub notification: Option<&'a IslandNotification>,
    pub proc_net: &'a ProcessNetSnapshot,
}

/// 绘制整帧一体化高奢灵动岛并返回当前帧所有精确交互热区
pub fn draw_unified_island(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    p: &IslandRenderParams<'_>,
) -> IslandHitZones {
    let body = body_rect_in_canvas(p.canvas_w, p.canvas_h);
    let body_h = body.bottom - body.top;
    let is_droplet = p.preset.has_droplet_marquee();
    let is_walnut = p.preset.is_european_walnut();
    let radius = if is_walnut {
        // 欧式胡桃木采用更典雅的家具倒角弧度（极薄态柔和胶囊，展开态 18 DIP 沉稳经典圆角）
        if body_h <= 46.0 { body_h * 0.46 } else { 18.0 }
    } else if is_droplet && body_h > 46.0 {
        24.0
    } else {
        island_corner_radius(body_h)
    };

    // 根据当前状态决定左侧柔和氛围光渗透色（通知语义色 > 专辑封面主色）
    let ambient = if let Some(note) = p.notification {
        Some(match note.kind {
            NotifyKind::WeChat => p.palette.wechat_green,
            NotifyKind::Qq | NotifyKind::System => p.palette.system_blue,
        })
    } else if is_walnut {
        // 欧式胡桃木保持温润实木本色，仅播放音乐时极轻微透出暖晕，绝不污染实木高级感
        None
    } else if !is_droplet && (p.audio.is_audible || p.audio.title_len > 0 || p.album_cover.is_some()) {
        p.album_accent.or(Some(p.palette.accent))
    } else if is_droplet && (p.audio.is_audible || p.album_cover.is_some()) {
        p.album_accent.map(|c| c.with_alpha(0.55))
    } else {
        None
    };

    // 1. 依据主题流派绘制外壳（欧式实木胡桃木 + 双金丝黄铜嵌边 / 高奢玻璃 / 纯黑液态水滴）
    if is_walnut {
        draw_walnut_shell(ctx, body, radius, p.walnut_wood, p.palette, ambient);
    } else {
        draw_luxury_island_shell(ctx, body, radius, p.palette, ambient);
    }

    // 2. 用本体矩形做安全裁剪，绘制水滴液态曲面高光、动态水波涟漪与内部界面
    let mut hits = IslandHitZones { body_rect: body, ..Default::default() };
    unsafe { ctx.PushAxisAlignedClip(&body, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE); }

    if is_droplet {
        draw_droplet_surface_fx(ctx, body, radius, p.marquee_phase, p.ripples);
    }

    if let Some(note) = p.notification {
        unified_island::draw_notification_banner(
            ctx,
            fonts,
            body,
            note,
            p.notify_privacy_mode,
            p.palette,
            &mut hits,
        );
    } else if p.expanded && body_h >= 160.0 {
        island_expanded::draw_expanded_console(ctx, factory, fonts, strokes, body, p, &mut hits);
    } else {
        unified_island::draw_compact_strip(ctx, fonts, strokes, body, p, &mut hits);
    }

    unsafe { ctx.PopAxisAlignedClip(); }

    // 3. 在裁剪外层叠加「液态冰蓝环绕跑马灯」，单条连续路径 0 珠节、外扩光晕完整包裹纯黑水滴
    if is_droplet {
        draw_blue_marquee_border(ctx, factory, strokes, body, radius, p.marquee_phase);
    }
    hits
}
