// 真圆角抗锯齿专辑封面裁剪与展开控制台精雕子卡片原语

use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{
    ID2D1Bitmap, ID2D1DeviceContext, ID2D1RenderTarget, D2D1_BITMAP_BRUSH_PROPERTIES,
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BRUSH_PROPERTIES, D2D1_EXTEND_MODE_CLAMP,
    D2D1_ROUNDED_RECT,
};

use crate::render::resources::solid_brush;
use crate::theme::palette::{Rgba, ThemePalette};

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
            transform: Matrix3x2 { M11: scale, M12: 0.0, M21: 0.0, M22: scale, M31: off_x, M32: off_y },
        };
        if let Ok(brush) = ID2D1RenderTarget::CreateBitmapBrush(ctx, bmp, Some(&bmp_props), Some(&brush_props)) {
            let rr = D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius };
            ctx.FillRoundedRectangle(&rr, &brush);
        }
        if let Some(bd) = solid_brush(ctx, border) {
            let rr = D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius };
            ctx.DrawRoundedRectangle(&rr, &bd, 0.75, None);
        }
    }
}

/// 展开控制台内部精雕子卡片（CPU / GPU / RAM 三联表盘凹槽）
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
