// 12. 实验室铝 · 阶梯亚克力（CNC 铝座 C 型抱圆 + 抛光铝橙红穹顶钮 + 阶梯厚亚克力盖 + 凹槽声波盒 + 右下拉舌）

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
use super::lighting_fx::{
    draw_beveled_screw, draw_brushed_metal_sheen, draw_directional_shadow_geo,
    draw_directional_shadow_rr, draw_recessed_cavity,
};
use super::luxury_surface::draw_rounded_bitmap;
use crate::audio::AudioSnapshot;
use crate::core::stack_text::StackUtf16;
use crate::render::layouts::{IslandHitZones, IslandRenderParams};
use crate::render::resources::{d2d_color, solid_brush, SharedStrokes};
use crate::render::text::{AlignH, FontKit};
use crate::theme::palette::{Rgba, ThemePalette};

/// 绘制实验室 CNC 铝底座 + 阶梯透明亚克力盖板 + 左圆钮底座 + 右下独立拉舌耳
pub fn draw_lab_acrylic_shell(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    body: D2D_RECT_F,
    palette: &ThemePalette,
) {
    let h = body.bottom - body.top;
    if h > 68.0 {
        draw_directional_shadow_rr(ctx, body, 14.0, palette.shadow_color, 0.36);
        fill_metal_rr(ctx, body, 14.0);
        draw_brushed_metal_sheen(ctx, body, 0.14);
        let acrylic = D2D_RECT_F { left: body.left + 8.0, top: body.top + 8.0, right: body.right - 8.0, bottom: body.bottom - 8.0 };
        draw_directional_shadow_rr(ctx, acrylic, 10.0, palette.shadow_color, 0.22);
        fill_acrylic_rr(ctx, acrylic, 10.0);
        return;
    }

    let mid_y = (body.top + body.bottom) * 0.5;

    // 1. 右下角独立 CNC 银铝下拉小拉舌（贴合右侧声波盒正下方，自带独立定向右下落影）
    let tab_r = D2D_RECT_F {
        left: body.right - 66.0,
        top: body.bottom - 2.0,
        right: body.right - 34.0,
        bottom: body.bottom + 11.0,
    };
    draw_directional_shadow_rr(ctx, tab_r, 4.0, palette.shadow_color, 0.34);
    fill_metal_rr(ctx, tab_r, 4.0);

    // 2. CNC 银白铝合金主体底座（左端带精确 C 型半圆内切凹湾抱住左圆钮）
    let base_l = body.left + 28.0;
    if let Some(base_geo) = build_cnc_c_cutout_geo(factory, base_l, body.top, body.right, body.bottom) {
        draw_directional_shadow_geo(ctx, &base_geo, palette.shadow_color, 0.38);
        fill_geo_metal(ctx, &base_geo, body.top, body.bottom);
    }
    draw_brushed_metal_sheen(ctx, D2D_RECT_F { left: base_l + 18.0, top: body.top, right: body.right, bottom: body.bottom }, 0.15);

    // 3. 四颗精密微银一字槽螺丝（右端上下对称锁固）
    draw_beveled_screw(ctx, body.right - 72.0, body.top + 3.2, 1.5);
    draw_beveled_screw(ctx, body.right - 72.0, body.bottom - 3.2, 1.5);
    draw_beveled_screw(ctx, body.right - 22.0, body.top + 3.2, 1.5);
    draw_beveled_screw(ctx, body.right - 22.0, body.bottom - 3.2, 1.5);

    // 4. 浮扣在铝底座上的厚透明阶梯亚克力面板（顶左微微抬高阶梯倒角 + 独立落影 + 3px 透明折光壁）
    let ac_l = body.left + 58.0;
    let ac_r = body.right - 6.5;
    if let Some(ac_geo) = build_stepped_acrylic_geo(factory, ac_l, body.top + 2.0, ac_r, body.bottom - 4.0) {
        draw_directional_shadow_geo(ctx, &ac_geo, palette.shadow_color, 0.28);
        fill_geo_acrylic(ctx, &ac_geo, body.top + 2.0, body.bottom - 4.0);
        // 顶部阶梯折面 45° 亚克力折射亮棱 + 底部厚玻璃接触暗线
        let step_x = ac_l + (ac_r - ac_l) * 0.36;
        unsafe {
            if let Some(prism) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.96)) {
                ctx.DrawLine(D2D_POINT_2F { x: ac_l + 6.0, y: body.top + 1.2 }, D2D_POINT_2F { x: step_x, y: body.top + 1.2 }, &prism, 1.3, None);
                ctx.DrawLine(D2D_POINT_2F { x: step_x, y: body.top + 1.2 }, D2D_POINT_2F { x: step_x + 8.0, y: body.top + 5.2 }, &prism, 1.2, None);
            }
            if let Some(ao) = solid_brush(ctx, Rgba::from_rgb(84, 82, 78, 0.36)) {
                ctx.DrawLine(D2D_POINT_2F { x: ac_l + 6.0, y: body.bottom - 3.0 }, D2D_POINT_2F { x: ac_r - 6.0, y: body.bottom - 3.0 }, &ao, 1.1, None);
            }
        }
    }

    // 5. 右端内凹方形玻璃声波盒（物理上暗下亮凹陷立体感）
    let box_r = D2D_RECT_F {
        left: body.right - 76.0,
        top: body.top + 7.5,
        right: body.right - 16.0,
        bottom: body.bottom - 8.5,
    };
    draw_recessed_cavity(
        ctx,
        box_r,
        5.0,
        Rgba::from_rgb(220, 222, 224, 0.90),
        Rgba::from_rgb(246, 247, 248, 0.95),
        Rgba::from_rgb(122, 124, 128, 0.56),
        Rgba::from_rgb(255, 255, 255, 0.95),
    );

    // 6. 左端独立 CNC 抛光银铝环底座（贴合 C 型凹湾，带自身强定向右下影）
    let knob_cx = body.left + 21.0;
    let knob_r = (h * 0.44).clamp(18.0, 21.0);
    draw_knob_shadow_and_ring(ctx, knob_cx, mid_y, knob_r, palette.shadow_color);
}

/// 绘制实验室铝亚克力常驻微仪表条
pub fn draw_lab_acrylic_compact_strip(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    body: D2D_RECT_F,
    p: &IslandRenderParams<'_>,
    hits: &mut IslandHitZones,
) {
    let h = body.bottom - body.top;
    let mid_y = (body.top + body.bottom) * 0.5;

    // 1. 左端炽橙红光学穹顶圆钮（常驻态已由 3D 光追高精渲染，播歌切圆角专辑封面）
    let knob_r = (h * 0.36).clamp(19.0, 26.0);
    let knob_cx = body.left + knob_r + 2.0;
    let core_r = D2D_RECT_F {
        left: knob_cx - knob_r * 0.65,
        top: mid_y - knob_r * 0.65,
        right: knob_cx + knob_r * 0.65,
        bottom: mid_y + knob_r * 0.65,
    };
    if p.audio.is_audible && p.album_cover.is_some() {
        if let Some(bmp) = p.album_cover {
            draw_rounded_bitmap(ctx, bmp, core_r, knob_r * 0.62, p.palette.border_bottom);
        }
    } else if p.pbr_shell.is_none() {
        draw_orange_dome_gem(ctx, knob_cx, mid_y, knob_r * 0.62, p.metrics.pulse_tick);
    }
    hits.play_pause_rect = core_r;

    // 2. 右下角独立拉舌耳内的小箭头（严格对齐 3D 拉舌中心）
    let tab_cx = body.right - 52.0;
    draw_chevron(ctx, strokes, tab_cx, body.bottom + 5.8, 3.4, true, p.palette.text_primary.with_alpha(0.76));
    hits.expand_toggle_rect = D2D_RECT_F { left: body.right - 72.0, top: body.bottom - 2.0, right: body.right - 32.0, bottom: body.bottom + 16.0 };

    // 3. 右端方形凹槽盒内 6 根深石墨圆头声波柱
    let eq_r = D2D_RECT_F {
        left: body.right - 70.0,
        top: mid_y - h * 0.21,
        right: body.right - 26.0,
        bottom: mid_y + h * 0.21,
    };
    draw_lab_eq_bars(ctx, strokes, eq_r, p.audio, p.palette);

    // 4. 亚克力面板内 4 组精密无分隔线微仪表（全部围绕 mid_y 黄金居中）
    let x_start = body.left + knob_r * 1.45 + 42.0;
    let x_end = body.right - 88.0;
    let span = (x_end - x_start).max(240.0);
    let w_cpu = span * 0.25;
    let w_gpu = span * 0.25;
    let w_ssd = span * 0.26;
    let w_net = span - w_cpu - w_gpu - w_ssd;

    let m = p.metrics;
    let mut buf = StackUtf16::<16>::new();
    let lbl_t = mid_y - 19.0;
    let lbl_b = mid_y - 8.5;
    let val_t = mid_y - 8.5;
    let val_b = mid_y + 8.0;

    // CPU：极简浅灰细轨 + 亮钴蓝圆头短条
    let x0 = x_start;
    buf.clear();
    let cpu_col = if m.cpu_temp_c.is_some() {
        buf.push_temp_c(m.cpu_temp_c);
        p.palette.temp_color(m.cpu_temp_c, p.warn_c, p.crit_c)
    } else {
        buf.push_pct(m.cpu_usage_pct);
        p.palette.text_primary
    };
    fonts.draw_str(ctx, &fonts.label_xs, "CPU", D2D_RECT_F { left: x0, top: lbl_t, right: x0 + w_cpu - 6.0, bottom: lbl_b }, p.palette.text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), D2D_RECT_F { left: x0, top: val_t, right: x0 + w_cpu - 6.0, bottom: val_b }, cpu_col, AlignH::Left);
    draw_thin_blue_bar(ctx, strokes, x0, mid_y + 14.5, w_cpu - 18.0, m.cpu_usage_pct / 100.0, p.palette);

    // GPU：14 颗暖橘红渐隐圆点刻度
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
    fonts.draw_str(ctx, &fonts.label_xs, "GPU", D2D_RECT_F { left: x1, top: lbl_t, right: x1 + w_gpu - 6.0, bottom: lbl_b }, p.palette.text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), D2D_RECT_F { left: x1, top: val_t, right: x1 + w_gpu - 6.0, bottom: val_b }, gpu_col, AlignH::Left);
    draw_gpu_dot_meter(ctx, x1, mid_y + 14.5, w_gpu - 16.0, m.gpu_temp_c, p.palette);

    // SSD：16 根细条码刻度线（左实黑，右浅灰）
    let x2 = x1 + w_gpu;
    let ssd_total = m.disk_read_kbps + m.disk_write_kbps;
    buf.clear();
    buf.push_rate_compact(ssd_total);
    fonts.draw_str(ctx, &fonts.label_xs, "SSD", D2D_RECT_F { left: x2, top: lbl_t, right: x2 + w_ssd - 6.0, bottom: lbl_b }, p.palette.text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), D2D_RECT_F { left: x2, top: val_t, right: x2 + w_ssd - 6.0, bottom: val_b }, p.palette.text_primary, AlignH::Left);
    draw_ssd_barcode(ctx, x2, mid_y + 11.5, mid_y + 17.5, w_ssd - 16.0, ssd_total, p.palette);
    hits.ssd_rect = D2D_RECT_F { left: x2 - 4.0, top: body.top, right: x2 + w_ssd - 4.0, bottom: body.bottom };

    // NET：亮钴蓝 ↑上行 + 墨黑 ↓下行
    let x3 = x2 + w_ssd;
    let net_r = x3 + w_net + 2.0;
    fonts.draw_str(ctx, &fonts.label_xs, "NET", D2D_RECT_F { left: x3, top: lbl_t, right: net_r, bottom: lbl_b }, p.palette.text_muted, AlignH::Left);
    let mut up_b = StackUtf16::<16>::new();
    up_b.push_u16(0x2191);
    up_b.push_u16(b' ' as u16);
    up_b.push_rate_compact(m.net_up_kbps);
    let mut dn_b = StackUtf16::<16>::new();
    dn_b.push_u16(0x2193);
    dn_b.push_u16(b' ' as u16);
    dn_b.push_rate_compact(m.net_down_kbps);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, up_b.as_slice(), D2D_RECT_F { left: x3, top: mid_y - 7.0, right: net_r, bottom: mid_y + 6.0 }, p.palette.text_secondary, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, dn_b.as_slice(), D2D_RECT_F { left: x3, top: mid_y + 5.5, right: net_r, bottom: mid_y + 18.0 }, p.palette.text_primary, AlignH::Left);
    hits.net_rect = D2D_RECT_F { left: x3 - 4.0, top: body.top, right: x_end + 4.0, bottom: body.bottom };
}

fn build_cnc_c_cutout_geo(factory: &ID2D1Factory1, l: f32, t: f32, r: f32, b: f32) -> Option<ID2D1PathGeometry> {
    let mid_y = (t + b) * 0.5;
    unsafe {
        let geo = factory.CreatePathGeometry().ok()?;
        let sink = geo.Open().ok()?;
        sink.BeginFigure(D2D_POINT_2F { x: l + 5.0, y: t }, D2D1_FIGURE_BEGIN_FILLED);
        sink.AddLine(D2D_POINT_2F { x: r - 5.0, y: t });
        sink.AddLine(D2D_POINT_2F { x: r, y: t + 5.0 });
        sink.AddLine(D2D_POINT_2F { x: r, y: b - 5.0 });
        sink.AddLine(D2D_POINT_2F { x: r - 5.0, y: b });
        sink.AddLine(D2D_POINT_2F { x: l + 5.0, y: b });
        sink.AddLine(D2D_POINT_2F { x: l, y: b - 5.0 });
        // 左侧平滑内切 C 型凹湾（完美环抱左端圆钮）
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: l + 22.0, y: b - 6.0 },
            point2: D2D_POINT_2F { x: l + 22.0, y: t + 6.0 },
            point3: D2D_POINT_2F { x: l, y: t + 5.0 },
        });
        let _ = mid_y;
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        sink.Close().ok()?;
        Some(geo.into())
    }
}

fn build_stepped_acrylic_geo(factory: &ID2D1Factory1, l: f32, t: f32, r: f32, b: f32) -> Option<ID2D1PathGeometry> {
    let step_x = l + (r - l) * 0.36;
    unsafe {
        let geo = factory.CreatePathGeometry().ok()?;
        let sink = geo.Open().ok()?;
        sink.BeginFigure(D2D_POINT_2F { x: l + 4.0, y: t - 2.0 }, D2D1_FIGURE_BEGIN_FILLED);
        sink.AddLine(D2D_POINT_2F { x: step_x, y: t - 2.0 });
        sink.AddLine(D2D_POINT_2F { x: step_x + 8.0, y: t + 2.2 });
        sink.AddLine(D2D_POINT_2F { x: r - 4.0, y: t + 2.2 });
        sink.AddLine(D2D_POINT_2F { x: r, y: t + 6.2 });
        sink.AddLine(D2D_POINT_2F { x: r, y: b - 4.0 });
        sink.AddLine(D2D_POINT_2F { x: r - 4.0, y: b });
        sink.AddLine(D2D_POINT_2F { x: l + 4.0, y: b });
        sink.AddLine(D2D_POINT_2F { x: l, y: b - 4.0 });
        sink.AddLine(D2D_POINT_2F { x: l, y: t + 2.0 });
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        sink.Close().ok()?;
        Some(geo.into())
    }
}

fn fill_geo_metal(ctx: &ID2D1DeviceContext, geo: &ID2D1PathGeometry, top: f32, bot: f32) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(242, 241, 238, 0.99)) },
        D2D1_GRADIENT_STOP { position: 0.45, color: d2d_color(Rgba::from_rgb(222, 222, 218, 0.99)) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(Rgba::from_rgb(184, 183, 179, 0.99)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: D2D_POINT_2F { x: 0.0, y: top }, endPoint: D2D_POINT_2F { x: 0.0, y: bot } };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) { ctx.FillGeometry(geo, &b, None); }
        }
        if let Some(hl) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.92)) { ctx.DrawGeometry(geo, &hl, 1.8, None); }
        if let Some(bd) = solid_brush(ctx, Rgba::from_rgb(122, 120, 116, 0.85)) { ctx.DrawGeometry(geo, &bd, 0.9, None); }
    }
}

fn fill_geo_acrylic(ctx: &ID2D1DeviceContext, geo: &ID2D1PathGeometry, top: f32, bot: f32) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(252, 252, 251, 0.84)) },
        D2D1_GRADIENT_STOP { position: 0.45, color: d2d_color(Rgba::from_rgb(244, 244, 242, 0.80)) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(Rgba::from_rgb(232, 233, 231, 0.88)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: D2D_POINT_2F { x: 0.0, y: top }, endPoint: D2D_POINT_2F { x: 0.0, y: bot } };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) { ctx.FillGeometry(geo, &b, None); }
        }
        // 厚透明亚克力折光白边 + 外细玻璃棱
        if let Some(thick) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.92)) { ctx.DrawGeometry(geo, &thick, 2.8, None); }
        if let Some(edge) = solid_brush(ctx, Rgba::from_rgb(148, 148, 146, 0.65)) { ctx.DrawGeometry(geo, &edge, 0.9, None); }
    }
}

fn fill_metal_rr(ctx: &ID2D1DeviceContext, rect: D2D_RECT_F, r: f32) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(240, 240, 236, 0.99)) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(186, 185, 180, 0.99)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: D2D_POINT_2F { x: rect.left, y: rect.top }, endPoint: D2D_POINT_2F { x: rect.left, y: rect.bottom } };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) { ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: r, radiusY: r }, &b); }
        }
        if let Some(bd) = solid_brush(ctx, Rgba::from_rgb(122, 120, 116, 0.85)) {
            ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: r, radiusY: r }, &bd, 0.9, None);
        }
    }
}

fn fill_acrylic_rr(ctx: &ID2D1DeviceContext, rect: D2D_RECT_F, r: f32) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(252, 252, 251, 0.86)) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(234, 235, 233, 0.90)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: D2D_POINT_2F { x: rect.left, y: rect.top }, endPoint: D2D_POINT_2F { x: rect.left, y: rect.bottom } };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) { ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: r, radiusY: r }, &b); }
        }
        if let Some(hl) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.94)) {
            ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: r, radiusY: r }, &hl, 2.0, None);
        }
    }
}

fn draw_knob_shadow_and_ring(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, r: f32, shadow_rgb: Rgba) {
    unsafe {
        for (ox, oy, a) in [(5.5f32, 8.5f32, 0.06f32), (3.4, 5.2, 0.11), (1.8, 2.8, 0.18), (0.6, 1.2, 0.28)] {
            if let Some(sb) = solid_brush(ctx, shadow_rgb.with_alpha(a)) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx + ox, y: cy + oy }, radiusX: r + 0.6, radiusY: r + 0.6 }, &sb);
            }
        }
        let ring = [
            D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(252, 252, 250, 1.0)) },
            D2D1_GRADIENT_STOP { position: 0.45, color: d2d_color(Rgba::from_rgb(212, 212, 208, 1.0)) },
            D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(Rgba::from_rgb(138, 138, 134, 1.0)) },
        ];
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &ring, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: D2D_POINT_2F { x: cx - r, y: cy - r }, endPoint: D2D_POINT_2F { x: cx + r, y: cy + r } };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &b);
            }
        }
        if let Some(well) = solid_brush(ctx, Rgba::from_rgb(92, 62, 52, 0.90)) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r * 0.72, radiusY: r * 0.72 }, &well);
        }
    }
}

fn draw_orange_dome_gem(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, r: f32, tick: u32) {
    let pulse = if tick % 2 == 0 { 0.0 } else { 0.05 };
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(255, 168, 92, 1.0)) },
        D2D1_GRADIENT_STOP { position: 0.48, color: d2d_color(Rgba::from_rgb(242, 74, 30, 1.0)) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(Rgba::from_rgb(142, 22, 8, 1.0)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: D2D_POINT_2F { x: cx, y: cy },
                gradientOriginOffset: D2D_POINT_2F { x: -r * (0.28 + pulse), y: -r * 0.30 },
                radiusX: r,
                radiusY: r,
            };
            if let Ok(b) = ctx.CreateRadialGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &b);
            }
        }
        // 左上镜面亮弧光
        if let Some(sp) = solid_brush(ctx, Rgba::from_rgb(255, 246, 236, 0.88)) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx - r * 0.32, y: cy - r * 0.34 }, radiusX: r * 0.30, radiusY: r * 0.22 }, &sp);
        }
    }
}

fn draw_thin_blue_bar(ctx: &ID2D1DeviceContext, strokes: &SharedStrokes, left: f32, y: f32, w: f32, ratio: f32, pal: &ThemePalette) {
    let span = w.max(20.0);
    unsafe {
        if let Some(bg) = solid_brush(ctx, pal.track_bg) {
            ctx.DrawLine(D2D_POINT_2F { x: left, y }, D2D_POINT_2F { x: left + span, y }, &bg, 1.4, &strokes.round);
        }
        if let Some(fg) = solid_brush(ctx, pal.accent) {
            ctx.DrawLine(D2D_POINT_2F { x: left, y }, D2D_POINT_2F { x: left + (span * ratio.clamp(0.08, 1.0)).max(5.0), y }, &fg, 2.0, &strokes.round);
        }
    }
}

fn draw_gpu_dot_meter(ctx: &ID2D1DeviceContext, left: f32, y: f32, w: f32, temp_c: Option<f32>, pal: &ThemePalette) {
    const DOTS: usize = 14;
    let step = w.max(24.0) / DOTS as f32;
    let norm = ((temp_c.unwrap_or(46.0) - 28.0) / 65.0).clamp(0.25, 1.0);
    let lit = ((norm * DOTS as f32).round() as usize).clamp(4, DOTS);
    for i in 0..DOTS {
        let x = left + (i as f32 + 0.5) * step;
        let col = if i < lit { pal.warn.with_alpha(0.95) } else { pal.warn.with_alpha(0.28) };
        let r = if i < lit { 1.35 } else { 1.0 };
        if let Some(b) = solid_brush(ctx, col) {
            unsafe { ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x, y }, radiusX: r, radiusY: r }, &b); }
        }
    }
}

fn draw_ssd_barcode(ctx: &ID2D1DeviceContext, left: f32, top: f32, bot: f32, w: f32, kbps: f32, pal: &ThemePalette) {
    const LINES: usize = 16;
    let step = w.max(24.0) / LINES as f32;
    let level = ((kbps.max(0.0) + 12.0).log10() / 4.8).clamp(0.32, 1.0);
    let lit = ((level * LINES as f32).round() as usize).clamp(5, LINES);
    for i in 0..LINES {
        let x = left + (i as f32 + 0.5) * step;
        let col = if i < lit { pal.text_primary.with_alpha(0.86) } else { pal.text_muted.with_alpha(0.32) };
        if let Some(b) = solid_brush(ctx, col) {
            unsafe { ctx.DrawLine(D2D_POINT_2F { x, y: top }, D2D_POINT_2F { x, y: bot }, &b, 1.0, None); }
        }
    }
}

fn draw_lab_eq_bars(ctx: &ID2D1DeviceContext, strokes: &SharedStrokes, rect: D2D_RECT_F, audio: &AudioSnapshot, pal: &ThemePalette) {
    const BARS: usize = 6;
    const IDLE: [f32; BARS] = [0.36, 0.58, 0.72, 0.44, 0.62, 0.80];
    let step = (rect.right - rect.left) / BARS as f32;
    let h = (rect.bottom - rect.top).max(10.0);
    let bg = solid_brush(ctx, pal.wave_secondary);
    let fg = solid_brush(ctx, pal.wave_primary);
    for i in 0..BARS {
        let x = rect.left + (i as f32 + 0.5) * step;
        if let Some(ref b) = bg { unsafe { ctx.DrawLine(D2D_POINT_2F { x, y: rect.top }, D2D_POINT_2F { x, y: rect.bottom }, b, 2.2, &strokes.round); } }
        let amp = if audio.is_audible { (audio.bands[(i * audio.bands.len()) / BARS] * 0.85 + 0.18).clamp(0.18, 0.96) } else { IDLE[i] };
        if let Some(ref f) = fg { unsafe { ctx.DrawLine(D2D_POINT_2F { x, y: rect.bottom }, D2D_POINT_2F { x, y: rect.bottom - h * amp }, f, 2.2, &strokes.round); } }
    }
}
