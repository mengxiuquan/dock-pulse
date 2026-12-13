// 精雕 Direct2D 矢量微控件原语（分割线、徕卡脉搏点、播放/暂停、折线箭头、消息徽标）
// 100% 矢量抗锯齿绘制，零 Emoji，在 100%~250% DPI 下皆锋利精致。

use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED, D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1Factory1, D2D1_ELLIPSE, D2D1_ROUNDED_RECT,
};

use crate::render::resources::{solid_brush, SharedStrokes};
use crate::theme::palette::Rgba;

/// 垂直发丝分割线
pub fn draw_v_divider(ctx: &ID2D1DeviceContext, x: f32, y1: f32, y2: f32, color: Rgba) {
    if let Some(brush) = solid_brush(ctx, color) {
        unsafe {
            ctx.DrawLine(D2D_POINT_2F { x, y: y1 }, D2D_POINT_2F { x, y: y2 }, &brush, 1.0, None);
        }
    }
}

/// 水平发丝分割线
pub fn draw_h_divider(ctx: &ID2D1DeviceContext, x1: f32, x2: f32, y: f32, color: Rgba) {
    if let Some(brush) = solid_brush(ctx, color) {
        unsafe {
            ctx.DrawLine(D2D_POINT_2F { x: x1, y }, D2D_POINT_2F { x: x2, y }, &brush, 1.0, None);
        }
    }
}

/// 标志性徕卡状态脉搏圆点（外层极淡呼吸晕环 + 内层实心精点）
pub fn draw_pulse_dot(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, radius: f32, color: Rgba) {
    unsafe {
        if let Some(halo) = solid_brush(ctx, color.with_alpha(0.22)) {
            ctx.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx, y: cy },
                    radiusX: radius + 2.4,
                    radiusY: radius + 2.4,
                },
                &halo,
            );
        }
        if let Some(core) = solid_brush(ctx, color) {
            ctx.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx, y: cy },
                    radiusX: radius,
                    radiusY: radius,
                },
                &core,
            );
        }
    }
}

/// 绘制轻盈展开/收起折线小箭头（pointing_down: true 为 ⌄，false 为 ⌃）
pub fn draw_chevron(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    cx: f32,
    cy: f32,
    half_w: f32,
    pointing_down: bool,
    color: Rgba,
) {
    let Some(brush) = solid_brush(ctx, color) else {
        return;
    };
    let dy = if pointing_down { half_w * 0.52 } else { -half_w * 0.52 };
    let p_l = D2D_POINT_2F { x: cx - half_w, y: cy - dy * 0.5 };
    let p_m = D2D_POINT_2F { x: cx, y: cy + dy * 0.7 };
    let p_r = D2D_POINT_2F { x: cx + half_w, y: cy - dy * 0.5 };
    unsafe {
        ctx.DrawLine(p_l, p_m, &brush, 1.35, &strokes.round);
        ctx.DrawLine(p_m, p_r, &brush, 1.35, &strokes.round);
    }
}

/// 精雕播放 / 暂停矢量图标
pub fn draw_play_pause_glyph(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    strokes: &SharedStrokes,
    cx: f32,
    cy: f32,
    is_playing: bool,
    color: Rgba,
) {
    let Some(brush) = solid_brush(ctx, color) else {
        return;
    };
    unsafe {
        if is_playing {
            ctx.DrawLine(
                D2D_POINT_2F { x: cx - 2.6, y: cy - 4.4 },
                D2D_POINT_2F { x: cx - 2.6, y: cy + 4.4 },
                &brush,
                2.0,
                &strokes.round,
            );
            ctx.DrawLine(
                D2D_POINT_2F { x: cx + 2.6, y: cy - 4.4 },
                D2D_POINT_2F { x: cx + 2.6, y: cy + 4.4 },
                &brush,
                2.0,
                &strokes.round,
            );
        } else if let Ok(geo) = factory.CreatePathGeometry() {
            if let Ok(sink) = geo.Open() {
                sink.BeginFigure(D2D_POINT_2F { x: cx - 3.0, y: cy - 4.6 }, D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(D2D_POINT_2F { x: cx + 4.6, y: cy });
                sink.AddLine(D2D_POINT_2F { x: cx - 3.0, y: cy + 4.6 });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                if sink.Close().is_ok() {
                    ctx.FillGeometry(&geo, &brush, None);
                }
            }
        }
    }
}

/// 通知横幅左侧精雕消息徽标（圆角色块 + 极简双气泡图形）
pub fn draw_notify_badge(ctx: &ID2D1DeviceContext, rect: D2D_RECT_F, bg: Rgba) {
    let rr = D2D1_ROUNDED_RECT { rect, radiusX: 10.0, radiusY: 10.0 };
    let cx = (rect.left + rect.right) * 0.5;
    let cy = (rect.top + rect.bottom) * 0.5;
    unsafe {
        if let Some(fill) = solid_brush(ctx, bg) {
            ctx.FillRoundedRectangle(&rr, &fill);
        }
        if let Some(white) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.96)) {
            ctx.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx - 2.6, y: cy - 1.4 },
                    radiusX: 6.4,
                    radiusY: 5.0,
                },
                &white,
            );
        }
        if let Some(sub) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.78)) {
            ctx.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx + 3.6, y: cy + 2.4 },
                    radiusX: 4.8,
                    radiusY: 3.8,
                },
                &sub,
            );
        }
    }
}

/// 精雕极简隐私锁矢量图标（locked=true 闭合锁梁，locked=false 轻张开锁梁，零 Emoji）
pub fn draw_privacy_lock_glyph(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    cx: f32,
    cy: f32,
    locked: bool,
    color: Rgba,
) {
    let Some(brush) = solid_brush(ctx, color) else {
        return;
    };
    let body = D2D_RECT_F {
        left: cx - 4.2,
        top: cy - 0.5,
        right: cx + 4.2,
        bottom: cy + 5.2,
    };
    let rr = D2D1_ROUNDED_RECT { rect: body, radiusX: 1.6, radiusY: 1.6 };
    unsafe {
        if locked {
            ctx.FillRoundedRectangle(&rr, &brush);
            // 闭合锁梁（U 形拱门）
            ctx.DrawLine(D2D_POINT_2F { x: cx - 2.6, y: cy - 0.5 }, D2D_POINT_2F { x: cx - 2.6, y: cy - 3.6 }, &brush, 1.35, &strokes.round);
            ctx.DrawLine(D2D_POINT_2F { x: cx + 2.6, y: cy - 0.5 }, D2D_POINT_2F { x: cx + 2.6, y: cy - 3.6 }, &brush, 1.35, &strokes.round);
            ctx.DrawLine(D2D_POINT_2F { x: cx - 2.6, y: cy - 3.6 }, D2D_POINT_2F { x: cx + 2.6, y: cy - 3.6 }, &brush, 1.35, &strokes.round);
        } else {
            ctx.DrawRoundedRectangle(&rr, &brush, 1.2, None);
            // 解锁态右移轻启锁梁
            ctx.DrawLine(D2D_POINT_2F { x: cx - 2.4, y: cy - 0.5 }, D2D_POINT_2F { x: cx - 2.4, y: cy - 4.0 }, &brush, 1.25, &strokes.round);
            ctx.DrawLine(D2D_POINT_2F { x: cx - 2.4, y: cy - 4.0 }, D2D_POINT_2F { x: cx + 2.4, y: cy - 4.0 }, &brush, 1.25, &strokes.round);
            ctx.DrawLine(D2D_POINT_2F { x: cx + 2.4, y: cy - 4.0 }, D2D_POINT_2F { x: cx + 2.4, y: cy - 2.4 }, &brush, 1.25, &strokes.round);
        }
    }
}

/// 迷你圆角交互按钮底板
pub fn draw_pill_button(
    ctx: &ID2D1DeviceContext,
    rect: D2D_RECT_F,
    radius: f32,
    fill: Rgba,
    border: Option<Rgba>,
) {
    let rr = D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius };
    unsafe {
        if let Some(bg) = solid_brush(ctx, fill) {
            ctx.FillRoundedRectangle(&rr, &bg);
        }
        if let Some(bd_col) = border {
            if let Some(bd) = solid_brush(ctx, bd_col) {
                ctx.DrawRoundedRectangle(&rr, &bd, 0.75, None);
            }
        }
    }
}
