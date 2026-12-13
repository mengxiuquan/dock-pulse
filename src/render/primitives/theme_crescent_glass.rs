// 15. 新月冰弧 · 悬浮玻璃（上扬微笑弯月高透冰玻璃翼 + 顺弧光轨仪表 + 蓝紫声波 + 底部独立玻璃水滴展开坠）

use std::f32::consts::PI;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_BEZIER_SEGMENT, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED, D2D1_GRADIENT_STOP,
    D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1Factory1, ID2D1PathGeometry, ID2D1RenderTarget, D2D1_ELLIPSE,
    D2D1_EXTEND_MODE_CLAMP, D2D1_GAMMA_2_2, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_ROUNDED_RECT,
};

use super::glass_surface::draw_chevron;
use super::lighting_fx::{draw_caustic_spot, draw_directional_shadow_geo, draw_directional_shadow_rr};
use super::luxury_surface::draw_rounded_bitmap;
use crate::audio::AudioSnapshot;
use crate::core::stack_text::StackUtf16;
use crate::render::layouts::{IslandHitZones, IslandRenderParams};
use crate::render::resources::{d2d_color, solid_brush, SharedStrokes};
use crate::render::text::{AlignH, FontKit};
use crate::theme::palette::{Rgba, ThemePalette};

/// 绘制悬浮新月冰弧玻璃外壳 + 底部独立玻璃水滴展开坠
pub fn draw_crescent_glass_shell(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    body: D2D_RECT_F,
    palette: &ThemePalette,
) {
    let h = body.bottom - body.top;
    if h > 68.0 {
        draw_directional_shadow_rr(ctx, body, 24.0, palette.shadow_color, 0.28);
        let stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(252, 254, 255, 0.88)) },
            D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(228, 238, 250, 0.92)) },
        ];
        unsafe {
            if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
                let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: D2D_POINT_2F { x: body.left, y: body.top }, endPoint: D2D_POINT_2F { x: body.left, y: body.bottom } };
                if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                    ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: body, radiusX: 24.0, radiusY: 24.0 }, &b);
                }
            }
            if let Some(hl) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.94)) {
                ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: body, radiusX: 24.0, radiusY: 24.0 }, &hl, 2.2, None);
            }
            if let Some(bd) = solid_brush(ctx, Rgba::from_rgb(148, 168, 196, 0.78)) {
                ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: body, radiusX: 24.0, radiusY: 24.0 }, &bd, 0.9, None);
            }
        }
        return;
    }

    let mx = (body.left + body.right) * 0.5;

    // 1. 优雅上扬新月冰玻璃主体弯弓（含定向落影 + 柔和冰蓝底辉 + 双折射冰晶玻璃壁）
    if let Some(geo) = build_crescent_geo(factory, body.left, body.top, body.right, body.bottom) {
        draw_directional_shadow_geo(ctx, &geo, palette.shadow_color, 0.30);
        draw_caustic_spot(ctx, mx, body.bottom + 1.5, 62.0, 4.0, Rgba::from_rgb(220, 236, 255, 0.16));

        let stops = [
            D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(252, 254, 255, 0.84)) },
            D2D1_GRADIENT_STOP { position: 0.55, color: d2d_color(Rgba::from_rgb(244, 248, 254, 0.86)) },
            D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(Rgba::from_rgb(224, 234, 248, 0.92)) },
        ];
        unsafe {
            if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
                let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: D2D_POINT_2F { x: 0.0, y: body.top }, endPoint: D2D_POINT_2F { x: 0.0, y: body.bottom } };
                if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) { ctx.FillGeometry(&geo, &b, None); }
            }
            if let Some(ice_wall) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.92)) { ctx.DrawGeometry(&geo, &ice_wall, 3.0, None); }
            if let Some(rim) = solid_brush(ctx, Rgba::from_rgb(142, 162, 190, 0.80)) { ctx.DrawGeometry(&geo, &rim, 0.95, None); }
        }
    }

    // 2. 底部正中央独立悬浮水滴玻璃展开小坠（与弯月底弧保持清晰通透留白）
    if let Some(drop_geo) = build_waterdrop_tab_geo(factory, mx, body.bottom + 5.0, body.bottom + 16.0) {
        draw_directional_shadow_geo(ctx, &drop_geo, palette.shadow_color, 0.32);
        let stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(254, 255, 255, 0.94)) },
            D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(218, 232, 248, 0.96)) },
        ];
        unsafe {
            if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
                let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: D2D_POINT_2F { x: mx, y: body.bottom + 5.0 }, endPoint: D2D_POINT_2F { x: mx, y: body.bottom + 16.0 } };
                if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) { ctx.FillGeometry(&drop_geo, &b, None); }
            }
            if let Some(hl) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.95)) { ctx.DrawGeometry(&drop_geo, &hl, 1.6, None); }
            if let Some(bd) = solid_brush(ctx, Rgba::from_rgb(138, 158, 186, 0.82)) { ctx.DrawGeometry(&drop_geo, &bd, 0.85, None); }
        }
    }
}

/// 绘制新月冰弧常驻微仪表条（顺弧轻柔起伏排列 + 弧形光轨 + 靛紫声波 + 底部水滴展开坠）
pub fn draw_crescent_compact_strip(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    body: D2D_RECT_F,
    p: &IslandRenderParams<'_>,
    hits: &mut IslandHitZones,
) {
    let h = body.bottom - body.top;
    let w = body.right - body.left;
    let mx = (body.left + body.right) * 0.5;
    let half_w = w * 0.475;
    let arch = h * 0.34;
    let mid_y_center = body.bottom - h * 0.36;

    // 1. 左上扬翼尖内的晶莹冰环珊瑚红核（严格对齐抛物新月左翼曲线中心！）
    let lx = mx - half_w * 0.82;
    let ly = mid_y_center - arch * 0.82 * 0.82;
    let core_r = D2D_RECT_F { left: lx - 11.0, top: ly - 11.0, right: lx + 11.0, bottom: ly + 11.0 };
    if p.audio.is_audible && p.album_cover.is_some() {
        if let Some(bmp) = p.album_cover {
            draw_rounded_bitmap(ctx, bmp, core_r, 10.5, p.palette.border_bottom);
        }
    } else if p.pbr_shell.is_none() {
        draw_crescent_coral_orb(ctx, lx, ly, p.metrics.pulse_tick);
    }
    hits.play_pause_rect = core_r;

    // 2. 右上扬翼尖内的 6 根靛蓝至亮紫声波柱（严格对齐抛物新月右翼中心！）
    let rx = mx + half_w * 0.80;
    let ry = mid_y_center - arch * 0.80 * 0.80;
    let eq_r = D2D_RECT_F { left: rx - 18.0, top: ry - 9.0, right: rx + 18.0, bottom: ry + 9.0 };
    draw_crescent_violet_eq(ctx, strokes, eq_r, p.audio);

    // 3. 底部悬浮水滴展开小坠内的小箭头
    draw_chevron(ctx, strokes, mx, body.bottom + 10.8, 3.0, true, p.palette.text_primary.with_alpha(0.78));
    hits.expand_toggle_rect = D2D_RECT_F { left: mx - 18.0, top: body.bottom + 2.0, right: mx + 18.0, bottom: body.bottom + 20.0 };

    // 4. 顺应新月大弯弓自然高低弧落的 4 组微仪表
    let x_start = body.left + 88.0;
    let x_end = body.right - 88.0;
    let span = (x_end - x_start).max(240.0);
    let w_cpu = span * 0.24;
    let w_gpu = span * 0.25;
    let w_ssd = span * 0.27;
    let w_net = span - w_cpu - w_gpu - w_ssd;

    let m = p.metrics;
    let mut buf = StackUtf16::<16>::new();

    // CPU（靠左微高 + 顺弧钴蓝微笑光轨）
    let x0 = x_start;
    let y0 = body.top + h * 0.36;
    buf.clear();
    let cpu_col = if m.cpu_temp_c.is_some() { buf.push_temp_c(m.cpu_temp_c); p.palette.temp_color(m.cpu_temp_c, p.warn_c, p.crit_c) } else { buf.push_pct(m.cpu_usage_pct); p.palette.text_primary };
    fonts.draw_str(ctx, &fonts.label_xs, "CPU", D2D_RECT_F { left: x0, top: y0, right: x0 + w_cpu - 6.0, bottom: y0 + 11.0 }, p.palette.text_muted, AlignH::Center);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), D2D_RECT_F { left: x0, top: y0 + 10.0, right: x0 + w_cpu - 6.0, bottom: y0 + 25.0 }, cpu_col, AlignH::Center);
    draw_smile_glow_arc(ctx, strokes, x0 + 8.0, x0 + w_cpu - 14.0, y0 + 29.0, m.cpu_usage_pct / 100.0, p.palette.accent, p.palette.track_bg);

    // GPU（中左低腹顺弧 + 顺弧珊瑚橘红微笑光轨）
    let x1 = x0 + w_cpu;
    let y1 = body.top + h * 0.44;
    buf.clear();
    let gpu_col = if m.gpu_temp_c.is_some() { buf.push_temp_c(m.gpu_temp_c); p.palette.temp_color(m.gpu_temp_c, p.warn_c, p.crit_c) } else if let Some(u) = m.gpu_usage_pct { buf.push_pct(u); p.palette.text_primary } else { buf.push_str("--"); p.palette.text_muted };
    fonts.draw_str(ctx, &fonts.label_xs, "GPU", D2D_RECT_F { left: x1, top: y1, right: x1 + w_gpu - 6.0, bottom: y1 + 11.0 }, p.palette.text_muted, AlignH::Center);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), D2D_RECT_F { left: x1, top: y1 + 10.0, right: x1 + w_gpu - 6.0, bottom: y1 + 25.0 }, gpu_col, AlignH::Center);
    let gpu_norm = ((m.gpu_temp_c.unwrap_or(46.0) - 28.0) / 65.0).clamp(0.18, 1.0);
    draw_smile_glow_arc(ctx, strokes, x1 + 8.0, x1 + w_gpu - 14.0, y1 + 29.0, gpu_norm, p.palette.warn, p.palette.track_bg);

    // SSD（中右低腹顺弧 + 靛蓝微柱频谱）
    let x2 = x1 + w_gpu;
    let y2 = body.top + h * 0.44;
    let ssd_total = m.disk_read_kbps + m.disk_write_kbps;
    buf.clear();
    buf.push_rate_compact(ssd_total);
    fonts.draw_str(ctx, &fonts.label_xs, "SSD", D2D_RECT_F { left: x2, top: y2, right: x2 + w_ssd - 6.0, bottom: y2 + 11.0 }, p.palette.text_muted, AlignH::Center);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), D2D_RECT_F { left: x2, top: y2 + 10.0, right: x2 + w_ssd - 6.0, bottom: y2 + 25.0 }, p.palette.text_primary, AlignH::Center);
    draw_crescent_ssd_bars(ctx, D2D_RECT_F { left: x2 + 8.0, top: y2 + 25.0, right: x2 + w_ssd - 14.0, bottom: y2 + 33.0 }, ssd_total, m.pulse_tick, p.palette);
    hits.ssd_rect = D2D_RECT_F { left: x2, top: body.top, right: x2 + w_ssd, bottom: body.bottom };

    // NET（靠右微高 + 亮海蓝 ↑ / 墨黑 ↓）
    let x3 = x2 + w_ssd;
    let y3 = body.top + h * 0.35;
    let net_r = x3 + w_net + 4.0;
    fonts.draw_str(ctx, &fonts.label_xs, "NET", D2D_RECT_F { left: x3 + 4.0, top: y3, right: net_r, bottom: y3 + 10.5 }, p.palette.text_muted, AlignH::Left);
    let mut up_b = StackUtf16::<16>::new();
    up_b.push_u16(0x2191);
    up_b.push_u16(b' ' as u16);
    up_b.push_rate_compact(m.net_up_kbps);
    let mut dn_b = StackUtf16::<16>::new();
    dn_b.push_u16(0x2193);
    dn_b.push_u16(b' ' as u16);
    dn_b.push_rate_compact(m.net_down_kbps);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, up_b.as_slice(), D2D_RECT_F { left: x3 + 4.0, top: y3 + 10.0, right: net_r, bottom: y3 + 22.0 }, p.palette.text_secondary, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, dn_b.as_slice(), D2D_RECT_F { left: x3 + 4.0, top: y3 + 21.5, right: net_r, bottom: y3 + 33.5 }, p.palette.text_primary, AlignH::Left);
    hits.net_rect = D2D_RECT_F { left: x3, top: body.top, right: x_end + 8.0, bottom: body.bottom };
}

fn build_crescent_geo(factory: &ID2D1Factory1, l: f32, t: f32, r: f32, b: f32) -> Option<ID2D1PathGeometry> {
    let w = r - l;
    let tip_y = t + 3.0;
    unsafe {
        let geo = factory.CreatePathGeometry().ok()?;
        let sink = geo.Open().ok()?;
        // 左上扬圆润翼尖起笔 -> 上弧柔和下弯至中央 -> 右上扬翼尖 -> 下弧优雅饱满大微笑弓形闭环
        sink.BeginFigure(D2D_POINT_2F { x: l + 10.0, y: tip_y }, D2D1_FIGURE_BEGIN_FILLED);
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: l + w * 0.28, y: t + 11.5 },
            point2: D2D_POINT_2F { x: r - w * 0.28, y: t + 11.5 },
            point3: D2D_POINT_2F { x: r - 10.0, y: tip_y },
        });
        // 右翼尖圆润折角
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: r + 2.0, y: tip_y - 2.0 },
            point2: D2D_POINT_2F { x: r + 1.0, y: tip_y + 14.0 },
            point3: D2D_POINT_2F { x: r - 18.0, y: tip_y + 21.0 },
        });
        // 饱满对称新月下底弧
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: r - w * 0.24, y: b + 4.0 },
            point2: D2D_POINT_2F { x: l + w * 0.24, y: b + 4.0 },
            point3: D2D_POINT_2F { x: l + 18.0, y: tip_y + 21.0 },
        });
        // 左翼尖圆润闭合
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: l - 1.0, y: tip_y + 14.0 },
            point2: D2D_POINT_2F { x: l - 2.0, y: tip_y - 2.0 },
            point3: D2D_POINT_2F { x: l + 10.0, y: tip_y },
        });
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        sink.Close().ok()?;
        Some(geo.into())
    }
}

fn build_waterdrop_tab_geo(factory: &ID2D1Factory1, mx: f32, top: f32, bot: f32) -> Option<ID2D1PathGeometry> {
    unsafe {
        let geo = factory.CreatePathGeometry().ok()?;
        let sink = geo.Open().ok()?;
        sink.BeginFigure(D2D_POINT_2F { x: mx - 11.0, y: top + 2.5 }, D2D1_FIGURE_BEGIN_FILLED);
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: mx - 9.0, y: top - 0.5 },
            point2: D2D_POINT_2F { x: mx + 9.0, y: top - 0.5 },
            point3: D2D_POINT_2F { x: mx + 11.0, y: top + 2.5 },
        });
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: mx + 12.0, y: top + 7.5 },
            point2: D2D_POINT_2F { x: mx + 3.5, y: bot },
            point3: D2D_POINT_2F { x: mx, y: bot },
        });
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: mx - 3.5, y: bot },
            point2: D2D_POINT_2F { x: mx - 12.0, y: top + 7.5 },
            point3: D2D_POINT_2F { x: mx - 11.0, y: top + 2.5 },
        });
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        sink.Close().ok()?;
        Some(geo.into())
    }
}

fn draw_crescent_coral_orb(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, tick: u32) {
    unsafe {
        if let Some(ring_bg) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.85)) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: 9.5, radiusY: 9.5 }, &ring_bg);
        }
        if let Some(ring_bd) = solid_brush(ctx, Rgba::from_rgb(162, 178, 202, 0.65)) {
            ctx.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: 9.5, radiusY: 9.5 }, &ring_bd, 0.9, None);
        }
        let r = if tick % 2 == 0 { 4.8 } else { 5.2 };
        let stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(255, 134, 118, 1.0)) },
            D2D1_GRADIENT_STOP { position: 0.65, color: d2d_color(Rgba::from_rgb(244, 72, 58, 0.96)) },
            D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(244, 72, 58, 0.0)) },
        ];
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: D2D_POINT_2F { x: cx, y: cy }, gradientOriginOffset: D2D_POINT_2F { x: -0.8, y: -0.8 }, radiusX: r + 2.2, radiusY: r + 2.2 };
            if let Ok(b) = ctx.CreateRadialGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r + 2.2, radiusY: r + 2.2 }, &b);
            }
        }
    }
}

fn draw_smile_glow_arc(ctx: &ID2D1DeviceContext, strokes: &SharedStrokes, l: f32, r: f32, y: f32, ratio: f32, fg: Rgba, bg: Rgba) {
    let w = (r - l).max(20.0);
    const STEPS: usize = 12;
    if let Some(tb) = solid_brush(ctx, bg) {
        let mut prev = D2D_POINT_2F { x: l, y: y - 1.5 };
        for i in 1..=STEPS {
            let u = i as f32 / STEPS as f32;
            let pt = D2D_POINT_2F { x: l + w * u, y: y - 1.5 + (u * PI).sin() * 3.8 };
            unsafe { ctx.DrawLine(prev, pt, &tb, 1.5, &strokes.round); }
            prev = pt;
        }
    }
    let lit = (ratio.clamp(0.14, 1.0) * STEPS as f32).ceil() as usize;
    if let Some(gb) = solid_brush(ctx, fg.with_alpha(0.32)) {
        let mut prev = D2D_POINT_2F { x: l, y: y - 1.5 };
        for i in 1..=lit.min(STEPS) {
            let u = i as f32 / STEPS as f32;
            let pt = D2D_POINT_2F { x: l + w * u, y: y - 1.5 + (u * PI).sin() * 3.8 };
            unsafe { ctx.DrawLine(prev, pt, &gb, 3.8, &strokes.round); }
            prev = pt;
        }
    }
    if let Some(fb) = solid_brush(ctx, fg) {
        let mut prev = D2D_POINT_2F { x: l, y: y - 1.5 };
        for i in 1..=lit.min(STEPS) {
            let u = i as f32 / STEPS as f32;
            let pt = D2D_POINT_2F { x: l + w * u, y: y - 1.5 + (u * PI).sin() * 3.8 };
            unsafe { ctx.DrawLine(prev, pt, &fb, 1.9, &strokes.round); }
            prev = pt;
        }
    }
}

fn draw_crescent_ssd_bars(ctx: &ID2D1DeviceContext, rect: D2D_RECT_F, kbps: f32, tick: u32, pal: &ThemePalette) {
    const BARS: usize = 14;
    let step = (rect.right - rect.left).max(20.0) / BARS as f32;
    let max_h = (rect.bottom - rect.top).max(5.0);
    let level = ((kbps.max(0.0) + 12.0).log10() / 4.8).clamp(0.45, 1.0);
    let lit = ((level * BARS as f32).round() as usize).clamp(5, BARS);
    for i in 0..BARS {
        let wave = 0.28 + 0.72 * ((((i * 5 + tick as usize * 2) % 9) as f32) / 8.0);
        let bh = (max_h * wave).clamp(1.6, max_h);
        let x = rect.left + (i as f32 + 0.5) * step;
        let col = if i < lit { pal.wave_primary.with_alpha(0.85) } else { pal.text_muted.with_alpha(0.32) };
        if let Some(b) = solid_brush(ctx, col) {
            unsafe { ctx.DrawLine(D2D_POINT_2F { x, y: rect.bottom }, D2D_POINT_2F { x, y: rect.bottom - bh }, &b, 1.1, None); }
        }
    }
}

fn draw_crescent_violet_eq(ctx: &ID2D1DeviceContext, strokes: &SharedStrokes, rect: D2D_RECT_F, audio: &AudioSnapshot) {
    const BARS: usize = 6;
    const IDLE: [f32; BARS] = [0.42, 0.80, 0.54, 0.38, 0.88, 0.56];
    let step = (rect.right - rect.left) / BARS as f32;
    let h = (rect.bottom - rect.top).max(10.0);
    let mid_y = (rect.top + rect.bottom) * 0.5;
    let c_left = Rgba::from_rgb(76, 134, 238, 0.94);
    let c_right = Rgba::from_rgb(138, 102, 234, 0.94);
    for i in 0..BARS {
        let x = rect.left + (i as f32 + 0.5) * step;
        let amp = if audio.is_audible { (audio.bands[(i * audio.bands.len()) / BARS] * 0.85 + 0.22).clamp(0.22, 0.98) } else { IDLE[i] };
        let half = (h * amp * 0.5).max(2.0);
        let col = c_left.lerp(c_right, i as f32 / (BARS - 1) as f32);
        if let Some(b) = solid_brush(ctx, col) {
            unsafe { ctx.DrawLine(D2D_POINT_2F { x, y: mid_y - half }, D2D_POINT_2F { x, y: mid_y + half }, &b, 1.8, &strokes.round); }
        }
    }
}
