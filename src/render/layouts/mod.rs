// 一体化实体器物灵动岛布局总控（统一分发 15 款典藏与物理拟物外壳 + 极薄微仪表态 / 通知态 / 展开控制台态）

pub mod island_expanded;
pub mod island_tabs;
pub mod morph_panel;
pub mod notify_banner;
pub mod unified_island;

use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{
    ID2D1Bitmap, ID2D1DeviceContext, ID2D1Factory1, ID2D1RenderTarget,
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
};

use crate::audio::AudioSnapshot;
use crate::notify::{IslandNotification, NotifyKind};
use crate::render::primitives::mecha_frost::draw_mecha_frost_shell;
use crate::render::primitives::optical_glass::draw_optical_glass_shell;
use crate::render::primitives::shells_dark::{
    draw_emerald_crystal_shell, draw_liquid_split_shell, draw_mecha_amber_shell,
    draw_vacuum_tube_shell,
};
use crate::render::primitives::shells_light::{
    draw_braun_ceramic_shell, draw_swiss_horology_shell, draw_travertine_villa_shell,
    draw_wedgwood_shell,
};
use crate::render::primitives::theme_amber_drop::draw_amber_drop_shell;
use crate::render::primitives::theme_crescent_glass::draw_crescent_glass_shell;
use crate::render::primitives::theme_flip_clock::draw_flip_clock_shell;
use crate::render::primitives::theme_lab_acrylic::draw_lab_acrylic_shell;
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

/// 单帧渲染返回的精确交互点击热区（画布 DIP 坐标）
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
    pub preset: ThemePreset,
    pub palette: &'a ThemePalette,
    pub warn_c: f32,
    pub crit_c: f32,
    pub metrics: &'a MetricsSnapshot,
    pub audio: &'a AudioSnapshot,
    pub album_cover: Option<&'a ID2D1Bitmap>,
    pub walnut_wood: Option<&'a ID2D1Bitmap>,
    /// 3D SDF 物理光追预渲染拟物外壳位图（常驻态 1:1 零开销绘制）
    pub pbr_shell: Option<&'a ID2D1Bitmap>,
    pub album_accent: Option<Rgba>,
    pub notification: Option<&'a IslandNotification>,
    pub proc_net: &'a ProcessNetSnapshot,
}

/// 绘制整帧一体化灵动岛并返回当前帧所有精确交互热区
pub fn draw_unified_island(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    p: &IslandRenderParams<'_>,
) -> IslandHitZones {
    let body = body_rect_in_canvas(p.canvas_w, p.canvas_h);
    let body_h = body.bottom - body.top;
    let radius = island_corner_radius(body_h);

    let notify_glow = p.notification.and_then(|n| {
        if p.notify_privacy_mode {
            None
        } else {
            Some(match n.kind {
                NotifyKind::WeChat => p.palette.wechat_green,
                NotifyKind::Qq | NotifyKind::System => p.palette.system_blue,
            })
        }
    });

    // 1. 优先 1:1 绘制 3D SDF 物理光追缓存底座（常驻态全部 15 款均为真实 3D 材质光影雕塑！）
    if let Some(pbr_bmp) = p.pbr_shell {
        let full = D2D_RECT_F { left: 0.0, top: 0.0, right: p.canvas_w, bottom: p.canvas_h };
        unsafe {
            ID2D1RenderTarget::DrawBitmap(
                ctx,
                pbr_bmp,
                Some(&full),
                1.0,
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                None,
            );
        }
    } else {
        match p.preset {
            ThemePreset::MechaAmber => draw_mecha_amber_shell(ctx, factory, body, p.palette),
            ThemePreset::LiquidSplit => draw_liquid_split_shell(ctx, factory, body, p.palette),
            ThemePreset::VacuumTube => draw_vacuum_tube_shell(ctx, body, p.palette),
            ThemePreset::EmeraldCrystal => draw_emerald_crystal_shell(ctx, factory, body, p.palette),
            ThemePreset::BraunCeramic => draw_braun_ceramic_shell(ctx, body, radius, p.palette),
            ThemePreset::SwissHorology => draw_swiss_horology_shell(ctx, body, radius, p.palette),
            ThemePreset::WedgwoodPorcelain => draw_wedgwood_shell(ctx, body, radius, p.palette),
            ThemePreset::TravertineVilla => draw_travertine_villa_shell(ctx, body, radius, p.palette),
            ThemePreset::EuropeanWalnut => {
                let wr = if body_h <= 72.0 { body_h * 0.46 } else { 18.0 };
                draw_walnut_shell(ctx, body, wr, p.walnut_wood, p.palette, notify_glow);
            }
            ThemePreset::OpticalGlass => draw_optical_glass_shell(ctx, body, radius, p.palette),
            ThemePreset::MechaFrost => draw_mecha_frost_shell(ctx, factory, body, p.palette),
            ThemePreset::LabAcrylic => draw_lab_acrylic_shell(ctx, factory, body, p.palette),
            ThemePreset::AmberDrop => draw_amber_drop_shell(ctx, factory, body, p.palette),
            ThemePreset::FlipClock => draw_flip_clock_shell(ctx, factory, body, p.palette),
            ThemePreset::CrescentGlass => draw_crescent_glass_shell(ctx, factory, body, p.palette),
        }
    }

    // 2. 用安全裁剪矩形绘制内部精密微仪表 / 皮肤原生通知 / 展开控制台（带底部独立展开耳/下巴/水滴坠的主题放宽下边距）
    let mut hits = IslandHitZones { body_rect: body, ..Default::default() };
    let has_bottom_tab = matches!(
        p.preset,
        ThemePreset::MechaFrost | ThemePreset::LabAcrylic | ThemePreset::FlipClock | ThemePreset::CrescentGlass
    );
    let clip = if has_bottom_tab && !p.expanded {
        D2D_RECT_F { bottom: body.bottom + 18.0, ..body }
    } else {
        body
    };
    unsafe { ctx.PushAxisAlignedClip(&clip, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE); }

    if let Some(note) = p.notification {
        notify_banner::draw_skin_adapted_notification(
            ctx,
            fonts,
            body,
            p.preset,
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
    hits
}
