// 4 款暗黑工业/未来实体器物外壳引擎（Direct2D 1.1 纯矢量硬件光栅）
// 1. 黑钛机甲 (MechaAmber)  2. 液态分体水银 (LiquidSplit)
// 3. 赛博真空灯管 (VacuumTube) 4. 翡翠多面水晶 (EmeraldCrystal)

use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_BEZIER_SEGMENT, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED, D2D1_GRADIENT_STOP,
    D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1Factory1, ID2D1RenderTarget, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP,
    D2D1_GAMMA_2_2, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES,
    D2D1_ROUNDED_RECT,
};

use super::mini_gauges::draw_micro_screw;
use crate::render::resources::{d2d_color, solid_brush};
use crate::theme::palette::{Rgba, ThemePalette};

/// 1. 黑钛机甲 · 琥珀仪表外壳（八角斜切钛装甲 + 琥珀背光晕 + 内凹黑屏 + 四角六角微螺钉）
pub fn draw_mecha_amber_shell(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    body: D2D_RECT_F,
    palette: &ThemePalette,
) {
    let w = body.right - body.left;
    let h = body.bottom - body.top;
    let is_compact = h <= 64.0;
    let bevel = if is_compact { 16.0 } else { 18.0 };

    // 1. 上下温暖琥珀背光外晕 + 柔和投影
    draw_radial_aura(ctx, (body.left + body.right) * 0.5, body.top + h * 0.5, w * 0.48, h * 0.85, Rgba::from_rgb(248, 174, 78, 0.24));
    draw_soft_shadow(ctx, body, 12.0, palette.shadow_color, 0.46);

    // 2. 八角斜切黑钛合金外装甲轮廓
    let pts = [
        D2D_POINT_2F { x: body.left + bevel, y: body.top },
        D2D_POINT_2F { x: body.right - bevel, y: body.top },
        D2D_POINT_2F { x: body.right, y: body.top + h * 0.36 },
        D2D_POINT_2F { x: body.right, y: body.bottom - h * 0.36 },
        D2D_POINT_2F { x: body.right - bevel, y: body.bottom },
        D2D_POINT_2F { x: body.left + bevel, y: body.bottom },
        D2D_POINT_2F { x: body.left, y: body.bottom - h * 0.36 },
        D2D_POINT_2F { x: body.left, y: body.top + h * 0.36 },
    ];
    fill_polygon_gradient(ctx, factory, &pts, body.top, body.bottom, Rgba::from_rgb(66, 68, 74, 0.98), Rgba::from_rgb(22, 23, 27, 0.99), Rgba::from_rgb(162, 152, 138, 0.48));

    // 3. 中央内凹深邃黑玻璃仪表屏
    let screen = D2D_RECT_F {
        left: body.left + if is_compact { 54.0 } else { 10.0 },
        top: body.top + 5.0,
        right: body.right - if is_compact { 78.0 } else { 10.0 },
        bottom: body.bottom - 5.0,
    };
    if screen.right > screen.left + 20.0 {
        let rr = D2D1_ROUNDED_RECT { rect: screen, radiusX: 6.0, radiusY: 6.0 };
        unsafe {
            if let Some(bg) = solid_brush(ctx, Rgba::from_rgb(10, 11, 13, 0.96)) {
                ctx.FillRoundedRectangle(&rr, &bg);
            }
            if let Some(bd) = solid_brush(ctx, Rgba::from_rgb(242, 184, 102, 0.28)) {
                ctx.DrawRoundedRectangle(&rr, &bd, 0.9, None);
            }
        }
    }

    // 4. 顶部与底部中央琥珀受光灯刃线
    let lx1 = body.left + w * 0.24;
    let lx2 = body.right - w * 0.24;
    if let Some(amb) = solid_brush(ctx, Rgba::from_rgb(255, 206, 128, 0.58)) {
        unsafe {
            ctx.DrawLine(D2D_POINT_2F { x: lx1, y: body.top + 0.8 }, D2D_POINT_2F { x: lx2, y: body.top + 0.8 }, &amb, 1.2, None);
            ctx.DrawLine(D2D_POINT_2F { x: lx1, y: body.bottom - 0.8 }, D2D_POINT_2F { x: lx2, y: body.bottom - 0.8 }, &amb, 1.0, None);
        }
    }

    // 5. 四颗精致黄铜微螺钉
    let sx_l = if is_compact { body.left + 46.0 } else { body.left + 16.0 };
    let sx_r = if is_compact { body.right - 70.0 } else { body.right - 16.0 };
    let brass = Rgba::from_rgb(212, 172, 104, 0.92);
    draw_micro_screw(ctx, sx_l, body.top + 8.0, 1.8, brass, false);
    draw_micro_screw(ctx, sx_l, body.bottom - 8.0, 1.8, brass, false);
    draw_micro_screw(ctx, sx_r, body.top + 8.0, 1.8, brass, false);
    draw_micro_screw(ctx, sx_r, body.bottom - 8.0, 1.8, brass, false);
}

/// 2. 液态水银 · 悬浮分体外壳（极薄态真三体分离有机收腰玻璃舱 + 冰蓝连桥；展开态液态融合大舱）
pub fn draw_liquid_split_shell(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    body: D2D_RECT_F,
    palette: &ThemePalette,
) {
    let h = body.bottom - body.top;
    let mid_y = (body.top + body.bottom) * 0.5;
    if h > 68.0 {
        // 展开态或通知态：融合为一整块烟熏液态水银大面板 + 冰蓝微光边
        draw_radial_aura(ctx, (body.left + body.right) * 0.5, mid_y, (body.right - body.left) * 0.52, h * 0.62, Rgba::from_rgb(92, 178, 255, 0.16));
        draw_soft_shadow(ctx, body, 22.0, palette.shadow_color, 0.44);
        fill_rounded_gradient(ctx, body, 22.0, palette.bg_top, palette.bg_bottom, palette.border_top);
        return;
    }

    // 极薄常驻态：真·三体分离液态悬浮结构（左圆球 + 中间收腰流体有机主舱 + 右圆角声波舱）
    let left_d = h - 4.0;
    let right_w = 78.0;
    let gap = 10.0;

    let left_r = D2D_RECT_F { left: body.left, top: mid_y - left_d * 0.5, right: body.left + left_d, bottom: mid_y + left_d * 0.5 };
    let right_r = D2D_RECT_F { left: body.right - right_w, top: body.top + 2.0, right: body.right, bottom: body.bottom - 2.0 };
    let mid_r = D2D_RECT_F { left: left_r.right + gap, top: body.top, right: right_r.left - gap, bottom: body.bottom };

    // 柔和冰蓝整体漂浮光晕
    draw_radial_aura(ctx, (body.left + body.right) * 0.5, mid_y, (body.right - body.left) * 0.50, h * 0.92, Rgba::from_rgb(96, 186, 255, 0.18));

    // 两条极细冰蓝能量连接光桥
    if let Some(bridge) = solid_brush(ctx, Rgba::from_rgb(138, 214, 255, 0.72)) {
        unsafe {
            ctx.DrawLine(D2D_POINT_2F { x: left_r.right - 1.0, y: mid_y }, D2D_POINT_2F { x: mid_r.left + 1.0, y: mid_y }, &bridge, 1.4, None);
            ctx.DrawLine(D2D_POINT_2F { x: mid_r.right - 1.0, y: mid_y }, D2D_POINT_2F { x: right_r.left + 1.0, y: mid_y }, &bridge, 1.4, None);
        }
    }

    // 左独立圆球 + 右独立圆角声波舱
    fill_rounded_gradient(ctx, left_r, left_d * 0.5, palette.bg_top, palette.bg_bottom, palette.border_top);
    fill_rounded_gradient(ctx, right_r, (right_r.bottom - right_r.top) * 0.48, palette.bg_top, palette.bg_bottom, palette.border_top);

    // 中央有机微收腰液态水银主舱（贝塞尔平滑收腰）
    let waist = 3.2;
    let r = (mid_r.bottom - mid_r.top) * 0.5;
    let mx = (mid_r.left + mid_r.right) * 0.5;
    if let Ok(geo) = unsafe { factory.CreatePathGeometry() } {
        if let Ok(sink) = unsafe { geo.Open() } {
            unsafe {
                sink.BeginFigure(D2D_POINT_2F { x: mid_r.left + r, y: mid_r.top }, D2D1_FIGURE_BEGIN_FILLED);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: D2D_POINT_2F { x: mx - 40.0, y: mid_r.top + waist },
                    point2: D2D_POINT_2F { x: mx + 40.0, y: mid_r.top + waist },
                    point3: D2D_POINT_2F { x: mid_r.right - r, y: mid_r.top },
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: D2D_POINT_2F { x: mid_r.right + 2.0, y: mid_r.top },
                    point2: D2D_POINT_2F { x: mid_r.right + 2.0, y: mid_r.bottom },
                    point3: D2D_POINT_2F { x: mid_r.right - r, y: mid_r.bottom },
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: D2D_POINT_2F { x: mx + 40.0, y: mid_r.bottom - waist },
                    point2: D2D_POINT_2F { x: mx - 40.0, y: mid_r.bottom - waist },
                    point3: D2D_POINT_2F { x: mid_r.left + r, y: mid_r.bottom },
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: D2D_POINT_2F { x: mid_r.left - 2.0, y: mid_r.bottom },
                    point2: D2D_POINT_2F { x: mid_r.left - 2.0, y: mid_r.top },
                    point3: D2D_POINT_2F { x: mid_r.left + r, y: mid_r.top },
                });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                if sink.Close().is_ok() {
                    fill_geo_gradient(ctx, &geo, mid_r.top, mid_r.bottom, palette.bg_top, palette.bg_bottom, palette.border_top);
                }
            }
        }
    }
}

/// 3. 赛博玻璃 · 真空灯管外壳（橘紫双色漫反射外辉 + 圆柱玻璃高光管 + 左右滚花金属旋钮端盖）
pub fn draw_vacuum_tube_shell(ctx: &ID2D1DeviceContext, body: D2D_RECT_F, palette: &ThemePalette) {
    let w = body.right - body.left;
    let h = body.bottom - body.top;
    let mid_y = (body.top + body.bottom) * 0.5;
    let is_compact = h <= 64.0;
    let cap_w = if is_compact { 18.0 } else { 14.0 };

    // 1. 左暖橘红 + 右魅惑紫红双色环境外晕
    draw_radial_aura(ctx, body.left + w * 0.22, mid_y, w * 0.34, h * 0.90, Rgba::from_rgb(255, 112, 46, 0.24));
    draw_radial_aura(ctx, body.right - w * 0.22, mid_y, w * 0.34, h * 0.90, Rgba::from_rgb(176, 62, 255, 0.22));
    draw_soft_shadow(ctx, body, 10.0, palette.shadow_color, 0.44);

    // 2. 中央圆柱玻璃真空管
    let tube = D2D_RECT_F {
        left: body.left + cap_w - 3.0,
        top: body.top + 2.0,
        right: body.right - cap_w + 3.0,
        bottom: body.bottom - 2.0,
    };
    fill_rounded_gradient(ctx, tube, 8.0, palette.bg_top, palette.bg_bottom, palette.border_top);

    // 圆柱玻璃顶部高锐度镜面反光带 + 底部折射亮线
    let sheen = D2D_RECT_F { left: tube.left + 6.0, top: tube.top + 2.2, right: tube.right - 6.0, bottom: tube.top + 6.5 };
    unsafe {
        if let Some(sb) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.22)) {
            ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: sheen, radiusX: 2.0, radiusY: 2.0 }, &sb);
        }
        if let Some(rb) = solid_brush(ctx, Rgba::from_rgb(212, 232, 255, 0.26)) {
            ctx.DrawLine(
                D2D_POINT_2F { x: tube.left + 8.0, y: tube.bottom - 2.5 },
                D2D_POINT_2F { x: tube.right - 8.0, y: tube.bottom - 2.5 },
                &rb,
                1.0,
                None,
            );
        }
    }

    // 3. 左右两端滚花金属旋钮端盖
    draw_knurled_cap(ctx, D2D_RECT_F { left: body.left, top: body.top, right: body.left + cap_w, bottom: body.bottom });
    draw_knurled_cap(ctx, D2D_RECT_F { left: body.right - cap_w, top: body.top, right: body.right, bottom: body.bottom });
}

fn draw_knurled_cap(ctx: &ID2D1DeviceContext, rect: D2D_RECT_F) {
    fill_rounded_gradient(ctx, rect, 4.0, Rgba::from_rgb(96, 100, 108, 0.98), Rgba::from_rgb(26, 28, 32, 0.99), Rgba::from_rgb(168, 174, 184, 0.55));
    // 横向滚花精密密齿纹理
    if let Some(tooth) = solid_brush(ctx, Rgba::from_rgb(12, 14, 16, 0.52)) {
        let mut y = rect.top + 4.0;
        while y < rect.bottom - 3.0 {
            unsafe {
                ctx.DrawLine(
                    D2D_POINT_2F { x: rect.left + 2.0, y },
                    D2D_POINT_2F { x: rect.right - 2.0, y },
                    &tooth,
                    0.85,
                    None,
                );
            }
            y += 2.6;
        }
    }
}

/// 4. 翡翠棱镜 · 黑曜水晶外壳（多边形切面外轮廓 + 半透明翠绿三角形反光切面 + 翡翠晶边）
pub fn draw_emerald_crystal_shell(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    body: D2D_RECT_F,
    palette: &ThemePalette,
) {
    let w = body.right - body.left;
    let h = body.bottom - body.top;
    let cut_x = if h <= 64.0 { 22.0 } else { 18.0 };

    draw_radial_aura(ctx, (body.left + body.right) * 0.5, body.top + h * 0.5, w * 0.48, h * 0.78, Rgba::from_rgb(56, 206, 158, 0.16));
    let tight_shadow = D2D_RECT_F { left: body.left + 14.0, top: body.top + 4.0, right: body.right - 14.0, bottom: body.bottom - 2.0 };
    draw_soft_shadow(ctx, tight_shadow, 10.0, palette.shadow_color, 0.36);

    let pts = [
        D2D_POINT_2F { x: body.left + cut_x, y: body.top },
        D2D_POINT_2F { x: body.left + w * 0.52, y: body.top + if h <= 64.0 { 2.5 } else { 0.0 } },
        D2D_POINT_2F { x: body.right - cut_x, y: body.top },
        D2D_POINT_2F { x: body.right, y: body.top + h * 0.28 },
        D2D_POINT_2F { x: body.right - cut_x * 0.45, y: body.bottom },
        D2D_POINT_2F { x: body.left + cut_x * 0.45, y: body.bottom },
        D2D_POINT_2F { x: body.left, y: body.bottom - h * 0.28 },
    ];
    fill_polygon_gradient(ctx, factory, &pts, body.top, body.bottom, palette.bg_top, palette.bg_bottom, palette.border_top);

    // 顶角与底角多面水晶三角折射反光片
    let facet_l = [pts[0], D2D_POINT_2F { x: body.left + cut_x * 1.9, y: body.top + h * 0.34 }, pts[6]];
    let facet_r = [pts[2], pts[3], D2D_POINT_2F { x: body.right - cut_x * 1.8, y: body.top + h * 0.36 }];
    let facet_col = Rgba::from_rgb(138, 250, 212, 0.14);
    fill_polygon_solid(ctx, factory, &facet_l, facet_col, Rgba::from_rgb(186, 255, 232, 0.34));
    fill_polygon_solid(ctx, factory, &facet_r, facet_col, Rgba::from_rgb(186, 255, 232, 0.34));
}

pub fn draw_soft_shadow(ctx: &ID2D1DeviceContext, body: D2D_RECT_F, radius: f32, rgb: Rgba, strength: f32) {
    const LAYERS: [(f32, f32, f32, f32); 6] = [
        (12.0, 8.0, 9.5, 0.035),
        (9.0, 6.2, 7.2, 0.055),
        (6.4, 4.6, 5.2, 0.082),
        (4.2, 3.0, 3.4, 0.115),
        (2.2, 1.8, 1.8, 0.155),
        (0.6, 0.7, 0.7, 0.200),
    ];
    unsafe {
        for (sx, oy, sy, w) in LAYERS {
            if let Some(b) = solid_brush(ctx, rgb.with_alpha((strength * w).clamp(0.0, 0.42))) {
                let r = D2D_RECT_F {
                    left: body.left - sx,
                    top: body.top + oy - sy * 0.45,
                    right: body.right + sx,
                    bottom: body.bottom + oy + sy,
                };
                ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: r, radiusX: radius + sx * 0.5, radiusY: radius + sy * 0.5 },
                    &b,
                );
            }
        }
    }
}

pub fn draw_radial_aura(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, rx: f32, ry: f32, color: Rgba) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(color) },
        D2D1_GRADIENT_STOP { position: 0.55, color: d2d_color(color.with_alpha(color.a * 0.32)) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(color.with_alpha(0.0)) },
    ];
    unsafe {
        let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) else { return };
        let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
            center: D2D_POINT_2F { x: cx, y: cy },
            gradientOriginOffset: D2D_POINT_2F::default(),
            radiusX: rx.max(10.0),
            radiusY: ry.max(10.0),
        };
        if let Ok(brush) = ctx.CreateRadialGradientBrush(&props, None, &col) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: rx, radiusY: ry }, &brush);
        }
    }
}

pub fn fill_rounded_gradient(ctx: &ID2D1DeviceContext, rect: D2D_RECT_F, radius: f32, top_c: Rgba, bot_c: Rgba, border_c: Rgba) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(top_c) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(bot_c) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: rect.left, y: rect.top },
                endPoint: D2D_POINT_2F { x: rect.left, y: rect.bottom },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius }, &b);
            }
        }
        if let Some(bd) = solid_brush(ctx, border_c) {
            let inset = D2D_RECT_F { left: rect.left + 0.5, top: rect.top + 0.5, right: rect.right - 0.5, bottom: rect.bottom - 0.5 };
            ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: inset, radiusX: (radius - 0.5).max(1.0), radiusY: (radius - 0.5).max(1.0) }, &bd, 1.1, None);
        }
    }
}

fn fill_polygon_gradient(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    pts: &[D2D_POINT_2F],
    y_top: f32,
    y_bot: f32,
    top_c: Rgba,
    bot_c: Rgba,
    border_c: Rgba,
) {
    let Ok(geo) = (unsafe { factory.CreatePathGeometry() }) else { return };
    let Ok(sink) = (unsafe { geo.Open() }) else { return };
    unsafe {
        sink.BeginFigure(pts[0], D2D1_FIGURE_BEGIN_FILLED);
        for &p in &pts[1..] { sink.AddLine(p); }
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        if sink.Close().is_ok() {
            fill_geo_gradient(ctx, &geo, y_top, y_bot, top_c, bot_c, border_c);
        }
    }
}

fn fill_polygon_solid(ctx: &ID2D1DeviceContext, factory: &ID2D1Factory1, pts: &[D2D_POINT_2F], fill: Rgba, border: Rgba) {
    let Ok(geo) = (unsafe { factory.CreatePathGeometry() }) else { return };
    let Ok(sink) = (unsafe { geo.Open() }) else { return };
    unsafe {
        sink.BeginFigure(pts[0], D2D1_FIGURE_BEGIN_FILLED);
        for &p in &pts[1..] { sink.AddLine(p); }
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        if sink.Close().is_ok() {
            if let Some(fb) = solid_brush(ctx, fill) { ctx.FillGeometry(&geo, &fb, None); }
            if let Some(bd) = solid_brush(ctx, border) { ctx.DrawGeometry(&geo, &bd, 0.75, None); }
        }
    }
}

fn fill_geo_gradient(
    ctx: &ID2D1DeviceContext,
    geo: &windows::Win32::Graphics::Direct2D::ID2D1PathGeometry,
    y_top: f32,
    y_bot: f32,
    top_c: Rgba,
    bot_c: Rgba,
    border_c: Rgba,
) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(top_c) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(bot_c) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: 0.0, y: y_top },
                endPoint: D2D_POINT_2F { x: 0.0, y: y_bot },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillGeometry(geo, &b, None);
            }
        }
        if let Some(bd) = solid_brush(ctx, border_c) {
            ctx.DrawGeometry(geo, &bd, 1.15, None);
        }
    }
}
