// 11. 白瓷机甲 · 冰晶分体常驻微仪表组件（珊瑚红核 + CPU 蓝条 + GPU 珊瑚温波 + SSD 密柱 + 钴蓝 NET & 声波）

use windows::Win32::Graphics::Direct2D::Common::{D2D1_GRADIENT_STOP, D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1RenderTarget, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP, D2D1_GAMMA_2_2,
    D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES,
};

use super::glass_surface::{draw_chevron, draw_v_divider};
use super::luxury_surface::draw_rounded_bitmap;
use crate::audio::AudioSnapshot;
use crate::core::stack_text::StackUtf16;
use crate::render::layouts::{IslandHitZones, IslandRenderParams};
use crate::render::resources::{d2d_color, solid_brush, SharedStrokes};
use crate::render::text::{AlignH, FontKit};
use crate::theme::palette::{Rgba, ThemePalette};

/// 绘制白瓷机甲常驻微仪表条与底部悬浮小耳片展开按钮
pub fn draw_mecha_frost_compact_strip(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    body: D2D_RECT_F,
    p: &IslandRenderParams<'_>,
    hits: &mut IslandHitZones,
) {
    let h = body.bottom - body.top;
    let mid_y = (body.top + body.bottom) * 0.5;
    let mx = (body.left + body.right) * 0.5;

    // 1. 左圆盾核心：常驻态由 3D 光追高精渲染珊瑚红核，播歌有封套时无缝切为圆角封面
    let pod_r = (h * 0.38).clamp(18.0, 24.0);
    let shield_cx = body.left + pod_r + 2.0;
    let core_sz = (pod_r * 1.25).clamp(24.0, 30.0);
    let core_r = D2D_RECT_F {
        left: shield_cx - core_sz * 0.5,
        top: mid_y - core_sz * 0.5,
        right: shield_cx + core_sz * 0.5,
        bottom: mid_y + core_sz * 0.5,
    };
    if p.audio.is_audible && p.album_cover.is_some() {
        if let Some(bmp) = p.album_cover {
            draw_rounded_bitmap(ctx, bmp, core_r, core_sz * 0.48, p.palette.border_bottom);
        }
    } else if p.pbr_shell.is_none() {
        draw_frost_coral_core(ctx, shield_cx, mid_y, p.metrics.pulse_tick);
    }
    hits.play_pause_rect = core_r;

    // 2. 底边正中悬浮梯形展开耳片内的小箭头
    draw_chevron(ctx, strokes, mx, body.bottom + 9.0, 3.2, true, p.palette.text_primary.with_alpha(0.76));
    hits.expand_toggle_rect = D2D_RECT_F { left: mx - 22.0, top: body.bottom, right: mx + 22.0, bottom: body.bottom + 18.0 };

    // 3. 右独立斜切声波舱内的 6 根皇家亮钴蓝声波柱
    let eq_rect = D2D_RECT_F { left: body.right - 42.0, top: mid_y - 13.0, right: body.right - 12.0, bottom: mid_y + 13.0 };
    draw_frost_cobalt_eq(ctx, strokes, eq_rect, p.audio, p.palette);

    // 4. 中央主舱 4 组精密微仪表（围绕 mid_y 黄金居中）
    let x_start = body.left + pod_r * 2.0 + 34.0;
    let x_end = body.right - 78.0;
    let span = (x_end - x_start).max(220.0);
    let w_cpu = span * 0.245;
    let w_gpu = span * 0.245;
    let w_ssd = span * 0.265;
    let w_net = span - w_cpu - w_gpu - w_ssd;

    let m = p.metrics;
    let mut buf = StackUtf16::<16>::new();
    let lbl_top = mid_y - 19.0;
    let lbl_bot = mid_y - 8.5;
    let val_top = mid_y - 8.5;
    let val_bot = mid_y + 8.0;
    let div_t = mid_y - 17.0;
    let div_b = mid_y + 17.0;

    // CPU：蓝条
    let x0 = x_start;
    buf.clear();
    let cpu_col = if m.cpu_temp_c.is_some() {
        buf.push_temp_c(m.cpu_temp_c);
        p.palette.temp_color(m.cpu_temp_c, p.warn_c, p.crit_c)
    } else {
        buf.push_pct(m.cpu_usage_pct);
        p.palette.text_primary
    };
    fonts.draw_str(ctx, &fonts.label_xs, "CPU", D2D_RECT_F { left: x0, top: lbl_top, right: x0 + w_cpu - 6.0, bottom: lbl_bot }, p.palette.text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), D2D_RECT_F { left: x0, top: val_top, right: x0 + w_cpu - 6.0, bottom: val_bot }, cpu_col, AlignH::Left);
    draw_frost_cpu_bar(ctx, strokes, x0, mid_y + 13.5, w_cpu - 18.0, m.cpu_usage_pct / 100.0, p.palette);
    draw_v_divider(ctx, x0 + w_cpu - 6.0, div_t, div_b, p.palette.divider);

    // GPU：珊瑚橘红温曲线
    let x1 = x0 + w_cpu;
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
    fonts.draw_str(ctx, &fonts.label_xs, "GPU", D2D_RECT_F { left: x1, top: lbl_top, right: x1 + w_gpu - 6.0, bottom: lbl_bot }, p.palette.text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), D2D_RECT_F { left: x1, top: val_top, right: x1 + w_gpu - 6.0, bottom: val_bot }, gpu_col, AlignH::Left);
    let gpu_curve = D2D_RECT_F { left: x1, top: mid_y + 8.5, right: x1 + w_gpu - 16.0, bottom: mid_y + 17.5 };
    draw_frost_gpu_wave(ctx, strokes, gpu_curve, m.gpu_temp_c, p.palette);
    draw_v_divider(ctx, x1 + w_gpu - 6.0, div_t, div_b, p.palette.divider);

    // SSD：15 根细密竖条微型柱谱
    let x2 = x1 + w_gpu;
    let ssd_total = m.disk_read_kbps + m.disk_write_kbps;
    buf.clear();
    buf.push_rate_compact(ssd_total);
    fonts.draw_str(ctx, &fonts.label_xs, "SSD", D2D_RECT_F { left: x2, top: lbl_top, right: x2 + w_ssd - 6.0, bottom: lbl_bot }, p.palette.text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), D2D_RECT_F { left: x2, top: val_top, right: x2 + w_ssd - 6.0, bottom: val_bot }, p.palette.text_primary, AlignH::Left);
    let ssd_bars = D2D_RECT_F { left: x2, top: mid_y + 8.5, right: x2 + w_ssd - 16.0, bottom: mid_y + 17.5 };
    draw_frost_ssd_bars(ctx, ssd_bars, ssd_total, m.pulse_tick, p.palette);
    hits.ssd_rect = D2D_RECT_F { left: x2 - 4.0, top: body.top, right: x2 + w_ssd - 4.0, bottom: body.bottom };
    draw_v_divider(ctx, x2 + w_ssd - 6.0, div_t, div_b, p.palette.divider);

    // NET：皇家钴蓝 ↑上行 + 墨黑 ↓下行
    let x3 = x2 + w_ssd;
    let net_r = x3 + w_net + 4.0;
    fonts.draw_str(ctx, &fonts.label_xs, "NET", D2D_RECT_F { left: x3, top: lbl_top, right: net_r, bottom: lbl_bot }, p.palette.text_muted, AlignH::Left);

    let mut up_buf = StackUtf16::<16>::new();
    up_buf.push_u16(0x2191);
    up_buf.push_u16(b' ' as u16);
    up_buf.push_rate_compact(m.net_up_kbps);

    let mut dn_buf = StackUtf16::<16>::new();
    dn_buf.push_u16(0x2193);
    dn_buf.push_u16(b' ' as u16);
    dn_buf.push_rate_compact(m.net_down_kbps);

    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, up_buf.as_slice(), D2D_RECT_F { left: x3, top: mid_y - 7.0, right: net_r, bottom: mid_y + 6.0 }, p.palette.text_secondary, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, dn_buf.as_slice(), D2D_RECT_F { left: x3, top: mid_y + 5.5, right: net_r, bottom: mid_y + 18.0 }, p.palette.text_primary, AlignH::Left);
    hits.net_rect = D2D_RECT_F { left: x3 - 4.0, top: body.top, right: x_end + 4.0, bottom: body.bottom };
}

fn draw_frost_coral_core(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, tick: u32) {
    let halo_r = if tick % 2 == 0 { 9.0 } else { 9.6 };
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(255, 134, 114, 1.0)) },
        D2D1_GRADIENT_STOP { position: 0.45, color: d2d_color(Rgba::from_rgb(246, 80, 64, 0.96)) },
        D2D1_GRADIENT_STOP { position: 0.72, color: d2d_color(Rgba::from_rgb(246, 92, 74, 0.26)) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(Rgba::from_rgb(246, 92, 74, 0.0)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: D2D_POINT_2F { x: cx, y: cy },
                gradientOriginOffset: D2D_POINT_2F { x: -1.0, y: -1.2 },
                radiusX: halo_r,
                radiusY: halo_r,
            };
            if let Ok(b) = ctx.CreateRadialGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: halo_r, radiusY: halo_r }, &b);
            }
        }
    }
}

fn draw_frost_cpu_bar(ctx: &ID2D1DeviceContext, strokes: &SharedStrokes, left: f32, y: f32, width: f32, ratio: f32, palette: &ThemePalette) {
    let w = width.max(24.0);
    unsafe {
        if let Some(bg) = solid_brush(ctx, palette.track_bg) {
            ctx.DrawLine(D2D_POINT_2F { x: left, y }, D2D_POINT_2F { x: left + w, y }, &bg, 2.8, &strokes.round);
        }
        let fill_w = (w * ratio.clamp(0.08, 1.0)).max(5.5);
        if let Some(fg) = solid_brush(ctx, palette.accent) {
            ctx.DrawLine(D2D_POINT_2F { x: left, y }, D2D_POINT_2F { x: left + fill_w, y }, &fg, 2.8, &strokes.round);
        }
    }
}

fn draw_frost_gpu_wave(ctx: &ID2D1DeviceContext, strokes: &SharedStrokes, rect: D2D_RECT_F, temp_c: Option<f32>, palette: &ThemePalette) {
    let w = (rect.right - rect.left).max(24.0);
    let h = (rect.bottom - rect.top).max(7.0);
    let norm = (0.65 + ((temp_c.unwrap_or(46.0) - 28.0) / 65.0).clamp(0.0, 1.0) * 0.35).clamp(0.65, 1.0);
    const SHAPE: [f32; 11] = [0.34, 0.22, 0.14, 0.20, 0.46, 0.78, 0.96, 1.00, 0.80, 0.62, 0.52];
    let n = SHAPE.len() - 1;

    if let Some(glow) = solid_brush(ctx, palette.warn.with_alpha(0.24)) {
        let mut prev = D2D_POINT_2F { x: rect.left, y: rect.bottom - h * SHAPE[0] * norm + 1.5 };
        for (i, &s) in SHAPE.iter().enumerate().skip(1) {
            let pt = D2D_POINT_2F { x: rect.left + w * (i as f32 / n as f32), y: rect.bottom - h * s * norm + 1.5 };
            unsafe { ctx.DrawLine(prev, pt, &glow, 3.2, &strokes.round); }
            prev = pt;
        }
    }
    if let Some(fg) = solid_brush(ctx, palette.warn) {
        let mut prev = D2D_POINT_2F { x: rect.left, y: rect.bottom - h * SHAPE[0] * norm };
        for (i, &s) in SHAPE.iter().enumerate().skip(1) {
            let pt = D2D_POINT_2F { x: rect.left + w * (i as f32 / n as f32), y: rect.bottom - h * s * norm };
            unsafe { ctx.DrawLine(prev, pt, &fg, 1.5, &strokes.round); }
            prev = pt;
        }
    }
}

fn draw_frost_ssd_bars(ctx: &ID2D1DeviceContext, rect: D2D_RECT_F, total_kbps: f32, tick: u32, palette: &ThemePalette) {
    const BARS: usize = 15;
    let step = (rect.right - rect.left).max(24.0) / BARS as f32;
    let max_h = (rect.bottom - rect.top).max(6.0);
    let level = ((total_kbps.max(0.0) + 12.0).log10() / 4.8).clamp(0.45, 1.0);
    let active_cut = ((level * BARS as f32).round() as usize).clamp(5, BARS);

    for i in 0..BARS {
        let wave = 0.28 + 0.72 * ((((i * 5 + tick as usize * 2) % 9) as f32) / 8.0);
        let bh = (max_h * wave).clamp(2.2, max_h);
        let x = rect.left + (i as f32 + 0.5) * step;
        let col = if i < active_cut { palette.text_primary.with_alpha(0.68) } else { palette.text_muted.with_alpha(0.32) };
        if let Some(b) = solid_brush(ctx, col) {
            unsafe { ctx.DrawLine(D2D_POINT_2F { x, y: rect.bottom }, D2D_POINT_2F { x, y: rect.bottom - bh }, &b, 1.15, None); }
        }
    }
}

fn draw_frost_cobalt_eq(ctx: &ID2D1DeviceContext, strokes: &SharedStrokes, rect: D2D_RECT_F, audio: &AudioSnapshot, palette: &ThemePalette) {
    const BARS: usize = 6;
    const IDLE: [f32; BARS] = [0.46, 0.34, 0.58, 0.36, 0.44, 0.64];
    let step = (rect.right - rect.left) / BARS as f32;
    let h = (rect.bottom - rect.top).max(10.0);
    let bg_b = solid_brush(ctx, palette.wave_secondary);
    let fg_b = solid_brush(ctx, palette.wave_primary);

    for i in 0..BARS {
        let x = rect.left + (i as f32 + 0.5) * step;
        if let Some(ref b) = bg_b {
            unsafe { ctx.DrawLine(D2D_POINT_2F { x, y: rect.top }, D2D_POINT_2F { x, y: rect.bottom }, b, 1.75, &strokes.round); }
        }
        let amp = if audio.is_audible {
            let idx = (i * audio.bands.len()) / BARS;
            (audio.bands[idx] * 0.86 + 0.18).clamp(0.18, 0.96)
        } else {
            IDLE[i]
        };
        if let Some(ref f) = fg_b {
            unsafe { ctx.DrawLine(D2D_POINT_2F { x, y: rect.bottom }, D2D_POINT_2F { x, y: rect.bottom - h * amp }, f, 1.75, &strokes.round); }
        }
    }
}
