// 一体化实体器物灵动岛常驻微仪表条与强防窥通知弹落横幅布局

use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::ID2D1DeviceContext;

use super::{IslandHitZones, IslandRenderParams};
use crate::core::stack_text::StackUtf16;
use crate::notify::{IslandNotification, NotifyKind};
use crate::render::primitives::audio_wave::draw_mini_wave;
use crate::render::primitives::glass_surface::{
    draw_chevron, draw_notify_badge, draw_pill_button, draw_v_divider,
};
use crate::render::primitives::luxury_surface::draw_rounded_bitmap;
use crate::render::primitives::mecha_frost_ui::draw_mecha_frost_compact_strip;
use crate::render::primitives::mini_gauges::{
    draw_cpu_gauge, draw_gpu_temp_dial, draw_ssd_activity_gauge, draw_theme_core_badge,
};
use crate::render::primitives::optical_glass::draw_optical_compact_strip;
use crate::render::primitives::theme_amber_drop::draw_amber_drop_compact_strip;
use crate::render::primitives::theme_crescent_glass::draw_crescent_compact_strip;
use crate::render::primitives::theme_flip_clock::draw_flip_clock_compact_strip;
use crate::render::primitives::theme_lab_acrylic::draw_lab_acrylic_compact_strip;
use crate::render::resources::SharedStrokes;
use crate::render::text::{AlignH, FontKit};
use crate::theme::palette::{Rgba, ThemePalette};
use crate::theme::ThemePreset;

/// 依据各器物外壳左右端盖/格栅/斜切翼宽度返回精准内容安全边距 (left_pad, right_pad)
fn strip_insets(preset: ThemePreset) -> (f32, f32) {
    match preset {
        ThemePreset::MechaAmber => (16.0, 14.0),
        ThemePreset::LiquidSplit => (6.0, 8.0),
        ThemePreset::VacuumTube => (22.0, 22.0),
        ThemePreset::EmeraldCrystal => (20.0, 16.0),
        ThemePreset::BraunCeramic => (10.0, 12.0),
        ThemePreset::SwissHorology => (14.0, 14.0),
        ThemePreset::WedgwoodPorcelain => (16.0, 16.0),
        ThemePreset::TravertineVilla => (34.0, 32.0),
        ThemePreset::EuropeanWalnut => (12.0, 12.0),
        ThemePreset::OpticalGlass => (12.0, 14.0),
        ThemePreset::MechaFrost
        | ThemePreset::LabAcrylic
        | ThemePreset::AmberDrop
        | ThemePreset::FlipClock
        | ThemePreset::CrescentGlass => (8.0, 8.0),
    }
}

/// 绘制常驻实体器物微仪表条（左端核心/封面 + CPU/GPU/SSD 实时微仪表 + 双行 ↑/↓ 带宽 + 右端声纹与展开）
pub fn draw_compact_strip(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    body: D2D_RECT_F,
    p: &IslandRenderParams<'_>,
    hits: &mut IslandHitZones,
) {
    match p.preset {
        ThemePreset::OpticalGlass => { draw_optical_compact_strip(ctx, fonts, strokes, body, p, hits); return; }
        ThemePreset::MechaFrost => { draw_mecha_frost_compact_strip(ctx, fonts, strokes, body, p, hits); return; }
        ThemePreset::LabAcrylic => { draw_lab_acrylic_compact_strip(ctx, fonts, strokes, body, p, hits); return; }
        ThemePreset::AmberDrop => { draw_amber_drop_compact_strip(ctx, fonts, strokes, body, p, hits); return; }
        ThemePreset::FlipClock => { draw_flip_clock_compact_strip(ctx, fonts, strokes, body, p, hits); return; }
        ThemePreset::CrescentGlass => { draw_crescent_compact_strip(ctx, fonts, strokes, body, p, hits); return; }
        _ => {}
    }
    let h = body.bottom - body.top;
    let mid_y = (body.top + body.bottom) * 0.5;
    let (pad_l, pad_r) = strip_insets(p.preset);
    let badge_sz = (h - 14.0).clamp(24.0, 32.0);

    // 1. 左端核心（播放音乐且有封套时展示真圆角封套；其余时间展示流派专属红宝石/表冠/物理橙钮）
    let core_x = if p.preset == ThemePreset::LiquidSplit {
        body.left + (h - 4.0) * 0.5 - badge_sz * 0.5
    } else {
        body.left + pad_l
    };
    let core_r = D2D_RECT_F {
        left: core_x,
        top: mid_y - badge_sz * 0.5,
        right: core_x + badge_sz,
        bottom: mid_y + badge_sz * 0.5,
    };
    if p.audio.is_audible && p.album_cover.is_some() {
        if let Some(bmp) = p.album_cover {
            draw_rounded_bitmap(ctx, bmp, core_r, 8.0, p.palette.border_top.with_alpha(0.45));
        }
    } else if !p.preset.has_pbr_left_lens() || p.pbr_shell.is_none() {
        draw_theme_core_badge(ctx, core_r, p.preset, p.metrics.pulse_tick, p.palette);
    }
    hits.play_pause_rect = core_r;

    // 2. 右端固定区：5 柱精雕声纹均衡器 + 展开折线小箭头
    let right_end = body.right - pad_r;
    let expand_rect = D2D_RECT_F {
        left: right_end - 20.0,
        top: body.top + 4.0,
        right: right_end,
        bottom: body.bottom - 4.0,
    };
    draw_chevron(
        ctx,
        strokes,
        (expand_rect.left + expand_rect.right) * 0.5,
        mid_y,
        3.8,
        true,
        p.palette.text_secondary,
    );
    hits.expand_toggle_rect = expand_rect;

    let wave_rect = D2D_RECT_F {
        left: expand_rect.left - 36.0,
        top: mid_y - 10.0,
        right: expand_rect.left - 5.0,
        bottom: mid_y + 10.0,
    };
    draw_mini_wave(ctx, strokes, wave_rect, p.audio, p.palette.wave_primary, p.palette.wave_secondary);

    // 3. 中部 4 组精密微仪表区（依据外壳特性微调左右留白）
    let metrics_left = if p.preset == ThemePreset::LiquidSplit {
        body.left + h * 0.88 + 20.0
    } else if p.preset == ThemePreset::MechaAmber {
        body.left + 72.0
    } else if p.preset == ThemePreset::BraunCeramic || p.preset == ThemePreset::SwissHorology || p.preset == ThemePreset::WedgwoodPorcelain {
        body.left + h * 0.94 + 12.0
    } else {
        core_r.right + 12.0
    };
    let metrics_right = if p.preset == ThemePreset::LiquidSplit {
        body.right - 102.0
    } else if p.preset == ThemePreset::MechaAmber {
        body.right - 94.0
    } else {
        draw_v_divider(ctx, wave_rect.left - 7.0, mid_y - 14.0, mid_y + 14.0, p.palette.divider);
        wave_rect.left - 11.0
    };

    let span = (metrics_right - metrics_left).max(200.0);
    let col_cpu = span * 0.23;
    let col_gpu = span * 0.23;
    let col_ssd = span * 0.255;
    let col_net = span - col_cpu - col_gpu - col_ssd;

    let m = p.metrics;
    let mut buf = StackUtf16::<16>::new();

    // CPU 仪表单元（上行读数 + 下行实时刻度/弧环）
    buf.clear();
    let cpu_col = if m.cpu_temp_c.is_some() {
        buf.push_temp_c(m.cpu_temp_c);
        p.palette.temp_color(m.cpu_temp_c, p.warn_c, p.crit_c)
    } else {
        buf.push_pct(m.cpu_usage_pct);
        p.palette.text_primary
    };
    let g_cpu = draw_gauge_cell_header(ctx, fonts, metrics_left, col_cpu, body, "CPU", buf.as_slice(), cpu_col, p.palette);
    draw_cpu_gauge(ctx, strokes, g_cpu, m.cpu_usage_pct, p.preset, p.palette);
    draw_v_divider(ctx, metrics_left + col_cpu, body.top + 11.0, body.bottom - 11.0, p.palette.divider);

    // GPU 仪表单元（上行温度 + 下行真实温度可动指针弧表）
    let x1 = metrics_left + col_cpu;
    buf.clear();
    let gpu_col = if m.gpu_temp_c.is_some() {
        buf.push_temp_c(m.gpu_temp_c);
        p.palette.temp_color(m.gpu_temp_c, p.warn_c, p.crit_c)
    } else if let Some(u) = m.gpu_usage_pct {
        buf.push_pct(u);
        p.palette.text_primary
    } else {
        buf.push_str("--");
        p.palette.text_muted
    };
    let g_gpu = draw_gauge_cell_header(ctx, fonts, x1, col_gpu, body, "GPU", buf.as_slice(), gpu_col, p.palette);
    draw_gpu_temp_dial(ctx, strokes, g_gpu, m.gpu_temp_c, p.preset, p.palette);
    draw_v_divider(ctx, x1 + col_gpu, body.top + 11.0, body.bottom - 11.0, p.palette.divider);

    // SSD 仪表单元（上行吞吐 + 下行点阵/标尺活跃图，点击直达磁盘明细）
    let x2 = x1 + col_gpu;
    buf.clear();
    let ssd_total = m.disk_read_kbps + m.disk_write_kbps;
    buf.push_rate_compact(ssd_total);
    let g_ssd = draw_gauge_cell_header(ctx, fonts, x2, col_ssd, body, "SSD", buf.as_slice(), p.palette.text_primary, p.palette);
    draw_ssd_activity_gauge(ctx, strokes, g_ssd, ssd_total, m.pulse_tick, p.preset, p.palette);
    hits.ssd_rect = D2D_RECT_F { left: x2, top: body.top, right: x2 + col_ssd, bottom: body.bottom };
    draw_v_divider(ctx, x2 + col_ssd, body.top + 11.0, body.bottom - 11.0, p.palette.divider);

    // NET 双向实时带宽单元（↑上行 + ↓下行 同步展示，点击直达进程网速排行）
    let x3 = x2 + col_ssd;
    draw_dual_net_metric(ctx, fonts, x3, col_net, body, m.net_up_kbps, m.net_down_kbps, p.palette);
    hits.net_rect = D2D_RECT_F { left: x3, top: body.top, right: x3 + col_net, bottom: body.bottom };
}

/// 绘制微仪表单元格上半部「标签 + 等宽主读数」（围绕 mid_y 黄金居中），并返回下半部微仪表绘制矩形
#[allow(clippy::too_many_arguments)]
fn draw_gauge_cell_header(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    left: f32,
    width: f32,
    body: D2D_RECT_F,
    label: &str,
    val_utf16: &[u16],
    val_color: Rgba,
    palette: &ThemePalette,
) -> D2D_RECT_F {
    let mid_y = (body.top + body.bottom) * 0.5;
    let top_row_top = mid_y - 16.5;
    let top_row_bot = mid_y + 1.0;
    let lbl_r = D2D_RECT_F { left: left + 6.0, top: top_row_top + 1.0, right: left + 31.0, bottom: top_row_bot };
    let val_r = D2D_RECT_F { left: left + 30.0, top: top_row_top, right: left + width - 6.0, bottom: top_row_bot };
    fonts.draw_str(ctx, &fonts.label_xs, label, lbl_r, palette.text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, val_utf16, val_r, val_color, AlignH::Right);

    D2D_RECT_F {
        left: left + 7.0,
        top: mid_y + 3.0,
        right: left + width - 7.0,
        bottom: mid_y + 16.5,
    }
}

/// 双向实时带宽双行微排：左居中 NET 微标 + 右上下两行等宽齐平（↑上行高亮 / ↓下行主色）
#[allow(clippy::too_many_arguments)]
fn draw_dual_net_metric(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    left: f32,
    width: f32,
    body: D2D_RECT_F,
    up_kbps: f32,
    down_kbps: f32,
    palette: &ThemePalette,
) {
    let mid_y = (body.top + body.bottom) * 0.5;
    let label_r = D2D_RECT_F { left: left + 6.0, top: body.top + 0.5, right: left + 29.0, bottom: body.bottom };
    fonts.draw_str(ctx, &fonts.label_xs, "NET", label_r, palette.text_muted, AlignH::Left);

    let val_left = left + 28.0;
    let val_right = left + width - 6.0;
    let up_r = D2D_RECT_F { left: val_left, top: mid_y - 14.0, right: val_right, bottom: mid_y - 0.5 };
    let dn_r = D2D_RECT_F { left: val_left, top: mid_y + 0.5, right: val_right, bottom: mid_y + 14.0 };

    let mut up_buf = StackUtf16::<16>::new();
    up_buf.push_u16(0x2191);
    up_buf.push_u16(b' ' as u16);
    up_buf.push_rate_compact(up_kbps);

    let mut dn_buf = StackUtf16::<16>::new();
    dn_buf.push_u16(0x2193);
    dn_buf.push_u16(b' ' as u16);
    dn_buf.push_rate_compact(down_kbps);

    let up_color = palette.accent.lerp(palette.text_primary, 0.25);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, up_buf.as_slice(), up_r, up_color, AlignH::Right);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, dn_buf.as_slice(), dn_r, palette.text_primary, AlignH::Right);
}

/// 绘制通知弹落横幅（开启隐私模式后同步隐藏应用名与绿色来源徽标，真正强防窥）
#[allow(clippy::too_many_arguments)]
pub fn draw_notification_banner(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    body: D2D_RECT_F,
    note: &IslandNotification,
    privacy_mode: bool,
    palette: &ThemePalette,
    hits: &mut IslandHitZones,
) {
    let badge_col = if privacy_mode {
        palette.text_muted
    } else {
        match note.kind {
            NotifyKind::WeChat => palette.wechat_green,
            NotifyKind::Qq | NotifyKind::System => palette.system_blue,
        }
    };
    let mid_y = (body.top + body.bottom) * 0.5;
    let badge = D2D_RECT_F {
        left: body.left + 16.0,
        top: mid_y - 17.0,
        right: body.left + 50.0,
        bottom: mid_y + 17.0,
    };
    draw_notify_badge(ctx, badge, badge_col);

    let pill = D2D_RECT_F {
        left: body.right - 66.0,
        top: mid_y - 12.0,
        right: body.right - 16.0,
        bottom: mid_y + 12.0,
    };
    draw_pill_button(ctx, pill, 12.0, badge_col.with_alpha(0.20), Some(badge_col.with_alpha(0.42)));
    fonts.draw_str(ctx, &fonts.meta_xs, "查看", pill, palette.text_primary, AlignH::Center);

    let (title_text, body_text) = note.display_lines(privacy_mode);
    let text_left = badge.right + 12.0;
    let text_right = pill.left - 10.0;
    let title_r = D2D_RECT_F { left: text_left, top: mid_y - 19.0, right: text_right, bottom: mid_y - 1.0 };
    let body_r = D2D_RECT_F { left: text_left, top: mid_y + 1.0, right: text_right, bottom: mid_y + 19.0 };

    fonts.draw_str(ctx, &fonts.title_zh, &title_text, title_r, palette.text_primary, AlignH::Left);
    fonts.draw_str(ctx, &fonts.body_zh, &body_text, body_r, palette.text_secondary, AlignH::Left);

    hits.notify_action_rect = Some(body);
    hits.expand_toggle_rect = pill;
}
