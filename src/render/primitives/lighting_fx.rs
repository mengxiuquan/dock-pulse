// 统一物理级拟物光影与定向阴影引擎（左上 130° 主光源模型：接触闭塞影 + 定向长落影 + 玻璃焦散 + 内凹槽 + 拟物螺丝）

use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_GRADIENT_STOP, D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1Geometry, ID2D1RenderTarget, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP,
    D2D1_GAMMA_2_2, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES,
    D2D1_ROUNDED_RECT,
};

use crate::render::resources::{d2d_color, solid_brush};
use crate::theme::palette::Rgba;

/// 物理级双段定向圆角投影：近处深实接触闭塞影 (AO) + 向右下延伸的柔和长落影
pub fn draw_directional_shadow_rr(
    ctx: &ID2D1DeviceContext,
    rect: D2D_RECT_F,
    radius: f32,
    rgb: Rgba,
    strength: f32,
) {
    // 6 层定向右下偏移落影（先宽后窄、先淡后深，贴合左上光源物理规律）
    const CAST: [(f32, f32, f32, f32); 6] = [
        (7.5, 11.5, 8.5, 0.040),
        (5.5, 8.8, 6.2, 0.065),
        (3.8, 6.2, 4.4, 0.095),
        (2.4, 4.0, 2.8, 0.135),
        (1.3, 2.2, 1.5, 0.195),
        (0.5, 1.0, 0.5, 0.285), // 紧贴边缘的深实接触闭塞影
    ];
    unsafe {
        for (ox, oy, spread, w) in CAST {
            if let Some(b) = solid_brush(ctx, rgb.with_alpha((strength * w).clamp(0.0, 0.48))) {
                let r = D2D_RECT_F {
                    left: rect.left + ox - spread * 0.65,
                    top: rect.top + oy - spread * 0.45,
                    right: rect.right + ox + spread * 0.85,
                    bottom: rect.bottom + oy + spread * 0.85,
                };
                ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: r, radiusX: radius + spread * 0.45, radiusY: radius + spread * 0.45 },
                    &b,
                );
            }
        }
    }
}

/// 任意贝塞尔 / 异形 Geometry 的物理级定向右下阴影（通过矩阵平移实现零额外几何体分配）
pub fn draw_directional_shadow_geo(
    ctx: &ID2D1DeviceContext,
    geo: &ID2D1Geometry,
    rgb: Rgba,
    strength: f32,
) {
    const CAST: [(f32, f32, f32); 6] = [
        (6.8, 10.5, 0.042),
        (5.0, 7.8, 0.068),
        (3.4, 5.4, 0.098),
        (2.2, 3.5, 0.140),
        (1.2, 2.0, 0.200),
        (0.4, 0.9, 0.275),
    ];
    let mut prev = Matrix3x2::default();
    unsafe {
        ctx.GetTransform(&mut prev);
        for (ox, oy, w) in CAST {
            let mut m = prev;
            m.M31 += ox;
            m.M32 += oy;
            ctx.SetTransform(&m);
            if let Some(b) = solid_brush(ctx, rgb.with_alpha((strength * w).clamp(0.0, 0.45))) {
                ctx.FillGeometry(geo, &b, None);
            }
        }
        ctx.SetTransform(&prev);
    }
}

/// 拟物玻璃底部聚焦折射焦散光斑（叠加在落影内部，呈现真实厚水晶/吹制玻璃的透光魔法）
pub fn draw_caustic_spot(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, rx: f32, ry: f32, tint: Rgba) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(tint) },
        D2D1_GRADIENT_STOP { position: 0.45, color: d2d_color(tint.with_alpha(tint.a * 0.45)) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(tint.with_alpha(0.0)) },
    ];
    unsafe {
        let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) else { return };
        let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
            center: D2D_POINT_2F { x: cx, y: cy },
            gradientOriginOffset: D2D_POINT_2F::default(),
            radiusX: rx.max(4.0),
            radiusY: ry.max(3.0),
        };
        if let Ok(b) = ctx.CreateRadialGradientBrush(&props, None, &col) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: rx, radiusY: ry }, &b);
        }
    }
}

/// 物理内凹槽（Inset Cavity：顶部深内阴影 + 底部受光亮倒角，营造真实机械下陷窗口）
pub fn draw_recessed_cavity(
    ctx: &ID2D1DeviceContext,
    rect: D2D_RECT_F,
    radius: f32,
    top_fill: Rgba,
    bot_fill: Rgba,
    dark_rim: Rgba,
    light_rim: Rgba,
) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(top_fill) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(bot_fill) },
    ];
    unsafe {
        // 外圈底部亮反光倒角（偏移 +0.8y 模拟凹槽底壁接光）
        if let Some(lb) = solid_brush(ctx, light_rim) {
            let bot_hl = D2D_RECT_F { left: rect.left, top: rect.top + 0.9, right: rect.right, bottom: rect.bottom + 0.9 };
            ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: bot_hl, radiusX: radius, radiusY: radius }, &lb, 1.1, None);
        }
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: rect.left, y: rect.top },
                endPoint: D2D_POINT_2F { x: rect.left, y: rect.bottom },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius }, &b);
            }
        }
        // 内壁顶部深沉内阴影线
        let inset_shadow = D2D_RECT_F { left: rect.left + 0.6, top: rect.top + 0.6, right: rect.right - 0.6, bottom: rect.bottom - 0.6 };
        if let Some(db) = solid_brush(ctx, dark_rim) {
            ctx.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: inset_shadow, radiusX: (radius - 0.6).max(1.0), radiusY: (radius - 0.6).max(1.0) },
                &db,
                1.2,
                None,
            );
        }
        // 顶部一条向内柔暗顶棚投影
        let inner_top = D2D_RECT_F { left: rect.left + 2.0, top: rect.top + 1.0, right: rect.right - 2.0, bottom: (rect.top + 4.0).min(rect.bottom) };
        if let Some(tb) = solid_brush(ctx, Rgba::from_rgb(0, 0, 0, 0.22)) {
            ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: inner_top, radiusX: 1.5, radiusY: 1.5 }, &tb);
        }
    }
}

/// 拟物金属一字槽精密螺丝（含凹孔上阴影 + 下高光 + 金属头渐变 + 一字细槽）
pub fn draw_beveled_screw(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, r: f32) {
    unsafe {
        // 凹孔边缘下亮反光与上暗影
        if let Some(hl) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.85)) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx + 0.3, y: cy + 0.45 }, radiusX: r + 0.8, radiusY: r + 0.8 }, &hl);
        }
        if let Some(well) = solid_brush(ctx, Rgba::from_rgb(84, 88, 94, 0.72)) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx - 0.2, y: cy - 0.25 }, radiusX: r + 0.65, radiusY: r + 0.65 }, &well);
        }
        // 螺钉帽斜向金属光泽
        let stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(246, 248, 250, 1.0)) },
            D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(148, 152, 158, 1.0)) },
        ];
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: cx - r, y: cy - r },
                endPoint: D2D_POINT_2F { x: cx + r, y: cy + r },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &b);
            }
        }
        // 拟物凹陷斜一字槽
        if let Some(slot) = solid_brush(ctx, Rgba::from_rgb(66, 70, 76, 0.86)) {
            ctx.DrawLine(
                D2D_POINT_2F { x: cx - r * 0.65, y: cy - r * 0.45 },
                D2D_POINT_2F { x: cx + r * 0.65, y: cy + r * 0.45 },
                &slot,
                0.75,
                None,
            );
        }
    }
}

/// 在金属面板上叠加极细微横向拉丝反光丝纹
pub fn draw_brushed_metal_sheen(ctx: &ID2D1DeviceContext, rect: D2D_RECT_F, alpha: f32) {
    let Some(b) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, alpha)) else { return };
    let mut y = rect.top + 3.0;
    let mut idx = 0usize;
    while y < rect.bottom - 3.0 {
        if idx % 2 == 0 {
            unsafe {
                ctx.DrawLine(
                    D2D_POINT_2F { x: rect.left + 8.0, y },
                    D2D_POINT_2F { x: rect.right - 8.0, y },
                    &b,
                    0.5,
                    None,
                );
            }
        }
        y += 2.2;
        idx += 1;
    }
}
