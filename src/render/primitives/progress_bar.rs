// 极细圆角进度轨道原语（复用于内存占用、进程网速占比与磁盘读写活跃度）

use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{ID2D1DeviceContext, D2D1_ROUNDED_RECT};

use crate::render::resources::solid_brush;
use crate::theme::palette::Rgba;

pub fn draw_progress_bar(
    ctx: &ID2D1DeviceContext,
    rect: D2D_RECT_F,
    ratio: f32,
    track_color: Rgba,
    fill_color: Rgba,
) {
    let h = (rect.bottom - rect.top).max(1.0);
    let r = h * 0.5;
    let clamped = ratio.clamp(0.0, 1.0);

    unsafe {
        if let Some(bg) = solid_brush(ctx, track_color) {
            ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: r, radiusY: r }, &bg);
        }
        let fill_w = (rect.right - rect.left) * clamped;
        if fill_w > 1.0 {
            if let Some(fg) = solid_brush(ctx, fill_color) {
                let fg_rect = D2D_RECT_F { right: rect.left + fill_w, ..rect };
                ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: fg_rect, radiusX: r, radiusY: r },
                    &fg,
                );
            }
        }
    }
}
