// 高奢光学玻璃材质原语：多层指数衰减柔和立体投影、垂直渐变玻璃、氛围光渗透、
// 菲涅尔光学高光边框与零离屏层开销的真圆角专辑封面裁剪绘制。

use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_GRADIENT_STOP, D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{
    ID2D1Bitmap, ID2D1DeviceContext, ID2D1RenderTarget, D2D1_BITMAP_BRUSH_PROPERTIES,
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BRUSH_PROPERTIES, D2D1_EXTEND_MODE_CLAMP,
    D2D1_GAMMA_2_2, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES,
    D2D1_ROUNDED_RECT,
};

use crate::render::resources::{d2d_color, solid_brush};
use crate::theme::palette::{Rgba, ThemePalette};

/// 绘制高奢灵动岛完整外壳（多层柔投影 + 垂直光学渐变玻璃 + 氛围光渗透 + 菲涅尔高光环）
pub fn draw_luxury_island_shell(
    ctx: &ID2D1DeviceContext,
    body: D2D_RECT_F,
    radius: f32,
    palette: &ThemePalette,
    ambient_glow: Option<Rgba>,
) {
    draw_soft_elevation_shadow(ctx, body, radius, palette.shadow_color, palette.shadow_strength);
    draw_vertical_glass_body(ctx, body, radius, palette.bg_top, palette.bg_bottom);

    if let Some(glow) = ambient_glow {
        draw_ambient_bleed(ctx, body, radius, glow);
    }

    draw_top_specular_sheen(ctx, body, radius, palette.top_sheen);
    draw_fresnel_border(ctx, body, radius, palette.border_top, palette.border_bottom);
}

/// 6 层指数衰减柔和立体投影（近距接触阴影 + 向下扩散环境阴影，营造真实悬浮深度）
fn draw_soft_elevation_shadow(
    ctx: &ID2D1DeviceContext,
    body: D2D_RECT_F,
    radius: f32,
    shadow_rgb: Rgba,
    strength: f32,
) {
    // 8 层细密高斯衰减柔和投影（在纯白网页与深色 IDE 背景上皆丝滑雾化、无阶梯环感）
    const LAYERS: [(f32, f32, f32, f32); 8] = [
        (13.0, 8.5, 10.0, 0.025),
        (10.5, 7.0, 8.2, 0.038),
        (8.2, 5.6, 6.5, 0.055),
        (6.2, 4.4, 5.0, 0.075),
        (4.4, 3.2, 3.6, 0.100),
        (2.8, 2.2, 2.4, 0.130),
        (1.5, 1.3, 1.3, 0.165),
        (0.5, 0.6, 0.6, 0.200),
    ];

    unsafe {
        for (spread_x, off_y, spread_y, weight) in LAYERS {
            let alpha = (strength * weight).clamp(0.0, 0.45);
            let Some(brush) = solid_brush(ctx, shadow_rgb.with_alpha(alpha)) else {
                continue;
            };
            let r = D2D_RECT_F {
                left: body.left - spread_x,
                top: body.top + off_y - spread_y * 0.45,
                right: body.right + spread_x,
                bottom: body.bottom + off_y + spread_y,
            };
            let rr = D2D1_ROUNDED_RECT {
                rect: r,
                radiusX: radius + spread_x * 0.55,
                radiusY: radius + spread_y * 0.55,
            };
            ctx.FillRoundedRectangle(&rr, &brush);
        }
    }
}

/// 垂直线性渐变光学玻璃主体
fn draw_vertical_glass_body(
    ctx: &ID2D1DeviceContext,
    body: D2D_RECT_F,
    radius: f32,
    top_col: Rgba,
    bot_col: Rgba,
) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(top_col) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(bot_col) },
    ];
    unsafe {
        let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(
            ctx,
            &stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        ) else {
            return;
        };
        let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: D2D_POINT_2F { x: body.left, y: body.top },
            endPoint: D2D_POINT_2F { x: body.left, y: body.bottom },
        };
        if let Ok(brush) = ctx.CreateLinearGradientBrush(&props, None, &col) {
            let rr = D2D1_ROUNDED_RECT { rect: body, radiusX: radius, radiusY: radius };
            ctx.FillRoundedRectangle(&rr, &brush);
        }
    }
}

/// 左侧柔和环境氛围光渗透（专辑主色 / 微信翡翠绿 / 系统晴空蓝，克制柔美绝不刺眼）
fn draw_ambient_bleed(ctx: &ID2D1DeviceContext, body: D2D_RECT_F, radius: f32, color: Rgba) {
    let w = (body.right - body.left).max(40.0);
    let h = (body.bottom - body.top).max(20.0);
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(color.with_alpha(0.24)) },
        D2D1_GRADIENT_STOP { position: 0.45, color: d2d_color(color.with_alpha(0.08)) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(color.with_alpha(0.0)) },
    ];
    unsafe {
        let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(
            ctx,
            &stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        ) else {
            return;
        };
        let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
            center: D2D_POINT_2F { x: body.left + (h * 0.7).min(56.0), y: body.top + h * 0.45 },
            gradientOriginOffset: D2D_POINT_2F::default(),
            radiusX: (w * 0.48).max(120.0),
            radiusY: (h * 1.15).max(48.0),
        };
        if let Ok(brush) = ctx.CreateRadialGradientBrush(&props, None, &col) {
            let rr = D2D1_ROUNDED_RECT { rect: body, radiusX: radius, radiusY: radius };
            ctx.FillRoundedRectangle(&rr, &brush);
        }
    }
}

/// 顶部极细光泽切面（还原光学玻璃/抛光黑瓷的弧面漫反射）
fn draw_top_specular_sheen(ctx: &ID2D1DeviceContext, body: D2D_RECT_F, radius: f32, sheen: Rgba) {
    if sheen.a <= 0.01 {
        return;
    }
    let inset = radius.min((body.right - body.left) * 0.30);
    let x1 = body.left + inset;
    let x2 = body.right - inset;
    if x2 <= x1 + 4.0 {
        return;
    }
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(sheen.with_alpha(0.0)) },
        D2D1_GRADIENT_STOP { position: 0.25, color: d2d_color(sheen) },
        D2D1_GRADIENT_STOP { position: 0.75, color: d2d_color(sheen) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(sheen.with_alpha(0.0)) },
    ];
    unsafe {
        let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(
            ctx,
            &stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        ) else {
            return;
        };
        let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: D2D_POINT_2F { x: x1, y: body.top + 1.0 },
            endPoint: D2D_POINT_2F { x: x2, y: body.top + 1.0 },
        };
        if let Ok(brush) = ctx.CreateLinearGradientBrush(&props, None, &col) {
            ctx.DrawLine(
                D2D_POINT_2F { x: x1, y: body.top + 1.0 },
                D2D_POINT_2F { x: x2, y: body.top + 1.0 },
                &brush,
                1.0,
                None,
            );
        }
    }
}

/// 上亮下沉的 1 DIP 菲涅尔光学高光外环
fn draw_fresnel_border(
    ctx: &ID2D1DeviceContext,
    body: D2D_RECT_F,
    radius: f32,
    top_col: Rgba,
    bot_col: Rgba,
) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(top_col) },
        D2D1_GRADIENT_STOP { position: 0.45, color: d2d_color(top_col.lerp(bot_col, 0.55)) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(bot_col) },
    ];
    let inset = D2D_RECT_F {
        left: body.left + 0.5,
        top: body.top + 0.5,
        right: body.right - 0.5,
        bottom: body.bottom - 0.5,
    };
    unsafe {
        let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(
            ctx,
            &stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        ) else {
            return;
        };
        let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: D2D_POINT_2F { x: inset.left, y: inset.top },
            endPoint: D2D_POINT_2F { x: inset.left, y: inset.bottom },
        };
        if let Ok(brush) = ctx.CreateLinearGradientBrush(&props, None, &col) {
            let rr = D2D1_ROUNDED_RECT {
                rect: inset,
                radiusX: (radius - 0.5).max(2.0),
                radiusY: (radius - 0.5).max(2.0),
            };
            ctx.DrawRoundedRectangle(&rr, &brush, 1.0, None);
        }
    }
}

/// 零离屏层开销绘制真圆角抗锯齿位图（用于 SMTC 专辑封套，附带 0.75 DIP 精致光学边）
pub fn draw_rounded_bitmap(
    ctx: &ID2D1DeviceContext,
    bmp: &ID2D1Bitmap,
    rect: D2D_RECT_F,
    radius: f32,
    border: Rgba,
) {
    let dw = (rect.right - rect.left).max(1.0);
    let dh = (rect.bottom - rect.top).max(1.0);
    unsafe {
        let size = bmp.GetSize();
        if size.width <= 0.0 || size.height <= 0.0 {
            return;
        }
        // 等比裁切铺满（object-fit: cover），防止长方形封面被拉伸变形
        let scale = (dw / size.width).max(dh / size.height);
        let off_x = rect.left + (dw - size.width * scale) * 0.5;
        let off_y = rect.top + (dh - size.height * scale) * 0.5;

        let bmp_props = D2D1_BITMAP_BRUSH_PROPERTIES {
            extendModeX: D2D1_EXTEND_MODE_CLAMP,
            extendModeY: D2D1_EXTEND_MODE_CLAMP,
            interpolationMode: D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
        };
        let brush_props = D2D1_BRUSH_PROPERTIES {
            opacity: 1.0,
            transform: Matrix3x2 {
                M11: scale,
                M12: 0.0,
                M21: 0.0,
                M22: scale,
                M31: off_x,
                M32: off_y,
            },
        };
        if let Ok(brush) = ID2D1RenderTarget::CreateBitmapBrush(
            ctx,
            bmp,
            Some(&bmp_props),
            Some(&brush_props),
        ) {
            let rr = D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius };
            ctx.FillRoundedRectangle(&rr, &brush);
        }
        if let Some(bd) = solid_brush(ctx, border) {
            let rr = D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius };
            ctx.DrawRoundedRectangle(&rr, &bd, 0.75, None);
        }
    }
}

/// 展开控制台内部精雕子卡片（如 CPU / GPU / RAM 三联读数卡）
pub fn draw_subcard(ctx: &ID2D1DeviceContext, rect: D2D_RECT_F, radius: f32, palette: &ThemePalette) {
    let rr = D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius };
    unsafe {
        if let Some(bg) = solid_brush(ctx, palette.subcard_bg) {
            ctx.FillRoundedRectangle(&rr, &bg);
        }
        if let Some(bd) = solid_brush(ctx, palette.subcard_border) {
            ctx.DrawRoundedRectangle(&rr, &bd, 0.85, None);
        }
    }
}
