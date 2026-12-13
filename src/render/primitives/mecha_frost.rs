// 11. 白瓷机甲 · 冰晶分体外壳几何引擎（四体分离斜切冰透装甲 + 独立圆盾 + 斜切声波舱 + 底部悬浮展开耳）

use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED, D2D1_GRADIENT_STOP, D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1Factory1, ID2D1PathGeometry, ID2D1RenderTarget, D2D1_ELLIPSE,
    D2D1_EXTEND_MODE_CLAMP, D2D1_GAMMA_2_2, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
};

use crate::render::resources::{d2d_color, solid_brush};
use crate::theme::palette::{Rgba, ThemePalette};

/// 绘制白瓷冰晶机甲外壳（极薄态四体分离斜切装甲；展开/通知态一体式双凹槽冰晶大舱）
pub fn draw_mecha_frost_shell(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    body: D2D_RECT_F,
    palette: &ThemePalette,
) {
    let h = body.bottom - body.top;
    if h > 68.0 {
        let mx = (body.left + body.right) * 0.5;
        let bevel = 16.0;
        let pts = [
            D2D_POINT_2F { x: body.left + bevel, y: body.top },
            D2D_POINT_2F { x: mx - 48.0, y: body.top },
            D2D_POINT_2F { x: mx - 38.0, y: body.top + 4.0 },
            D2D_POINT_2F { x: mx + 38.0, y: body.top + 4.0 },
            D2D_POINT_2F { x: mx + 48.0, y: body.top },
            D2D_POINT_2F { x: body.right - bevel, y: body.top },
            D2D_POINT_2F { x: body.right, y: body.top + bevel },
            D2D_POINT_2F { x: body.right, y: body.bottom - bevel },
            D2D_POINT_2F { x: body.right - bevel, y: body.bottom },
            D2D_POINT_2F { x: body.left + bevel, y: body.bottom },
            D2D_POINT_2F { x: body.left, y: body.bottom - bevel },
            D2D_POINT_2F { x: body.left, y: body.top + bevel },
        ];
        draw_frost_polygon(ctx, factory, &pts, body.top, body.bottom, 3.0, palette);
        return;
    }

    let mid_y = (body.top + body.bottom) * 0.5;
    let mx = (body.left + body.right) * 0.5;

    // 1. 左端独立冰晶圆盾舱（与主舱保持清晰通透 11px 悬浮间距）
    let shield_cx = body.left + 17.5;
    let shield_r = (h * 0.405).clamp(16.5, 19.0);
    draw_frost_circle_pod(ctx, shield_cx, mid_y, shield_r, palette);

    // 2. 中央斜切双凹槽白瓷机甲主舱
    let mid_l = body.left + 53.5;
    let mid_r = body.right - 56.0;
    let main_pts = [
        D2D_POINT_2F { x: mid_l + 13.0, y: body.top },
        D2D_POINT_2F { x: mx - 35.0, y: body.top },
        D2D_POINT_2F { x: mx - 27.0, y: body.top + 3.2 },
        D2D_POINT_2F { x: mx + 27.0, y: body.top + 3.2 },
        D2D_POINT_2F { x: mx + 35.0, y: body.top },
        D2D_POINT_2F { x: mid_r + 5.0, y: body.top },
        D2D_POINT_2F { x: mid_r - 2.0, y: body.top + 10.5 },
        D2D_POINT_2F { x: mid_r - 2.0, y: body.bottom - 11.5 },
        D2D_POINT_2F { x: mid_r - 13.0, y: body.bottom },
        D2D_POINT_2F { x: mx + 34.0, y: body.bottom },
        D2D_POINT_2F { x: mx + 26.0, y: body.bottom - 3.2 },
        D2D_POINT_2F { x: mx - 26.0, y: body.bottom - 3.2 },
        D2D_POINT_2F { x: mx - 34.0, y: body.bottom },
        D2D_POINT_2F { x: mid_l - 2.5, y: body.bottom },
        D2D_POINT_2F { x: mid_l + 4.5, y: body.bottom - 9.0 },
        D2D_POINT_2F { x: mid_l + 4.5, y: body.top + 10.0 },
    ];
    draw_frost_polygon(ctx, factory, &main_pts, body.top, body.bottom, 3.0, palette);

    // 3. 右端独立斜切平行四边形冰晶声波舱
    let wl = body.right - 45.5;
    let wr = body.right - 2.0;
    let wing_pts = [
        D2D_POINT_2F { x: wl + 11.0, y: body.top },
        D2D_POINT_2F { x: wr - 2.0, y: body.top },
        D2D_POINT_2F { x: wr, y: body.top + 2.5 },
        D2D_POINT_2F { x: wr, y: body.bottom - 11.5 },
        D2D_POINT_2F { x: wr - 11.0, y: body.bottom },
        D2D_POINT_2F { x: wl + 1.5, y: body.bottom },
        D2D_POINT_2F { x: wl, y: body.bottom - 2.5 },
        D2D_POINT_2F { x: wl, y: body.top + 11.5 },
    ];
    draw_frost_polygon(ctx, factory, &wing_pts, body.top, body.bottom, 3.0, palette);

    // 4. 底边正中央独立悬浮小巧倒梯形展开耳片（精准对齐底边中央凹槽下方）
    let tab_top = body.bottom + 2.2;
    let tab_bot = body.bottom + 12.8;
    let tab_pts = [
        D2D_POINT_2F { x: mx - 16.0, y: tab_top },
        D2D_POINT_2F { x: mx + 16.0, y: tab_top },
        D2D_POINT_2F { x: mx + 12.5, y: tab_bot },
        D2D_POINT_2F { x: mx - 12.5, y: tab_bot },
    ];
    draw_frost_polygon(ctx, factory, &tab_pts, tab_top, tab_bot, 1.8, palette);
}

fn draw_frost_polygon(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    pts: &[D2D_POINT_2F],
    y_top: f32,
    y_bot: f32,
    ice_width: f32,
    palette: &ThemePalette,
) {
    // 贴合异形多边形轮廓的三层冷灰柔影
    for (dy, alpha) in [(4.5f32, 0.055f32), (2.6, 0.085), (1.3, 0.115)] {
        let mut shifted = [D2D_POINT_2F::default(); 16];
        let n = pts.len().min(shifted.len());
        for i in 0..n {
            shifted[i] = D2D_POINT_2F { x: pts[i].x, y: pts[i].y + dy };
        }
        if let Some(geo) = build_polygon_geo(factory, &shifted[..n]) {
            if let Some(sb) = solid_brush(ctx, palette.shadow_color.with_alpha(alpha)) {
                unsafe { ctx.FillGeometry(&geo, &sb, None); }
            }
        }
    }

    let Some(geo) = build_polygon_geo(factory, pts) else { return };
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(252, 254, 255, 0.95)) },
        D2D1_GRADIENT_STOP { position: 0.52, color: d2d_color(Rgba::from_rgb(243, 247, 252, 0.93)) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(Rgba::from_rgb(228, 236, 246, 0.96)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: 0.0, y: y_top },
                endPoint: D2D_POINT_2F { x: 0.0, y: y_bot },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillGeometry(&geo, &b, None);
            }
        }
        if let Some(ice_thick) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.88)) {
            ctx.DrawGeometry(&geo, &ice_thick, ice_width, None);
        }
        if let Some(steel_out) = solid_brush(ctx, Rgba::from_rgb(142, 156, 174, 0.88)) {
            ctx.DrawGeometry(&geo, &steel_out, 1.0, None);
        }
    }
}

fn draw_frost_circle_pod(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, r: f32, palette: &ThemePalette) {
    unsafe {
        for (dy, alpha) in [(4.2f32, 0.06f32), (2.2, 0.09), (1.0, 0.12)] {
            if let Some(sb) = solid_brush(ctx, palette.shadow_color.with_alpha(alpha)) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy + dy }, radiusX: r + 0.5, radiusY: r + 0.5 }, &sb);
            }
        }
    }
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(254, 255, 255, 0.97)) },
        D2D1_GRADIENT_STOP { position: 0.65, color: d2d_color(Rgba::from_rgb(238, 244, 251, 0.95)) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(214, 224, 238, 0.97)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: cx, y: cy - r },
                endPoint: D2D_POINT_2F { x: cx, y: cy + r },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &b);
            }
        }
        if let Some(ice_ring) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.92)) {
            ctx.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r - 1.4, radiusY: r - 1.4 }, &ice_ring, 2.4, None);
        }
        if let Some(inner_rim) = solid_brush(ctx, Rgba::from_rgb(168, 180, 196, 0.55)) {
            ctx.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r - 3.4, radiusY: r - 3.4 }, &inner_rim, 0.8, None);
        }
        if let Some(outer_rim) = solid_brush(ctx, Rgba::from_rgb(142, 156, 174, 0.86)) {
            ctx.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &outer_rim, 1.0, None);
        }
    }
}

fn build_polygon_geo(factory: &ID2D1Factory1, pts: &[D2D_POINT_2F]) -> Option<ID2D1PathGeometry> {
    if pts.len() < 3 {
        return None;
    }
    unsafe {
        let geo = factory.CreatePathGeometry().ok()?;
        let sink = geo.Open().ok()?;
        sink.BeginFigure(pts[0], D2D1_FIGURE_BEGIN_FILLED);
        for &p in &pts[1..] {
            sink.AddLine(p);
        }
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        sink.Close().ok()?;
        Some(geo.into())
    }
}
