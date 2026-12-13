// 平滑历史趋势曲线原语（用于时尚卡片与详情面板，带柔和浅底纹与末端实心圆点）

use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED,
    D2D1_FIGURE_END_OPEN, D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{ID2D1DeviceContext, ID2D1Factory1, D2D1_ELLIPSE};

use crate::core::ring_buffer::RingBuffer;
use crate::render::resources::{solid_brush, SharedStrokes};
use crate::theme::palette::Rgba;

/// 绘制平滑抗锯齿历史趋势折线（含微透明面积底纹与最新采样实心点）
pub fn draw_trend_curve<const N: usize>(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    strokes: &SharedStrokes,
    rect: D2D_RECT_F,
    history: &RingBuffer<u8, N>,
    stroke_color: Rgba,
) {
    let count = history.len();
    if count < 2 {
        return;
    }
    let w = (rect.right - rect.left).max(4.0);
    let h = (rect.bottom - rect.top).max(4.0);
    let step_x = w / (count - 1) as f32;

    let mut pts = [D2D_POINT_2F::default(); N];
    for (i, v) in history.iter().enumerate() {
        let norm = (v as f32 / 100.0).clamp(0.0, 1.0);
        pts[i] = D2D_POINT_2F {
            x: rect.left + i as f32 * step_x,
            y: rect.bottom - 2.0 - norm * (h - 4.0),
        };
    }

    // 1. 柔和低透明底纹填充
    if let Ok(area_geo) = unsafe { factory.CreatePathGeometry() } {
        if let Ok(sink) = unsafe { area_geo.Open() } {
            unsafe {
                sink.BeginFigure(pts[0], D2D1_FIGURE_BEGIN_FILLED);
                for &pt in &pts[1..count] {
                    sink.AddLine(pt);
                }
                sink.AddLine(D2D_POINT_2F { x: pts[count - 1].x, y: rect.bottom });
                sink.AddLine(D2D_POINT_2F { x: pts[0].x, y: rect.bottom });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                if sink.Close().is_ok() {
                    if let Some(fill) = solid_brush(ctx, stroke_color.with_alpha(0.13)) {
                        ctx.FillGeometry(&area_geo, &fill, None);
                    }
                }
            }
        }
    }

    // 2. 主曲线路径
    if let Ok(line_geo) = unsafe { factory.CreatePathGeometry() } {
        if let Ok(sink) = unsafe { line_geo.Open() } {
            unsafe {
                sink.BeginFigure(pts[0], D2D1_FIGURE_BEGIN_HOLLOW);
                for &pt in &pts[1..count] {
                    sink.AddLine(pt);
                }
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
                if sink.Close().is_ok() {
                    if let Some(stroke) = solid_brush(ctx, stroke_color) {
                        ctx.DrawGeometry(&line_geo, &stroke, 1.4, &strokes.round);
                    }
                }
            }
        }
    }

    // 3. 右端最新采样实心圆点
    if let Some(dot) = solid_brush(ctx, stroke_color) {
        unsafe {
            ctx.FillEllipse(
                &D2D1_ELLIPSE { point: pts[count - 1], radiusX: 2.2, radiusY: 2.2 },
                &dot,
            );
        }
    }
}
