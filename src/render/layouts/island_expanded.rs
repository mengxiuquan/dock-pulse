// 一体化灵动岛展开控制台顶栏与三联硬件趋势仪表卡（468 x 336 DIP）
// 底部双 Tab 列表组件独立拆分在 island_tabs.rs，保持高内聚短文件。

use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{ID2D1DeviceContext, ID2D1Factory1};

use super::island_tabs::draw_bottom_tabs_section;
use super::{IslandHitZones, IslandRenderParams};
use crate::core::stack_text::StackUtf16;
use crate::render::primitives::audio_wave::draw_audio_wave;
use crate::render::primitives::droplet_fx::draw_water_drop_bead;
use crate::render::primitives::glass_surface::{
    draw_chevron, draw_h_divider, draw_pill_button, draw_play_pause_glyph, draw_pulse_dot,
};
use crate::render::primitives::luxury_surface::{draw_rounded_bitmap, draw_subcard};
use crate::render::primitives::progress_bar::draw_progress_bar;
use crate::render::primitives::trend_curve::draw_trend_curve;
use crate::render::primitives::walnut_craft::draw_brass_ruby_crown;
use crate::render::resources::SharedStrokes;
use crate::render::text::{AlignH, FontKit};
use crate::theme::palette::{Rgba, ThemePalette};

pub fn draw_expanded_console(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    body: D2D_RECT_F,
    p: &IslandRenderParams<'_>,
    hits: &mut IslandHitZones,
) {
    let pad = 16.0;
    let inner_l = body.left + pad;
    let inner_r = body.right - pad;

    draw_header_music_bar(ctx, factory, fonts, strokes, body, inner_l, inner_r, p, hits);
    draw_h_divider(ctx, inner_l, inner_r, body.top + 70.0, p.palette.divider);

    draw_hardware_trio(ctx, factory, fonts, strokes, body.top + 80.0, inner_l, inner_r, p);
    draw_bottom_tabs_section(ctx, fonts, body.top + 180.0, inner_l, inner_r, body.bottom - 14.0, p, hits);
}

#[allow(clippy::too_many_arguments)]
fn draw_header_music_bar(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    body: D2D_RECT_F,
    inner_l: f32,
    inner_r: f32,
    p: &IslandRenderParams<'_>,
    hits: &mut IslandHitZones,
) {
    let top = body.top + 14.0;
    let cover_r = D2D_RECT_F { left: inner_l, top, right: inner_l + 44.0, bottom: top + 44.0 };
    if let Some(bmp) = p.album_cover {
        draw_rounded_bitmap(ctx, bmp, cover_r, 10.0, p.palette.border_top.with_alpha(0.35));
    } else {
        draw_pill_button(ctx, cover_r, 10.0, p.palette.subcard_bg, Some(p.palette.subcard_border));
        if p.preset.is_european_walnut() {
            draw_brass_ruby_crown(ctx, cover_r.left + 22.0, cover_r.top + 22.0, 5.5, p.metrics.pulse_tick);
        } else if p.preset.has_droplet_marquee() {
            draw_water_drop_bead(ctx, cover_r.left + 22.0, cover_r.top + 22.0, 6.2, p.marquee_phase);
        } else {
            draw_pulse_dot(ctx, cover_r.left + 22.0, cover_r.top + 22.0, 5.0, p.palette.accent);
        }
    }

    let close_r = D2D_RECT_F { left: inner_r - 28.0, top: top + 8.0, right: inner_r, bottom: top + 36.0 };
    let theme_r = D2D_RECT_F { left: close_r.left - 52.0, top: top + 8.0, right: close_r.left - 6.0, bottom: top + 36.0 };
    let privacy_r = D2D_RECT_F { left: theme_r.left - 42.0, top: top + 8.0, right: theme_r.left - 6.0, bottom: top + 36.0 };
    let play_r = D2D_RECT_F { left: privacy_r.left - 32.0, top: top + 8.0, right: privacy_r.left - 6.0, bottom: top + 36.0 };

    draw_pill_button(ctx, play_r, 10.0, p.palette.subcard_bg, Some(p.palette.subcard_border));
    draw_play_pause_glyph(
        ctx,
        factory,
        strokes,
        (play_r.left + play_r.right) * 0.5,
        (play_r.top + play_r.bottom) * 0.5,
        p.audio.media_playing || p.audio.is_audible,
        p.palette.text_primary,
    );

    // 清晰中文状态按钮：一眼可知当前是「隐私」防窥态还是「明文」预览态，随时点击切换
    let priv_bg = if p.notify_privacy_mode { p.palette.accent_soft } else { p.palette.subcard_bg };
    let priv_bd = if p.notify_privacy_mode { p.palette.accent.with_alpha(0.50) } else { p.palette.subcard_border };
    let priv_fg = if p.notify_privacy_mode { p.palette.accent } else { p.palette.text_secondary };
    let priv_label = if p.notify_privacy_mode { "隐私" } else { "明文" };
    draw_pill_button(ctx, privacy_r, 10.0, priv_bg, Some(priv_bd));
    fonts.draw_str(ctx, &fonts.meta_xs, priv_label, privacy_r, priv_fg, AlignH::Center);

    draw_pill_button(ctx, theme_r, 10.0, p.palette.subcard_bg, Some(p.palette.subcard_border));
    fonts.draw_str(ctx, &fonts.meta_xs, p.preset.short_label_zh(), theme_r, p.palette.text_secondary, AlignH::Center);

    draw_pill_button(ctx, close_r, 10.0, p.palette.subcard_bg, Some(p.palette.subcard_border));
    draw_chevron(
        ctx,
        strokes,
        (close_r.left + close_r.right) * 0.5,
        (close_r.top + close_r.bottom) * 0.5,
        4.0,
        false,
        p.palette.text_secondary,
    );

    hits.play_pause_rect = play_r;
    hits.privacy_btn_rect = privacy_r;
    hits.theme_btn_rect = theme_r;
    hits.expand_toggle_rect = close_r;

    let wave_r = D2D_RECT_F { left: play_r.left - 62.0, top: top + 10.0, right: play_r.left - 8.0, bottom: top + 34.0 };
    draw_audio_wave(ctx, factory, strokes, wave_r, p.audio, p.preset, p.palette, p.album_accent);

    let text_l = cover_r.right + 12.0;
    let text_r = wave_r.left - 8.0;
    let title_r = D2D_RECT_F { left: text_l, top: top + 3.0, right: text_r, bottom: top + 23.0 };
    let sub_r = D2D_RECT_F { left: text_l, top: top + 23.0, right: text_r, bottom: top + 41.0 };

    if p.audio.title_len > 0 {
        fonts.draw_utf16_tnum(ctx, &fonts.title_zh, p.audio.title_slice(), title_r, p.palette.text_primary, AlignH::Left);
        let st = if p.audio.is_audible { "正在播放 · 桌面音频声景" } else { "已暂停 · 点击右侧播放" };
        fonts.draw_str(ctx, &fonts.meta_xs, st, sub_r, p.palette.text_muted, AlignH::Left);
    } else {
        fonts.draw_str(ctx, &fonts.title_zh, "Dock Pulse 控制台", title_r, p.palette.text_primary, AlignH::Left);
        let st = if p.audio.is_audible { "检测到桌面音频 · 声波律动中" } else { "实时硬件遥测 · 静音节能待命" };
        fonts.draw_str(ctx, &fonts.meta_xs, st, sub_r, p.palette.text_muted, AlignH::Left);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_hardware_trio(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    top: f32,
    inner_l: f32,
    inner_r: f32,
    p: &IslandRenderParams<'_>,
) {
    let gap = 8.0;
    let card_w = (inner_r - inner_l - gap * 2.0) / 3.0;
    let card_h = 88.0;
    let m = p.metrics;
    let mut main_buf = StackUtf16::<16>::new();
    let mut sub_buf = StackUtf16::<16>::new();

    // 1. CPU 卡
    let r0 = D2D_RECT_F { left: inner_l, top, right: inner_l + card_w, bottom: top + card_h };
    draw_subcard(ctx, r0, 12.0, p.palette);
    main_buf.clear();
    sub_buf.clear();
    let cpu_col = if m.cpu_temp_c.is_some() {
        main_buf.push_temp_c(m.cpu_temp_c);
        sub_buf.push_pct(m.cpu_usage_pct);
        p.palette.temp_color(m.cpu_temp_c, p.warn_c, p.crit_c)
    } else {
        main_buf.push_pct(m.cpu_usage_pct);
        sub_buf.push_str("占用率");
        p.palette.text_primary
    };
    draw_metric_card_header(ctx, fonts, r0, "CPU", main_buf.as_slice(), sub_buf.as_slice(), cpu_col, p.preset.is_european_walnut(), p.palette);
    let curve0 = D2D_RECT_F { left: r0.left + 10.0, top: r0.bottom - 24.0, right: r0.right - 10.0, bottom: r0.bottom - 8.0 };
    draw_trend_curve(ctx, factory, strokes, curve0, &m.cpu_history, p.palette.accent);

    // 2. GPU 卡
    let r1 = D2D_RECT_F { left: r0.right + gap, top, right: r0.right + gap + card_w, bottom: top + card_h };
    draw_subcard(ctx, r1, 12.0, p.palette);
    main_buf.clear();
    sub_buf.clear();
    let gpu_col = if m.gpu_temp_c.is_some() {
        main_buf.push_temp_c(m.gpu_temp_c);
        if let Some(w) = m.gpu_power_w {
            sub_buf.push_u32(w.round() as u32);
            sub_buf.push_u16(b'W' as u16);
        } else if let Some(u) = m.gpu_usage_pct {
            sub_buf.push_pct(u);
        }
        p.palette.temp_color(m.gpu_temp_c, p.warn_c, p.crit_c)
    } else {
        main_buf.push_str("--°");
        sub_buf.push_str("无独显");
        p.palette.text_muted
    };
    draw_metric_card_header(ctx, fonts, r1, "GPU", main_buf.as_slice(), sub_buf.as_slice(), gpu_col, p.preset.is_european_walnut(), p.palette);
    let curve1 = D2D_RECT_F { left: r1.left + 10.0, top: r1.bottom - 24.0, right: r1.right - 10.0, bottom: r1.bottom - 8.0 };
    draw_trend_curve(ctx, factory, strokes, curve1, &m.gpu_history, p.palette.warn);

    // 3. RAM 卡
    let r2 = D2D_RECT_F { left: r1.right + gap, top, right: inner_r, bottom: top + card_h };
    draw_subcard(ctx, r2, 12.0, p.palette);
    main_buf.clear();
    sub_buf.clear();
    main_buf.push_gb(m.ram_used_gb);
    sub_buf.push_pct(m.ram_usage_pct);
    draw_metric_card_header(ctx, fonts, r2, "RAM", main_buf.as_slice(), sub_buf.as_slice(), p.palette.text_primary, p.preset.is_european_walnut(), p.palette);
    let total_r = D2D_RECT_F { left: r2.left + 10.0, top: r2.bottom - 30.0, right: r2.right - 10.0, bottom: r2.bottom - 16.0 };
    sub_buf.clear();
    sub_buf.push_str("共 ");
    sub_buf.push_gb(m.ram_total_gb);
    fonts.draw_utf16_tnum(ctx, &fonts.meta_xs, sub_buf.as_slice(), total_r, p.palette.text_muted, AlignH::Left);
    let bar_r = D2D_RECT_F { left: r2.left + 10.0, top: r2.bottom - 13.0, right: r2.right - 10.0, bottom: r2.bottom - 8.5 };
    draw_progress_bar(ctx, bar_r, m.ram_usage_pct / 100.0, p.palette.track_bg, p.palette.accent);
}

#[allow(clippy::too_many_arguments)]
fn draw_metric_card_header(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    r: D2D_RECT_F,
    label: &str,
    main_val: &[u16],
    sub_val: &[u16],
    main_col: Rgba,
    use_serif: bool,
    palette: &ThemePalette,
) {
    let lbl_r = D2D_RECT_F { left: r.left + 10.0, top: r.top + 8.0, right: r.left + 56.0, bottom: r.top + 22.0 };
    let sub_r = D2D_RECT_F { left: r.left + 54.0, top: r.top + 8.0, right: r.right - 10.0, bottom: r.top + 22.0 };
    let val_r = D2D_RECT_F { left: r.left + 10.0, top: r.top + 24.0, right: r.right - 10.0, bottom: r.top + 56.0 };
    fonts.draw_str(ctx, &fonts.label_xs, label, lbl_r, palette.text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.meta_xs, sub_val, sub_r, palette.text_secondary, AlignH::Right);
    let val_fmt = if use_serif { &fonts.value_serif_lg } else { &fonts.value_lg };
    fonts.draw_utf16_tnum(ctx, val_fmt, main_val, val_r, main_col, AlignH::Left);
}
