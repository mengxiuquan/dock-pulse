// 欧式典藏胡桃木 × 复古黄铜双嵌边渲染原语（劳斯莱斯仪表盘 / 瑞士古董木质座钟工艺）
// 1. 内嵌轻量微距欧式深胡桃木实木纹理，通过 WIC 一次性解码缓存为 Direct2D 位图；
// 2. 叠加法国传统手擦虫胶清漆压暗层，兼顾真木天然年轮肌理与暖象牙数字极高可读性；
// 3. 绘制双层锻造复古黄铜嵌线（外层立体受光黄铜框 + 内缩 3.2 DIP 欧式细金丝 + 展开态四角黄铜微铆钉）。

use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT, D2D_POINT_2F, D2D_RECT_F,
    D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1Bitmap, ID2D1DeviceContext, ID2D1RenderTarget, D2D1_BITMAP_BRUSH_PROPERTIES,
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BITMAP_PROPERTIES, D2D1_BRUSH_PROPERTIES,
    D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP, D2D1_GAMMA_2_2, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;

use crate::core::wic_decode;
use crate::render::resources::{d2d_color, solid_brush};
use crate::theme::palette::{Rgba, ThemePalette};

/// 编译期内嵌超轻高清欧洲深胡桃木实木纹理（零外部资源文件，绿色单文件可携带）
const WALNUT_GRAIN_JPG: &[u8] = include_bytes!("../../../res/walnut_grain.jpg");

/// 启动或显卡设备重置时解码一次胡桃木纹理为 Direct2D 硬件位图
pub fn decode_walnut_bitmap(ctx: &ID2D1DeviceContext) -> Option<ID2D1Bitmap> {
    let img = wic_decode::decode_from_memory(WALNUT_GRAIN_JPG)?;
    let props = D2D1_BITMAP_PROPERTIES {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
    };
    let size = D2D_SIZE_U { width: img.width, height: img.height };
    unsafe {
        ID2D1RenderTarget::CreateBitmap(
            ctx,
            size,
            Some(img.bgra.as_ptr() as *const _),
            img.width * 4,
            &props,
        )
        .ok()
    }
}

/// 绘制欧式典藏胡桃木实木壳体（柔投影 + 真胡桃木纹 + 法国清漆层 + 柔和氛围光 + 双层黄铜嵌线）
pub fn draw_walnut_shell(
    ctx: &ID2D1DeviceContext,
    body: D2D_RECT_F,
    radius: f32,
    wood_bmp: Option<&ID2D1Bitmap>,
    palette: &ThemePalette,
    ambient_glow: Option<Rgba>,
) {
    draw_warm_wood_shadow(ctx, body, radius, palette.shadow_color, palette.shadow_strength);

    // 1. 铺设真实欧式胡桃木实木底纹（若位图不可用则安全退回深焙胡桃渐变色）
    if let Some(bmp) = wood_bmp {
        draw_wood_texture_fill(ctx, bmp, body, radius);
    } else if let Some(fb) = solid_brush(ctx, palette.bg_top) {
        let rr = D2D1_ROUNDED_RECT { rect: body, radiusX: radius, radiusY: radius };
        unsafe { ctx.FillRoundedRectangle(&rr, &fb); }
    }

    // 2. 法国传统手擦虫胶清漆压暗与温润光照渐变（保留清晰木纹又确保暖象牙读数极高对比度）
    draw_french_polish_glaze(ctx, body, radius);

    // 3. 可选极克制环境色渗透（仅微信通知祖母绿或专辑封面暖晕，绝不掩盖木纹高级感）
    if let Some(glow) = ambient_glow {
        draw_subtle_wood_glow(ctx, body, radius, glow);
    }

    // 4. 欧式双层拉丝黄铜嵌边（外层立体受光黄铜框 + 内缩细金丝 + 展开态四角黄铜微铆钉）
    draw_double_brass_inlay(ctx, body, radius, palette);
}

fn draw_warm_wood_shadow(
    ctx: &ID2D1DeviceContext,
    body: D2D_RECT_F,
    radius: f32,
    shadow_rgb: Rgba,
    strength: f32,
) {
    const LAYERS: [(f32, f32, f32, f32); 8] = [
        (13.0, 8.5, 10.0, 0.026),
        (10.5, 7.0, 8.2, 0.040),
        (8.2, 5.6, 6.5, 0.056),
        (6.2, 4.4, 5.0, 0.078),
        (4.4, 3.2, 3.6, 0.104),
        (2.8, 2.2, 2.4, 0.135),
        (1.5, 1.3, 1.3, 0.170),
        (0.5, 0.6, 0.6, 0.210),
    ];
    unsafe {
        for (sx, oy, sy, w) in LAYERS {
            let a = (strength * w).clamp(0.0, 0.45);
            let Some(b) = solid_brush(ctx, shadow_rgb.with_alpha(a)) else { continue };
            let r = D2D_RECT_F {
                left: body.left - sx,
                top: body.top + oy - sy * 0.45,
                right: body.right + sx,
                bottom: body.bottom + oy + sy,
            };
            let rr = D2D1_ROUNDED_RECT { rect: r, radiusX: radius + sx * 0.55, radiusY: radius + sy * 0.55 };
            ctx.FillRoundedRectangle(&rr, &b);
        }
    }
}

fn draw_wood_texture_fill(ctx: &ID2D1DeviceContext, bmp: &ID2D1Bitmap, body: D2D_RECT_F, radius: f32) {
    let dw = (body.right - body.left).max(1.0);
    let dh = (body.bottom - body.top).max(1.0);
    unsafe {
        let size = bmp.GetSize();
        if size.width <= 0.0 || size.height <= 0.0 {
            return;
        }
        // 等比裁切覆盖，确保横向自然胡桃木年轮绝不拉伸扭曲
        let scale = (dw / size.width).max(dh / size.height);
        let off_x = body.left + (dw - size.width * scale) * 0.5;
        let off_y = body.top + (dh - size.height * scale) * 0.5;
        let bmp_props = D2D1_BITMAP_BRUSH_PROPERTIES {
            extendModeX: D2D1_EXTEND_MODE_CLAMP,
            extendModeY: D2D1_EXTEND_MODE_CLAMP,
            interpolationMode: D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
        };
        let brush_props = D2D1_BRUSH_PROPERTIES {
            opacity: 1.0,
            transform: Matrix3x2 { M11: scale, M12: 0.0, M21: 0.0, M22: scale, M31: off_x, M32: off_y },
        };
        if let Ok(brush) = ID2D1RenderTarget::CreateBitmapBrush(ctx, bmp, Some(&bmp_props), Some(&brush_props)) {
            let rr = D2D1_ROUNDED_RECT { rect: body, radiusX: radius, radiusY: radius };
            ctx.FillRoundedRectangle(&rr, &brush);
        }
    }
}

fn draw_french_polish_glaze(ctx: &ID2D1DeviceContext, body: D2D_RECT_F, radius: f32) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(38, 22, 12, 0.34)) },
        D2D1_GRADIENT_STOP { position: 0.45, color: d2d_color(Rgba::from_rgb(20, 12, 7, 0.48)) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(10, 6, 3, 0.64)) },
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

fn draw_subtle_wood_glow(ctx: &ID2D1DeviceContext, body: D2D_RECT_F, radius: f32, color: Rgba) {
    let w = (body.right - body.left).max(40.0);
    let h = (body.bottom - body.top).max(20.0);
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(color.with_alpha(0.20)) },
        D2D1_GRADIENT_STOP { position: 0.5, color: d2d_color(color.with_alpha(0.06)) },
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
            radiusX: (w * 0.44).max(110.0),
            radiusY: (h * 1.1).max(44.0),
        };
        if let Ok(brush) = ctx.CreateRadialGradientBrush(&props, None, &col) {
            let rr = D2D1_ROUNDED_RECT { rect: body, radiusX: radius, radiusY: radius };
            ctx.FillRoundedRectangle(&rr, &brush);
        }
    }
}

/// 欧式家具/古董座钟双层拉丝复古黄铜嵌线（外层受光立体黄铜边框 + 内缩欧式细金丝）
fn draw_double_brass_inlay(
    ctx: &ID2D1DeviceContext,
    body: D2D_RECT_F,
    radius: f32,
    palette: &ThemePalette,
) {
    let outer = D2D_RECT_F {
        left: body.left + 0.65,
        top: body.top + 0.65,
        right: body.right - 0.65,
        bottom: body.bottom - 0.65,
    };
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(palette.border_top) },
        D2D1_GRADIENT_STOP { position: 0.42, color: d2d_color(Rgba::from_rgb(198, 152, 82, 0.58)) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(palette.border_bottom) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(
            ctx,
            &stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        ) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: outer.left, y: outer.top },
                endPoint: D2D_POINT_2F { x: outer.left, y: outer.bottom },
            };
            if let Ok(brush) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                let rr = D2D1_ROUNDED_RECT {
                    rect: outer,
                    radiusX: (radius - 0.65).max(2.0),
                    radiusY: (radius - 0.65).max(2.0),
                };
                ctx.DrawRoundedRectangle(&rr, &brush, 1.3, None);
            }
        }

        // 内缩 3.2 DIP 的极细欧式金丝内嵌线（Marquetry Inlay，营造贵族木盒层次感）
        let inner = D2D_RECT_F {
            left: body.left + 3.2,
            top: body.top + 3.2,
            right: body.right - 3.2,
            bottom: body.bottom - 3.2,
        };
        if inner.right > inner.left + 16.0 && inner.bottom > inner.top + 14.0 {
            if let Some(inlay) = solid_brush(ctx, Rgba::from_rgb(228, 190, 122, 0.24)) {
                let ir = (radius - 3.2).max(4.0);
                let rr = D2D1_ROUNDED_RECT { rect: inner, radiusX: ir, radiusY: ir };
                ctx.DrawRoundedRectangle(&rr, &inlay, 0.65, None);
            }
        }

        // 展开大木盒四角精致复古黄铜微铆钉（仅展开控制台出现，低调奢华）
        if body.bottom - body.top >= 180.0 {
            let inset = 9.5;
            let corners = [
                (body.left + inset, body.top + inset),
                (body.right - inset, body.top + inset),
                (body.left + inset, body.bottom - inset),
                (body.right - inset, body.bottom - inset),
            ];
            if let Some(brass) = solid_brush(ctx, Rgba::from_rgb(218, 178, 108, 0.65)) {
                for (cx, cy) in corners {
                    ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: 1.4, radiusY: 1.4 },
                        &brass,
                    );
                }
            }
        }
    }
}

/// 欧式机械表红宝石镶黄铜表冠圆点（保留作扩展原语）
#[allow(dead_code)]
pub fn draw_brass_ruby_crown(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, r: f32, tick: u32) {
    let pulse_r = if tick % 2 == 0 { r } else { r + 0.35 };
    unsafe {
        if let Some(brass_ring) = solid_brush(ctx, Rgba::from_rgb(222, 182, 112, 0.85)) {
            ctx.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx, y: cy },
                    radiusX: pulse_r + 1.5,
                    radiusY: pulse_r + 1.5,
                },
                &brass_ring,
            );
        }
        if let Some(ruby) = solid_brush(ctx, Rgba::from_rgb(176, 48, 42, 1.0)) {
            ctx.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: pulse_r, radiusY: pulse_r },
                &ruby,
            );
        }
        if let Some(glint) = solid_brush(ctx, Rgba::from_rgb(255, 236, 210, 0.82)) {
            ctx.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx - pulse_r * 0.28, y: cy - pulse_r * 0.28 },
                    radiusX: 0.9,
                    radiusY: 0.9,
                },
                &glint,
            );
        }
    }
}
