// 10. 光学液玻 · 钛白镜圈（香槟钛拉丝金属环 + 高透液态白光学玻璃 + 焦散光影 + 徕卡红宝石镜头 + 极简无框微仪表）

use std::f32::consts::PI;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_GRADIENT_STOP, D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1RenderTarget, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP, D2D1_GAMMA_2_2,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES,
    D2D1_ROUNDED_RECT,
};

use super::glass_surface::draw_chevron;
use super::luxury_surface::draw_rounded_bitmap;
use super::shells_dark::{draw_radial_aura, draw_soft_shadow};
use crate::audio::AudioSnapshot;
use crate::core::stack_text::StackUtf16;
use crate::render::layouts::{IslandHitZones, IslandRenderParams};
use crate::render::resources::{d2d_color, solid_brush, SharedStrokes};
use crate::render::text::{AlignH, FontKit};
use crate::theme::palette::{Rgba, ThemePalette};

/// 绘制光学液玻壳体（外围焦散光带 + 香槟钛拉丝金属外框 + 通透乳白光学玻璃内腔 + 双折射弧面高光）
pub fn draw_optical_glass_shell(
    ctx: &ID2D1DeviceContext,
    body: D2D_RECT_F,
    radius: f32,
    palette: &ThemePalette,
) {
    let w = body.right - body.left;
    let h = body.bottom - body.top;
    let cx = (body.left + body.right) * 0.5;
    let r = if h <= 64.0 { h * 0.5 } else { radius.min(22.0) };

    // 1. 柔和暖沙落影 + 玻璃底部微弱焦散透射白光（Caustics）
    draw_soft_shadow(ctx, body, r, palette.shadow_color, palette.shadow_strength);
    draw_radial_aura(ctx, cx, body.bottom + 2.5, w * 0.44, 9.5, Rgba::from_rgb(255, 253, 246, 0.24));

    // 2. 香槟银钛金属外框（四站圆柱金属反光渐变）
    let metal_stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(226, 223, 216, 0.99)) },
        D2D1_GRADIENT_STOP { position: 0.22, color: d2d_color(Rgba::from_rgb(254, 253, 250, 0.99)) },
        D2D1_GRADIENT_STOP { position: 0.72, color: d2d_color(Rgba::from_rgb(186, 178, 166, 0.99)) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(Rgba::from_rgb(144, 136, 124, 0.99)) },
    ];
    fill_rounded_multi(ctx, body, r, &metal_stops);
    stroke_rounded(ctx, inset(body, 0.5), (r - 0.5).max(2.0), Rgba::from_rgb(112, 104, 92, 0.68), 0.95);

    // 3. 高透厚光学白玻璃内腔（内缩 3.2 DIP，模拟厚白水晶玻璃上下微折射）
    let glass = inset(body, 3.2);
    let gr = (r - 3.2).max(6.0);
    let glass_stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(236, 238, 242, 0.94)) },
        D2D1_GRADIENT_STOP { position: 0.14, color: d2d_color(Rgba::from_rgb(252, 253, 254, 0.94)) },
        D2D1_GRADIENT_STOP { position: 0.78, color: d2d_color(Rgba::from_rgb(245, 246, 248, 0.93)) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(Rgba::from_rgb(224, 227, 232, 0.96)) },
    ];
    fill_rounded_multi(ctx, glass, gr, &glass_stops);

    // 4. 光学厚度双折射内环（外细金属凹槽阴影 + 玻璃内壁冷灰折射带 + 极锐白高光内圈）
    stroke_rounded(ctx, glass, gr, Rgba::from_rgb(132, 126, 118, 0.56), 0.9);
    stroke_rounded(ctx, inset(glass, 1.5), (gr - 1.5).max(4.0), Rgba::from_rgb(162, 168, 176, 0.24), 2.2);
    stroke_rounded(ctx, inset(glass, 1.0), (gr - 1.0).max(4.0), Rgba::from_rgb(255, 255, 255, 0.95), 1.0);

    // 5. 顶边与底边细长玻璃弧面折射亮丝
    let sheen_x1 = glass.left + gr * 0.75;
    let sheen_x2 = glass.right - gr * 0.75;
    if sheen_x2 > sheen_x1 + 20.0 {
        unsafe {
            if let Some(top_b) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.92)) {
                ctx.DrawLine(
                    D2D_POINT_2F { x: sheen_x1, y: glass.top + 1.4 },
                    D2D_POINT_2F { x: sheen_x2, y: glass.top + 1.4 },
                    &top_b,
                    1.2,
                    None,
                );
            }
            if let Some(bot_b) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.62)) {
                ctx.DrawLine(
                    D2D_POINT_2F { x: sheen_x1 + 8.0, y: glass.bottom - 1.4 },
                    D2D_POINT_2F { x: sheen_x2 - 8.0, y: glass.bottom - 1.4 },
                    &bot_b,
                    0.9,
                    None,
                );
            }
        }
    }
}

/// 光学液玻专属极简常驻微仪表条（无硬竖分隔线，纯靠留白、开放 C 形刻度弧、水平游标尺与脉动折线构图）
pub fn draw_optical_compact_strip(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    body: D2D_RECT_F,
    p: &IslandRenderParams<'_>,
    hits: &mut IslandHitZones,
) {
    let h = body.bottom - body.top;
    let hy = h * 0.5;
    let mid_y = (body.top + body.bottom) * 0.5;
    let lens_r_val = (hy * 0.56).clamp(15.0, 21.0);
    let lens_cx = body.left + hy + 1.5;
    let lens_r = D2D_RECT_F {
        left: lens_cx - lens_r_val,
        top: mid_y - lens_r_val,
        right: lens_cx + lens_r_val,
        bottom: mid_y + lens_r_val,
    };

    // 1. 左端徕卡香槟钛红宝石光学镜头（常驻态已由 3D 光追高精渲染，播歌时无缝切换圆角专辑封套）
    if p.audio.is_audible && p.album_cover.is_some() {
        if let Some(bmp) = p.album_cover {
            draw_rounded_bitmap(ctx, bmp, lens_r, lens_r_val * 0.85, p.palette.border_bottom.with_alpha(0.45));
        }
    } else if p.pbr_shell.is_none() {
        draw_optical_ruby_lens(ctx, lens_r, p.metrics.pulse_tick);
    }
    hits.play_pause_rect = lens_r;

    // 2. 右端固定区：6 根等距槽式声波柱 + 优雅纤细展开小箭头
    let expand_rect = D2D_RECT_F {
        left: body.right - 38.0,
        top: body.top + 6.0,
        right: body.right - 16.0,
        bottom: body.bottom - 6.0,
    };
    draw_chevron(ctx, strokes, (expand_rect.left + expand_rect.right) * 0.5, mid_y, 3.8, true, p.palette.text_primary);
    hits.expand_toggle_rect = expand_rect;

    let eq_rect = D2D_RECT_F {
        left: expand_rect.left - 34.0,
        top: mid_y - 12.0,
        right: expand_rect.left - 6.0,
        bottom: mid_y + 12.0,
    };
    draw_optical_eq_bars(ctx, strokes, eq_rect, p.audio, p.palette);

    // 3. 中部 4 组极简无竖线留白微仪表（全部围绕 mid_y 舒展黄金居中）
    let x_start = lens_r.right + 18.0;
    let x_end = eq_rect.left - 14.0;
    let span = (x_end - x_start).max(240.0);
    let w_cpu = span * 0.265;
    let w_gpu = span * 0.245;
    let w_ssd = span * 0.255;
    let w_net = span - w_cpu - w_gpu - w_ssd;

    let m = p.metrics;
    let mut buf = StackUtf16::<16>::new();
    let lbl_top = mid_y - 18.5;
    let lbl_bot = mid_y - 7.5;
    let val_top = mid_y - 7.5;
    let val_bot = mid_y + 8.5;

    // 3.1 CPU：左双行文字 + 紧贴右缘的开放 C 形精细刻度弧表（优雅环抱读数）
    let x0 = x_start;
    buf.clear();
    let cpu_col = if m.cpu_temp_c.is_some() {
        buf.push_temp_c(m.cpu_temp_c);
        p.palette.temp_color(m.cpu_temp_c, p.warn_c, p.crit_c)
    } else {
        buf.push_pct(m.cpu_usage_pct);
        p.palette.text_primary
    };
    fonts.draw_str(ctx, &fonts.label_xs, "CPU", D2D_RECT_F { left: x0, top: lbl_top, right: x0 + 40.0, bottom: lbl_bot }, p.palette.text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), D2D_RECT_F { left: x0, top: val_top, right: x0 + 44.0, bottom: val_bot }, cpu_col, AlignH::Left);
    draw_optical_cpu_c_gauge(ctx, strokes, x0 + 45.0, mid_y + 0.5, 14.5, m.cpu_usage_pct / 100.0, p.palette);

    // 3.2 GPU：双行温度 + 下方水平精细刻度游标尺 + 暖赤橙可动圆点
    let x1 = x0 + w_cpu + 2.0;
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
    fonts.draw_str(ctx, &fonts.label_xs, "GPU", D2D_RECT_F { left: x1, top: lbl_top, right: x1 + w_gpu - 8.0, bottom: lbl_bot }, p.palette.text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), D2D_RECT_F { left: x1, top: val_top, right: x1 + w_gpu - 8.0, bottom: val_bot }, gpu_col, AlignH::Left);
    let gpu_slider = D2D_RECT_F { left: x1, top: mid_y + 9.0, right: x1 + w_gpu - 16.0, bottom: mid_y + 18.0 };
    draw_optical_gpu_slider(ctx, gpu_slider, m.gpu_temp_c, p.palette);

    // 3.3 SSD：双行吞吐 + 下方灵动实时双峰心电脉动折线
    let x2 = x0 + w_cpu + w_gpu + 4.0;
    let ssd_total = m.disk_read_kbps + m.disk_write_kbps;
    buf.clear();
    buf.push_rate_compact(ssd_total);
    fonts.draw_str(ctx, &fonts.label_xs, "SSD", D2D_RECT_F { left: x2, top: lbl_top, right: x2 + w_ssd - 8.0, bottom: lbl_bot }, p.palette.text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), D2D_RECT_F { left: x2, top: val_top, right: x2 + w_ssd - 8.0, bottom: val_bot }, p.palette.text_primary, AlignH::Left);
    let ssd_wave = D2D_RECT_F { left: x2, top: mid_y + 8.0, right: x2 + w_ssd - 16.0, bottom: mid_y + 18.0 };
    draw_optical_ssd_wave(ctx, strokes, ssd_wave, ssd_total, m.pulse_tick, p.palette);
    hits.ssd_rect = D2D_RECT_F { left: x2 - 4.0, top: body.top, right: x2 + w_ssd - 4.0, bottom: body.bottom };

    // 3.4 NET：顶行浅灰 NET + 中行雾霾石板蓝 ↑上行 + 底行墨黑 ↓下行
    let x3 = x0 + w_cpu + w_gpu + w_ssd + 4.0;
    let net_r = x3 + w_net - 4.0;
    fonts.draw_str(ctx, &fonts.label_xs, "NET", D2D_RECT_F { left: x3, top: lbl_top, right: net_r, bottom: lbl_bot }, p.palette.text_muted, AlignH::Left);

    let mut up_buf = StackUtf16::<16>::new();
    up_buf.push_u16(0x2191);
    up_buf.push_u16(b' ' as u16);
    up_buf.push_rate_compact(m.net_up_kbps);

    let mut dn_buf = StackUtf16::<16>::new();
    dn_buf.push_u16(0x2193);
    dn_buf.push_u16(b' ' as u16);
    dn_buf.push_rate_compact(m.net_down_kbps);

    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, up_buf.as_slice(), D2D_RECT_F { left: x3, top: mid_y - 6.5, right: net_r, bottom: mid_y + 6.0 }, p.palette.text_secondary, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, dn_buf.as_slice(), D2D_RECT_F { left: x3, top: mid_y + 6.0, right: net_r, bottom: mid_y + 18.5 }, p.palette.text_primary, AlignH::Left);
    hits.net_rect = D2D_RECT_F { left: x3 - 4.0, top: body.top, right: x_end, bottom: body.bottom };
}

/// 徕卡香槟钛抛光镜圈 + 深邃光学红宝石镜片
fn draw_optical_ruby_lens(ctx: &ID2D1DeviceContext, rect: D2D_RECT_F, tick: u32) {
    let cx = (rect.left + rect.right) * 0.5;
    let cy = (rect.top + rect.bottom) * 0.5;
    let r = (rect.right - rect.left).min(rect.bottom - rect.top) * 0.5;

    // 外圈柔影 + 香槟钛抛光金属环
    let ring_stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(246, 244, 238, 1.0)) },
        D2D1_GRADIENT_STOP { position: 0.55, color: d2d_color(Rgba::from_rgb(198, 190, 178, 1.0)) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(142, 134, 122, 1.0)) },
    ];
    fill_ellipse_linear(ctx, cx, cy, r, &ring_stops);
    unsafe {
        if let Some(bd) = solid_brush(ctx, Rgba::from_rgb(112, 104, 94, 0.72)) {
            ctx.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &bd, 0.85, None);
        }
        // 内凹金属深槽
        if let Some(well) = solid_brush(ctx, Rgba::from_rgb(92, 82, 74, 0.88)) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r * 0.72, radiusY: r * 0.72 }, &well);
        }
    }

    // 深邃石榴红宝石光学球体（径向渐变：光心偏移左上营造真实曲面镜片感）
    let gem_r = r * 0.56;
    let pulse = if tick % 2 == 0 { 0.0 } else { 0.06 };
    let gem_stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(236, 98, 108, 1.0)) },
        D2D1_GRADIENT_STOP { position: 0.42, color: d2d_color(Rgba::from_rgb(184, 34, 46, 1.0)) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(Rgba::from_rgb(82, 10, 18, 1.0)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &gem_stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: D2D_POINT_2F { x: cx, y: cy },
                gradientOriginOffset: D2D_POINT_2F { x: -gem_r * (0.28 + pulse), y: -gem_r * 0.30 },
                radiusX: gem_r,
                radiusY: gem_r,
            };
            if let Ok(b) = ctx.CreateRadialGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: gem_r, radiusY: gem_r }, &b);
            }
        }
        // 镜面冷白微小镀膜反光点
        if let Some(sp) = solid_brush(ctx, Rgba::from_rgb(255, 240, 242, 0.86)) {
            ctx.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx - gem_r * 0.32, y: cy - gem_r * 0.34 },
                    radiusX: (gem_r * 0.24).max(1.1),
                    radiusY: (gem_r * 0.20).max(1.0),
                },
                &sp,
            );
        }
    }
}

/// CPU 开放 C 形精细圆弧刻度表（外圈精密短刻度 + 顶部深石墨实时实心弧进度）
fn draw_optical_cpu_c_gauge(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    cx: f32,
    cy: f32,
    r: f32,
    ratio: f32,
    palette: &ThemePalette,
) {
    let start_ang = -PI * 0.52;
    let total_sweep = PI * 1.24; // 左侧朝向数字留出优雅开口
    let end_ang = start_ang + total_sweep;
    let steps = 18usize;

    // 细密浅灰分度刻度
    if let Some(tb) = solid_brush(ctx, palette.text_muted.with_alpha(0.45)) {
        for i in 0..=steps {
            let a = start_ang + total_sweep * (i as f32 / steps as f32);
            let r_in = r - if i % 6 == 0 { 2.8 } else { 1.6 };
            unsafe {
                ctx.DrawLine(
                    D2D_POINT_2F { x: cx + r_in * a.cos(), y: cy + r_in * a.sin() },
                    D2D_POINT_2F { x: cx + r * a.cos(), y: cy + r * a.sin() },
                    &tb,
                    0.75,
                    None,
                );
            }
        }
    }
    // 内侧极淡连续细圆弧轨道
    draw_arc_poly(ctx, strokes, cx, cy, r - 2.6, start_ang, end_ang, 0.85, palette.track_bg);
    // 顶部顺时针实时深石墨粗弧进度
    let prog_end = start_ang + total_sweep * ratio.clamp(0.10, 1.0);
    draw_arc_poly(ctx, strokes, cx, cy, r, start_ang, prog_end, 1.85, palette.wave_primary);
}

/// GPU 水平精细刻度游标尺 + 悬停暖赤橙色温度滑动圆点
fn draw_optical_gpu_slider(ctx: &ID2D1DeviceContext, rect: D2D_RECT_F, temp_c: Option<f32>, palette: &ThemePalette) {
    let w = (rect.right - rect.left).max(20.0);
    let ticks = 18usize;
    let step = w / ticks as f32;
    if let Some(tb) = solid_brush(ctx, palette.text_muted.with_alpha(0.64)) {
        for i in 0..=ticks {
            let x = rect.left + i as f32 * step;
            let th = if i % 9 == 0 { 4.5 } else if i % 3 == 0 { 3.3 } else { 2.0 };
            unsafe {
                ctx.DrawLine(D2D_POINT_2F { x, y: rect.bottom }, D2D_POINT_2F { x, y: rect.bottom - th }, &tb, 0.8, None);
            }
        }
    }
    let t = temp_c.unwrap_or(46.0);
    let norm = ((t - 28.0) / 67.0).clamp(0.06, 0.96);
    let dot_x = rect.left + w * norm;
    let dot_y = rect.bottom - 6.8;
    if let Some(db) = solid_brush(ctx, palette.warn) {
        unsafe {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: dot_x, y: dot_y }, radiusX: 1.9, radiusY: 1.9 }, &db);
        }
    }
}

/// SSD 纤细实时心电脉动折线（平滑双波峰曲线，即便微读写也具有清晰灵动呼吸感）
fn draw_optical_ssd_wave(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    rect: D2D_RECT_F,
    total_kbps: f32,
    tick: u32,
    palette: &ThemePalette,
) {
    let w = (rect.right - rect.left).max(24.0);
    let h = (rect.bottom - rect.top).max(8.0);
    let level = ((total_kbps.max(0.0) + 12.0).log10() / 4.4).clamp(0.56, 1.0);
    // 极淡底基线
    if let Some(base) = solid_brush(ctx, palette.track_bg) {
        unsafe {
            ctx.DrawLine(D2D_POINT_2F { x: rect.left, y: rect.bottom }, D2D_POINT_2F { x: rect.right, y: rect.bottom }, &base, 0.7, None);
        }
    }
    const ENVELOPE: [f32; 15] = [0.10, 0.14, 0.28, 0.18, 0.14, 0.44, 0.34, 0.16, 0.26, 0.72, 1.00, 0.48, 0.18, 0.36, 0.20];
    let Some(line_b) = solid_brush(ctx, palette.wave_primary) else { return };
    let mut prev = D2D_POINT_2F { x: rect.left, y: rect.bottom - 1.0 };
    let n = ENVELOPE.len() - 1;
    for (i, &env) in ENVELOPE.iter().enumerate().skip(1) {
        let u = i as f32 / n as f32;
        let pulse = 0.78 + 0.22 * ((tick as f32 * 0.9 + i as f32 * 0.65).sin());
        let amp = (h - 1.0) * level * env * pulse;
        let pt = D2D_POINT_2F { x: rect.left + u * w, y: (rect.bottom - 0.8 - amp).max(rect.top) };
        unsafe { ctx.DrawLine(prev, pt, &line_b, 1.15, &strokes.round); }
        prev = pt;
    }
}

/// 右侧 6 根极细槽式实时声波均衡器（浅银灰轨道 + 深石墨实时跳动柱）
fn draw_optical_eq_bars(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    rect: D2D_RECT_F,
    audio: &AudioSnapshot,
    palette: &ThemePalette,
) {
    const BARS: usize = 6;
    const IDLE: [f32; BARS] = [0.42, 0.64, 0.34, 0.28, 0.48, 0.68];
    let step = (rect.right - rect.left) / BARS as f32;
    let h = (rect.bottom - rect.top).max(10.0);
    let bg_b = solid_brush(ctx, palette.wave_secondary);
    let fg_b = solid_brush(ctx, palette.wave_primary);

    for i in 0..BARS {
        let x = rect.left + (i as f32 + 0.5) * step;
        if let Some(ref b) = bg_b {
            unsafe {
                ctx.DrawLine(D2D_POINT_2F { x, y: rect.top }, D2D_POINT_2F { x, y: rect.bottom }, b, 1.65, &strokes.round);
            }
        }
        let amp = if audio.is_audible {
            let idx = (i * audio.bands.len()) / BARS;
            (audio.bands[idx] * 0.85 + 0.18).clamp(0.18, 0.96)
        } else {
            IDLE[i]
        };
        if let Some(ref f) = fg_b {
            unsafe {
                ctx.DrawLine(D2D_POINT_2F { x, y: rect.bottom }, D2D_POINT_2F { x, y: rect.bottom - h * amp }, f, 1.65, &strokes.round);
            }
        }
    }
}

fn draw_arc_poly(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    cx: f32,
    cy: f32,
    r: f32,
    start_ang: f32,
    end_ang: f32,
    width: f32,
    color: Rgba,
) {
    let Some(b) = solid_brush(ctx, color) else { return };
    const SEGS: usize = 20;
    let mut prev = D2D_POINT_2F { x: cx + r * start_ang.cos(), y: cy + r * start_ang.sin() };
    for i in 1..=SEGS {
        let a = start_ang + (end_ang - start_ang) * (i as f32 / SEGS as f32);
        let pt = D2D_POINT_2F { x: cx + r * a.cos(), y: cy + r * a.sin() };
        unsafe { ctx.DrawLine(prev, pt, &b, width, &strokes.round); }
        prev = pt;
    }
}

fn fill_rounded_multi(ctx: &ID2D1DeviceContext, rect: D2D_RECT_F, radius: f32, stops: &[D2D1_GRADIENT_STOP]) {
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: rect.left, y: rect.top },
                endPoint: D2D_POINT_2F { x: rect.left, y: rect.bottom },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius }, &b);
            }
        }
    }
}

fn fill_ellipse_linear(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, r: f32, stops: &[D2D1_GRADIENT_STOP]) {
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: cx - r * 0.5, y: cy - r },
                endPoint: D2D_POINT_2F { x: cx + r * 0.5, y: cy + r },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &b);
            }
        }
    }
}

fn stroke_rounded(ctx: &ID2D1DeviceContext, rect: D2D_RECT_F, radius: f32, color: Rgba, width: f32) {
    if let Some(b) = solid_brush(ctx, color) {
        unsafe {
            ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius }, &b, width, None);
        }
    }
}

#[inline]
fn inset(r: D2D_RECT_F, d: f32) -> D2D_RECT_F {
    D2D_RECT_F { left: r.left + d, top: r.top + d, right: r.right - d, bottom: r.bottom - d }
}
