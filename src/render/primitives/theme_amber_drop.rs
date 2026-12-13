// 13. 琥珀液滴 · 吹制玻璃（独立晶莹凝珠 + 有机葫芦收腰连颈吹制玻璃 + 焦散光斑 + 液态弯曲镜面高光）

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

/// 绘制暖琥珀有机吹制玻璃体（含定向阴影 + 玻璃焦散光斑 + 菲涅耳琥珀折光边 + 弯曲纯白液态高光）
pub fn draw_amber_drop_shell(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    body: D2D_RECT_F,
    palette: &ThemePalette,
) {
    let h = body.bottom - body.top;
    if h > 68.0 {
        draw_directional_shadow_rr(ctx, body, 26.0, palette.shadow_color, 0.34);
        draw_caustic_spot(ctx, (body.left + body.right) * 0.5, body.bottom + 5.0, (body.right - body.left) * 0.32, 9.0, Rgba::from_rgb(255, 246, 224, 0.55));
        let stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(254, 246, 234, 0.90)) },
            D2D1_GRADIENT_STOP { position: 0.6, color: d2d_color(Rgba::from_rgb(242, 222, 196, 0.88)) },
            D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(220, 186, 146, 0.94)) },
        ];
        unsafe {
            if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
                let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: D2D_POINT_2F { x: body.left, y: body.top }, endPoint: D2D_POINT_2F { x: body.left, y: body.bottom } };
                if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                    ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: body, radiusX: 26.0, radiusY: 26.0 }, &b);
                }
            }
            if let Some(fres) = solid_brush(ctx, Rgba::from_rgb(154, 102, 54, 0.45)) {
                ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: body, radiusX: 26.0, radiusY: 26.0 }, &fres, 4.0, None);
            }
            if let Some(hl) = solid_brush(ctx, Rgba::from_rgb(255, 252, 246, 0.90)) {
                ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: body, radiusX: 26.0, radiusY: 26.0 }, &hl, 1.5, None);
            }
        }
        return;
    }

    let mid_y = (body.top + body.bottom) * 0.5;

    // 1. 左端独立晶莹吹制玻璃水珠 + 影底焦散亮斑
    let orb_cx = body.left + 18.0;
    let orb_r = 14.5;
    draw_glass_orb_shell(ctx, orb_cx, mid_y, orb_r, palette.shadow_color);

    // 2. 右侧一体葫芦双峰 + 细玻璃颈 + 水滴尾泡吹制玻璃体
    let blob_l = body.left + 44.0;
    let blob_r = body.right - 2.0;
    if let Some(blob_geo) = build_blown_glass_blob(factory, blob_l, body.top, blob_r, body.bottom) {
        // 2a. 暖褐定向右下落影
        draw_directional_shadow_geo(ctx, &blob_geo, palette.shadow_color, 0.34);

        // 2b. 紧贴玻璃底缘的柔润暖琥珀焦散光带（深浅壁纸均自然融洽无突兀白斑）
        let bw = blob_r - blob_l;
        draw_caustic_spot(ctx, blob_l + bw * 0.22, body.bottom + 2.2, 24.0, 4.5, Rgba::from_rgb(255, 226, 178, 0.24));
        draw_caustic_spot(ctx, blob_l + bw * 0.62, body.bottom + 2.2, 26.0, 4.5, Rgba::from_rgb(255, 226, 178, 0.22));
        draw_caustic_spot(ctx, blob_r - 22.0, body.bottom + 1.8, 14.0, 3.8, Rgba::from_rgb(255, 226, 178, 0.20));

        // 2c. 吹制暖琥珀玻璃通透渐变填充 + 菲涅耳焦糖暗壁 + 亮玻璃高光壁
        let stops = [
            D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(254, 244, 228, 0.86)) },
            D2D1_GRADIENT_STOP { position: 0.36, color: d2d_color(Rgba::from_rgb(248, 232, 210, 0.82)) },
            D2D1_GRADIENT_STOP { position: 0.78, color: d2d_color(Rgba::from_rgb(234, 206, 174, 0.86)) },
            D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(Rgba::from_rgb(206, 164, 122, 0.90)) },
        ];
        unsafe {
            if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
                let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: D2D_POINT_2F { x: 0.0, y: body.top }, endPoint: D2D_POINT_2F { x: 0.0, y: body.bottom } };
                if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) { ctx.FillGeometry(&blob_geo, &b, None); }
            }
            // 厚吹制玻璃菲涅耳折射琥珀边缘（粗暖棕折射带 + 亮暖白高光环 + 锐利焦糖外棱）
            if let Some(fres) = solid_brush(ctx, Rgba::from_rgb(138, 86, 44, 0.44)) { ctx.DrawGeometry(&blob_geo, &fres, 4.6, None); }
            if let Some(spec) = solid_brush(ctx, Rgba::from_rgb(255, 252, 244, 0.90)) { ctx.DrawGeometry(&blob_geo, &spec, 1.9, None); }
            if let Some(rim) = solid_brush(ctx, Rgba::from_rgb(122, 76, 38, 0.65)) { ctx.DrawGeometry(&blob_geo, &rim, 0.85, None); }
        }

        // 2d. 顶部三段圆润弯曲镜面反光亮丝（还原真实曲面玻璃的液态高光反光带）
        draw_liquid_specular_arc(ctx, blob_l + bw * 0.19, body.top + 6.5, 26.0, 4.2);
        draw_liquid_specular_arc(ctx, blob_l + bw * 0.59, body.top + 6.5, 28.0, 4.2);
        draw_liquid_specular_arc(ctx, blob_r - 24.0, body.top + 8.5, 13.0, 3.2);
    }
}

/// 绘制琥珀液滴常驻微仪表条（完美适配 448x96 丰满 3D 吹制玻璃葫芦比例，全部元素围绕 mid_y 黄金居中）
pub fn draw_amber_drop_compact_strip(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    body: D2D_RECT_F,
    p: &IslandRenderParams<'_>,
    hits: &mut IslandHitZones,
) {
    let h = body.bottom - body.top;
    let mid_y = (body.top + body.bottom) * 0.5;
    let orb_r = (h * 0.215).clamp(16.0, 22.0);
    let orb_cx = body.left + orb_r + 4.0;

    // 1. 左玻璃珠热区（平时展示 3D 光追真折射红凝珠，播歌时切换圆角专辑封面）
    let core_r = D2D_RECT_F { left: orb_cx - orb_r * 0.72, top: mid_y - orb_r * 0.72, right: orb_cx + orb_r * 0.72, bottom: mid_y + orb_r * 0.72 };
    if p.audio.is_audible && p.album_cover.is_some() {
        if let Some(bmp) = p.album_cover {
            draw_rounded_bitmap(ctx, bmp, core_r, orb_r * 0.70, p.palette.border_bottom);
        }
    } else if p.pbr_shell.is_none() {
        draw_amber_inner_bead(ctx, orb_cx, mid_y, 7.2, p.metrics.pulse_tick);
    }
    hits.play_pause_rect = core_r;

    // 2. 右端水滴尾泡内的暖古铜声波 + 纤细展开箭头（严格居中于尾泡圆心！）
    let r_tail = h * 0.335;
    let tail_cx = body.right - r_tail - 3.0;
    let expand_r = D2D_RECT_F { left: tail_cx + 6.0, top: mid_y - 16.0, right: tail_cx + r_tail, bottom: mid_y + 16.0 };
    draw_chevron(ctx, strokes, tail_cx + 15.0, mid_y, 3.6, true, p.palette.text_primary);
    hits.expand_toggle_rect = expand_r;

    let eq_r = D2D_RECT_F { left: tail_cx - 19.0, top: mid_y - 10.5, right: tail_cx + 4.0, bottom: mid_y + 10.5 };
    draw_amber_eq_bars(ctx, strokes, eq_r, p.audio, p.palette);

    // 3. 吹制玻璃双峰主腹内 4 组同行精致暖棕微仪表（完全围绕 mid_y 黄金居中，不挤顶边！）
    let x_start = orb_cx + orb_r + 30.0;
    let x_end = tail_cx - r_tail - 16.0;
    let span = (x_end - x_start).max(230.0);
    let w_cpu = span * 0.24;
    let w_gpu = span * 0.25;
    let w_ssd = span * 0.27;

    let m = p.metrics;
    let mut buf = StackUtf16::<16>::new();
    let row_t = mid_y - 15.0;
    let row_b = mid_y + 3.0;

    // CPU：同行横排 + 下方暖焦糖微笑细弯弧 + 发光圆珠
    let x0 = x_start;
    buf.clear();
    let cpu_col = if m.cpu_temp_c.is_some() {
        buf.push_temp_c(m.cpu_temp_c);
        p.palette.temp_color(m.cpu_temp_c, p.warn_c, p.crit_c)
    } else {
        buf.push_pct(m.cpu_usage_pct);
        p.palette.text_primary
    };
    fonts.draw_str(ctx, &fonts.label_xs, "CPU", D2D_RECT_F { left: x0, top: row_t + 1.0, right: x0 + 24.0, bottom: row_b }, p.palette.text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), D2D_RECT_F { left: x0 + 23.0, top: row_t, right: x0 + w_cpu - 4.0, bottom: row_b }, cpu_col, AlignH::Left);
    draw_amber_smile_arc(ctx, strokes, x0 + 2.0, x0 + w_cpu - 12.0, mid_y + 9.0, m.cpu_usage_pct / 100.0, p.palette);

    // GPU：同行横排 + 下方暖橙丝滑双峰波浪曲线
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
    fonts.draw_str(ctx, &fonts.label_xs, "GPU", D2D_RECT_F { left: x1, top: row_t + 1.0, right: x1 + 24.0, bottom: row_b }, p.palette.text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), D2D_RECT_F { left: x1 + 24.0, top: row_t, right: x1 + w_gpu - 4.0, bottom: row_b }, gpu_col, AlignH::Left);
    draw_amber_gpu_wave(ctx, strokes, D2D_RECT_F { left: x1 + 2.0, top: mid_y + 4.0, right: x1 + w_gpu - 12.0, bottom: mid_y + 14.0 }, m.gpu_temp_c, p.palette);

    // SSD：同行横排 + 下方琥珀散点星尘微图
    let x2 = x1 + w_gpu;
    let ssd_total = m.disk_read_kbps + m.disk_write_kbps;
    buf.clear();
    buf.push_rate_compact(ssd_total);
    fonts.draw_str(ctx, &fonts.label_xs, "SSD", D2D_RECT_F { left: x2, top: row_t + 1.0, right: x2 + 23.0, bottom: row_b }, p.palette.text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), D2D_RECT_F { left: x2 + 23.0, top: row_t, right: x2 + w_ssd - 4.0, bottom: row_b }, p.palette.text_primary, AlignH::Left);
    draw_amber_ssd_dots(ctx, D2D_RECT_F { left: x2 + 2.0, top: mid_y + 5.0, right: x2 + w_ssd - 10.0, bottom: mid_y + 13.0 }, ssd_total, m.pulse_tick, p.palette);
    hits.ssd_rect = D2D_RECT_F { left: x2 - 4.0, top: body.top, right: x2 + w_ssd - 4.0, bottom: body.bottom };

    // NET：左居中 NET + 右侧双行焦糖橘 ↑ / 深琥珀 ↓
    let x3 = x2 + w_ssd;
    fonts.draw_str(ctx, &fonts.label_xs, "NET", D2D_RECT_F { left: x3, top: mid_y - 12.0, right: x3 + 24.0, bottom: mid_y + 12.0 }, p.palette.text_muted, AlignH::Left);
    let mut up_b = StackUtf16::<16>::new();
    up_b.push_u16(0x2191);
    up_b.push_u16(b' ' as u16);
    up_b.push_rate_compact(m.net_up_kbps);
    let mut dn_b = StackUtf16::<16>::new();
    dn_b.push_u16(0x2193);
    dn_b.push_u16(b' ' as u16);
    dn_b.push_rate_compact(m.net_down_kbps);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, up_b.as_slice(), D2D_RECT_F { left: x3 + 22.0, top: mid_y - 14.0, right: x_end + 8.0, bottom: mid_y }, p.palette.text_secondary, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, dn_b.as_slice(), D2D_RECT_F { left: x3 + 22.0, top: mid_y, right: x_end + 8.0, bottom: mid_y + 14.0 }, p.palette.text_primary, AlignH::Left);
    hits.net_rect = D2D_RECT_F { left: x3 - 4.0, top: body.top, right: x_end + 8.0, bottom: body.bottom };
}

fn build_blown_glass_blob(factory: &ID2D1Factory1, l: f32, t: f32, r: f32, b: f32) -> Option<ID2D1PathGeometry> {
    let h = b - t;
    let mid_y = (t + b) * 0.5;
    let waist = (h * 0.14).clamp(5.0, 7.0);
    let neck_x = r - 56.0;
    let main_w = neck_x - l;
    let mx = l + main_w * 0.50;
    let neck_half = 8.5;

    unsafe {
        let geo = factory.CreatePathGeometry().ok()?;
        let sink = geo.Open().ok()?;
        // 从左端圆腹顶峰起笔 -> 柔和收腰 -> 右峰 -> 急收瓶颈 -> 膨大成右端水滴尾泡 -> 对称下轮廓闭环
        sink.BeginFigure(D2D_POINT_2F { x: l + 24.0, y: t }, D2D1_FIGURE_BEGIN_FILLED);
        // 顶边左峰到中腰再到右峰
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: l + main_w * 0.28, y: t },
            point2: D2D_POINT_2F { x: mx - 24.0, y: t + waist },
            point3: D2D_POINT_2F { x: mx, y: t + waist },
        });
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: mx + 24.0, y: t + waist },
            point2: D2D_POINT_2F { x: neck_x - main_w * 0.26, y: t },
            point3: D2D_POINT_2F { x: neck_x - 28.0, y: t },
        });
        // 右峰收束进入晶莹细颈
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: neck_x - 10.0, y: t },
            point2: D2D_POINT_2F { x: neck_x - 8.0, y: mid_y - neck_half },
            point3: D2D_POINT_2F { x: neck_x, y: mid_y - neck_half },
        });
        // 细颈膨大成右端圆润水滴声波尾泡
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: neck_x + 12.0, y: mid_y - neck_half },
            point2: D2D_POINT_2F { x: r - 22.0, y: t + 3.0 },
            point3: D2D_POINT_2F { x: r - 18.0, y: t + 3.0 },
        });
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: r + 2.0, y: t + 3.0 },
            point2: D2D_POINT_2F { x: r + 2.0, y: b - 3.0 },
            point3: D2D_POINT_2F { x: r - 18.0, y: b - 3.0 },
        });
        // 尾泡下缘收束回细颈
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: r - 22.0, y: b - 3.0 },
            point2: D2D_POINT_2F { x: neck_x + 12.0, y: mid_y + neck_half },
            point3: D2D_POINT_2F { x: neck_x, y: mid_y + neck_half },
        });
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: neck_x - 8.0, y: mid_y + neck_half },
            point2: D2D_POINT_2F { x: neck_x - 10.0, y: b },
            point3: D2D_POINT_2F { x: neck_x - 28.0, y: b },
        });
        // 底边右峰经中腰回到左峰
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: neck_x - main_w * 0.26, y: b },
            point2: D2D_POINT_2F { x: mx + 24.0, y: b - waist },
            point3: D2D_POINT_2F { x: mx, y: b - waist },
        });
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: mx - 24.0, y: b - waist },
            point2: D2D_POINT_2F { x: l + main_w * 0.28, y: b },
            point3: D2D_POINT_2F { x: l + 24.0, y: b },
        });
        // 左端饱满半圆玻璃腹闭合
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: l - 4.0, y: b },
            point2: D2D_POINT_2F { x: l - 4.0, y: t },
            point3: D2D_POINT_2F { x: l + 24.0, y: t },
        });
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        sink.Close().ok()?;
        Some(geo.into())
    }
}

fn draw_glass_orb_shell(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, r: f32, shadow: Rgba) {
    unsafe {
        for (ox, oy, a) in [(5.0f32, 7.5f32, 0.06f32), (3.0, 4.5, 0.11), (1.4, 2.2, 0.18), (0.5, 1.0, 0.25)] {
            if let Some(sb) = solid_brush(ctx, shadow.with_alpha(a)) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx + ox, y: cy + oy }, radiusX: r + 0.5, radiusY: r + 0.5 }, &sb);
            }
        }
    }
    draw_caustic_spot(ctx, cx + 2.0, cy + r + 1.5, 9.0, 3.2, Rgba::from_rgb(255, 226, 178, 0.22));
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(255, 250, 242, 0.88)) },
        D2D1_GRADIENT_STOP { position: 0.65, color: d2d_color(Rgba::from_rgb(242, 226, 206, 0.82)) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(206, 172, 138, 0.90)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: D2D_POINT_2F { x: cx, y: cy - r }, endPoint: D2D_POINT_2F { x: cx, y: cy + r } };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &b);
            }
        }
        if let Some(fres) = solid_brush(ctx, Rgba::from_rgb(138, 86, 44, 0.48)) {
            ctx.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r - 1.0, radiusY: r - 1.0 }, &fres, 2.8, None);
        }
        if let Some(hl) = solid_brush(ctx, Rgba::from_rgb(255, 252, 246, 0.92)) {
            ctx.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r - 0.5, radiusY: r - 0.5 }, &hl, 1.1, None);
        }
    }
}

fn draw_amber_inner_bead(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, r: f32, tick: u32) {
    let shift = if tick % 2 == 0 { 0.0 } else { 0.05 };
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(246, 134, 92, 1.0)) },
        D2D1_GRADIENT_STOP { position: 0.55, color: d2d_color(Rgba::from_rgb(198, 72, 42, 0.96)) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(Rgba::from_rgb(122, 34, 18, 0.92)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: D2D_POINT_2F { x: cx, y: cy },
                gradientOriginOffset: D2D_POINT_2F { x: -r * (0.28 + shift), y: -r * 0.28 },
                radiusX: r,
                radiusY: r,
            };
            if let Ok(b) = ctx.CreateRadialGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &b);
            }
        }
        // 外玻璃球顶部冷白高光弯月
        if let Some(sp) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.92)) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx - 3.8, y: cy - 6.8 }, radiusX: 4.2, radiusY: 1.8 }, &sp);
        }
    }
}

fn draw_liquid_specular_arc(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, rx: f32, ry: f32) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(255, 255, 255, 0.78)) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(255, 255, 255, 0.0)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: D2D_POINT_2F { x: cx, y: cy },
                gradientOriginOffset: D2D_POINT_2F::default(),
                radiusX: rx,
                radiusY: ry,
            };
            if let Ok(b) = ctx.CreateRadialGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: rx, radiusY: ry }, &b);
            }
        }
    }
}

fn draw_amber_smile_arc(ctx: &ID2D1DeviceContext, strokes: &SharedStrokes, l: f32, r: f32, y: f32, ratio: f32, pal: &ThemePalette) {
    let w = (r - l).max(20.0);
    let Some(tb) = solid_brush(ctx, pal.track_bg) else { return };
    let mut prev = D2D_POINT_2F { x: l, y: y - 1.5 };
    for i in 1..=12 {
        let u = i as f32 / 12.0;
        let pt = D2D_POINT_2F { x: l + w * u, y: y - 1.5 + (u * PI).sin() * 4.2 };
        unsafe { ctx.DrawLine(prev, pt, &tb, 1.4, &strokes.round); }
        prev = pt;
    }
    let u_dot = ratio.clamp(0.06, 0.96);
    let dx = l + w * u_dot;
    let dy = y - 1.5 + (u_dot * PI).sin() * 4.2;
    if let Some(ab) = solid_brush(ctx, pal.accent) {
        unsafe { ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: dx, y: dy }, radiusX: 2.0, radiusY: 2.0 }, &ab); }
    }
}

fn draw_amber_gpu_wave(ctx: &ID2D1DeviceContext, strokes: &SharedStrokes, rect: D2D_RECT_F, temp_c: Option<f32>, pal: &ThemePalette) {
    let w = (rect.right - rect.left).max(20.0);
    let h = (rect.bottom - rect.top).max(6.0);
    let norm = (0.65 + ((temp_c.unwrap_or(46.0) - 28.0) / 65.0).clamp(0.0, 1.0) * 0.35).clamp(0.65, 1.0);
    const WAVE: [f32; 11] = [0.24, 0.32, 0.66, 0.72, 0.42, 0.26, 0.48, 0.86, 0.96, 0.92, 0.86];
    let n = WAVE.len() - 1;
    if let Some(glow) = solid_brush(ctx, pal.warn.with_alpha(0.24)) {
        let mut prev = D2D_POINT_2F { x: rect.left, y: rect.bottom - h * WAVE[0] * norm + 1.4 };
        for (i, &v) in WAVE.iter().enumerate().skip(1) {
            let pt = D2D_POINT_2F { x: rect.left + w * (i as f32 / n as f32), y: rect.bottom - h * v * norm + 1.4 };
            unsafe { ctx.DrawLine(prev, pt, &glow, 3.0, &strokes.round); }
            prev = pt;
        }
    }
    if let Some(fg) = solid_brush(ctx, pal.warn) {
        let mut prev = D2D_POINT_2F { x: rect.left, y: rect.bottom - h * WAVE[0] * norm };
        for (i, &v) in WAVE.iter().enumerate().skip(1) {
            let pt = D2D_POINT_2F { x: rect.left + w * (i as f32 / n as f32), y: rect.bottom - h * v * norm };
            unsafe { ctx.DrawLine(prev, pt, &fg, 1.5, &strokes.round); }
            prev = pt;
        }
    }
}

fn draw_amber_ssd_dots(ctx: &ID2D1DeviceContext, rect: D2D_RECT_F, kbps: f32, tick: u32, pal: &ThemePalette) {
    let w = (rect.right - rect.left).max(20.0);
    let h = (rect.bottom - rect.top).max(6.0);
    let level = ((kbps.max(0.0) + 12.0).log10() / 4.8).clamp(0.45, 1.0);
    const DOTS: usize = 10;
    for i in 0..DOTS {
        let u = (i as f32 + 0.5) / DOTS as f32;
        let phase = (((i * 7 + tick as usize * 3) % 11) as f32) / 10.0;
        let y = rect.bottom - h * level * phase;
        let rad = if i % 3 == 0 { 1.35 } else { 0.95 };
        if let Some(b) = solid_brush(ctx, pal.accent.with_alpha(0.45 + 0.45 * phase)) {
            unsafe { ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: rect.left + u * w, y }, radiusX: rad, radiusY: rad }, &b); }
        }
    }
}

fn draw_amber_eq_bars(ctx: &ID2D1DeviceContext, strokes: &SharedStrokes, rect: D2D_RECT_F, audio: &AudioSnapshot, pal: &ThemePalette) {
    const BARS: usize = 6;
    const IDLE: [f32; BARS] = [0.44, 0.72, 0.52, 0.36, 0.64, 0.80];
    let step = (rect.right - rect.left) / BARS as f32;
    let h = (rect.bottom - rect.top).max(8.0);
    let bg = solid_brush(ctx, pal.wave_secondary);
    let fg = solid_brush(ctx, pal.wave_primary);
    for i in 0..BARS {
        let x = rect.left + (i as f32 + 0.5) * step;
        if let Some(ref b) = bg { unsafe { ctx.DrawLine(D2D_POINT_2F { x, y: rect.top }, D2D_POINT_2F { x, y: rect.bottom }, b, 1.5, &strokes.round); } }
        let amp = if audio.is_audible { (audio.bands[(i * audio.bands.len()) / BARS] * 0.85 + 0.18).clamp(0.18, 0.96) } else { IDLE[i] };
        if let Some(ref f) = fg { unsafe { ctx.DrawLine(D2D_POINT_2F { x, y: rect.bottom }, D2D_POINT_2F { x, y: rect.bottom - h * amp }, f, 1.5, &strokes.round); } }
    }
}
