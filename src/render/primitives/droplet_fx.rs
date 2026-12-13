// 液态纯黑水滴特效与沿圆角周长无缝奔跑的冰蓝流光跑马灯原语（零堆分配热路径）
// - 精确参数化圆角矩形周长（4 条直边 + 4 段 90° 圆弧），支持任意胶囊与展开卡片尺寸无缝拐弯；
// - 绘制深海冰蓝底轨 + 柔光外晕 + 核心湛蓝光条 + 晶白头部锋芒的双对称循环跑马灯；
// - 绘制液态水滴顶部弧面弯月反光、底部微蓝倒影以及点击/通知触发的动态冰蓝水波涟漪。

use std::f32::consts::FRAC_PI_2;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN, D2D1_GRADIENT_STOP, D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1Factory1, ID2D1RenderTarget, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP,
    D2D1_GAMMA_2_2, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_ROUNDED_RECT,
};

use crate::render::resources::{d2d_color, solid_brush, SharedStrokes};
use crate::theme::palette::Rgba;

/// 单圈正在水滴表面扩散的动态水波涟漪
#[derive(Clone, Copy, Debug, Default)]
pub struct WaterRipple {
    pub active: bool,
    pub cx: f32,
    pub cy: f32,
    /// 进度 0.0 -> 1.0
    pub progress: f32,
    pub color: Rgba,
}

impl WaterRipple {
    pub fn spawn(cx: f32, cy: f32, color: Rgba) -> Self {
        Self { active: true, cx, cy, progress: 0.0, color }
    }

    /// 推进一帧，结束后自动失活
    pub fn advance(&mut self, dt: f32) {
        if !self.active {
            return;
        }
        self.progress += dt * 1.45;
        if self.progress >= 1.0 {
            self.active = false;
            self.progress = 1.0;
        }
    }
}

/// 绘制液态水滴表面材质细节（顶部弧面水滴镜面弯月高光 + 底部微弱冰蓝内折射 + 扩散水波涟漪）
pub fn draw_droplet_surface_fx(
    ctx: &ID2D1DeviceContext,
    body: D2D_RECT_F,
    radius: f32,
    phase: f32,
    ripples: &[WaterRipple],
) {
    let w = (body.right - body.left).max(20.0);
    let h = (body.bottom - body.top).max(16.0);

    // 1. 顶部液态水滴弧面弯月反光（随 phase 轻柔缓慢漂移，营造水珠表面张力光泽）
    let drift = (phase * std::f32::consts::TAU).sin() * (w * 0.04);
    let gloss_rect = D2D_RECT_F {
        left: body.left + radius * 0.55,
        top: body.top + 1.5,
        right: body.right - radius * 0.55,
        bottom: body.top + (h * 0.36).clamp(10.0, 26.0),
    };
    if gloss_rect.right > gloss_rect.left + 8.0 {
        let stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(195, 232, 255, 0.14)) },
            D2D1_GRADIENT_STOP { position: 0.55, color: d2d_color(Rgba::from_rgb(130, 200, 255, 0.04)) },
            D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(60, 150, 255, 0.0)) },
        ];
        unsafe {
            if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(
                ctx,
                &stops,
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            ) {
                let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                    startPoint: D2D_POINT_2F { x: (body.left + body.right) * 0.5 + drift, y: gloss_rect.top },
                    endPoint: D2D_POINT_2F { x: (body.left + body.right) * 0.5 + drift, y: gloss_rect.bottom },
                };
                if let Ok(brush) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                    let gr = (gloss_rect.bottom - gloss_rect.top) * 0.5;
                    let rr = D2D1_ROUNDED_RECT { rect: gloss_rect, radiusX: gr, radiusY: gr };
                    ctx.FillRoundedRectangle(&rr, &brush);
                }
            }
        }
    }

    // 2. 水滴底部柔和冰蓝焦散折射微光（模拟水珠内部导光）
    let caustics_stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(30, 152, 255, 0.14)) },
        D2D1_GRADIENT_STOP { position: 0.6, color: d2d_color(Rgba::from_rgb(16, 110, 255, 0.04)) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(0, 60, 200, 0.0)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(
            ctx,
            &caustics_stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        ) {
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: D2D_POINT_2F { x: (body.left + body.right) * 0.5 - drift * 1.4, y: body.bottom },
                gradientOriginOffset: D2D_POINT_2F::default(),
                radiusX: w * 0.44,
                radiusY: (h * 0.55).clamp(18.0, 64.0),
            };
            if let Ok(brush) = ctx.CreateRadialGradientBrush(&props, None, &col) {
                let rr = D2D1_ROUNDED_RECT { rect: body, radiusX: radius, radiusY: radius };
                ctx.FillRoundedRectangle(&rr, &brush);
            }
        }
    }

    // 3. 动态扩散水滴波纹涟漪（限制在水滴本体内渲染）
    let max_r = w.max(h) * 0.48;
    for r in ripples {
        if !r.active {
            continue;
        }
        let ease = 1.0 - (1.0 - r.progress).powi(3);
        let rad = 8.0 + ease * max_r;
        let alpha = (1.0 - r.progress).powi(2) * 0.55;
        if alpha <= 0.01 {
            continue;
        }
        unsafe {
            if let Some(ring_b) = solid_brush(ctx, r.color.with_alpha(alpha)) {
                ctx.DrawEllipse(
                    &D2D1_ELLIPSE { point: D2D_POINT_2F { x: r.cx, y: r.cy }, radiusX: rad, radiusY: rad * 0.72 },
                    &ring_b,
                    1.6,
                    None,
                );
            }
            if let Some(inner_b) = solid_brush(ctx, Rgba::from_rgb(180, 238, 255, alpha * 0.45)) {
                ctx.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: D2D_POINT_2F { x: r.cx, y: r.cy },
                        radiusX: (rad * 0.62).max(4.0),
                        radiusY: (rad * 0.45).max(3.0),
                    },
                    &inner_b,
                    1.0,
                    None,
                );
            }
        }
    }
}

/// 绘制沿圆角水滴四周无缝环绕奔跑的「液态冰蓝跑马灯」（单条连续路径 + 线性渐变光带，0 接缝 0 珠节）
pub fn draw_blue_marquee_border(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    strokes: &SharedStrokes,
    body: D2D_RECT_F,
    radius: f32,
    phase: f32,
) {
    let inset = D2D_RECT_F {
        left: body.left + 0.9,
        top: body.top + 0.9,
        right: body.right - 0.9,
        bottom: body.bottom - 0.9,
    };
    let r = (radius - 0.9)
        .min((inset.right - inset.left) * 0.5)
        .min((inset.bottom - inset.top) * 0.5)
        .max(2.0);

    // 1. 深海冰蓝细导光暗轨（令纯黑水滴外沿在深/浅任意背景下轮廓清晰）
    unsafe {
        if let Some(base) = solid_brush(ctx, Rgba::from_rgb(20, 124, 255, 0.30)) {
            let rr = D2D1_ROUNDED_RECT { rect: inset, radiusX: r, radiusY: r };
            ctx.DrawRoundedRectangle(&rr, &base, 1.2, None);
        }
    }

    // 2. 双对称液态冰蓝光带：每条用 1 个连续 PathGeometry 绘制，彻底消除分段圆帽叠加的珠节感
    const SAMPLES: usize = 40;
    let comets: [(f32, f32, f32); 2] = [
        (phase.rem_euclid(1.0), 0.32, 1.0),
        ((phase + 0.5).rem_euclid(1.0), 0.24, 0.85),
    ];

    for (head_t, arc_len, intensity) in comets {
        let Ok(geo) = (unsafe { factory.CreatePathGeometry() }) else {
            continue;
        };
        let Ok(sink) = (unsafe { geo.Open() }) else {
            continue;
        };
        let tail_pt = sample_rounded_rect_point(inset, r, (head_t - arc_len).rem_euclid(1.0));
        let head_pt = sample_rounded_rect_point(inset, r, head_t);
        unsafe {
            sink.BeginFigure(tail_pt, D2D1_FIGURE_BEGIN_HOLLOW);
            for i in 1..=SAMPLES {
                let u = i as f32 / SAMPLES as f32;
                let t = (head_t - (1.0 - u) * arc_len).rem_euclid(1.0);
                sink.AddLine(sample_rounded_rect_point(inset, r, t));
            }
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
            if sink.Close().is_err() {
                continue;
            }
        }

        // 外层柔和冰蓝漫反射光晕（单次绘制零重叠）
        let glow_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(0, 88, 255, 0.0)) },
            D2D1_GRADIENT_STOP { position: 0.5, color: d2d_color(Rgba::from_rgb(24, 162, 255, 0.20 * intensity)) },
            D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(120, 224, 255, 0.42 * intensity)) },
        ];
        // 核心高锐度丝滑冰蓝灯带（深蓝尾 -> 电光蓝腰 -> 晶白蓝头）
        let core_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(0, 84, 255, 0.0)) },
            D2D1_GRADIENT_STOP { position: 0.35, color: d2d_color(Rgba::from_rgb(16, 134, 255, 0.62 * intensity)) },
            D2D1_GRADIENT_STOP { position: 0.80, color: d2d_color(Rgba::from_rgb(56, 202, 255, 0.96 * intensity)) },
            D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(218, 248, 255, 1.0 * intensity)) },
        ];

        let grad_props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: tail_pt,
            endPoint: head_pt,
        };
        unsafe {
            if let Ok(g_col) = ID2D1RenderTarget::CreateGradientStopCollection(
                ctx,
                &glow_stops,
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            ) {
                if let Ok(g_brush) = ctx.CreateLinearGradientBrush(&grad_props, None, &g_col) {
                    ctx.DrawGeometry(&geo, &g_brush, 5.4, &strokes.round);
                }
            }
            if let Ok(c_col) = ID2D1RenderTarget::CreateGradientStopCollection(
                ctx,
                &core_stops,
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            ) {
                if let Ok(c_brush) = ctx.CreateLinearGradientBrush(&grad_props, None, &c_col) {
                    ctx.DrawGeometry(&geo, &c_brush, 2.0, &strokes.round);
                }
            }
            // 流光前端一颗晶莹微光露核
            if let Some(tip_halo) = solid_brush(ctx, Rgba::from_rgb(76, 212, 255, 0.34 * intensity)) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: head_pt, radiusX: 3.4, radiusY: 3.4 }, &tip_halo);
            }
            if let Some(tip) = solid_brush(ctx, Rgba::from_rgb(232, 250, 255, 0.98 * intensity)) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: head_pt, radiusX: 1.35, radiusY: 1.35 }, &tip);
            }
        }
    }
}

/// 精雕冰蓝水滴脉搏珠（极薄水滴态静默左端标识，带晶莹高光小点）
pub fn draw_water_drop_bead(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, r: f32, phase: f32) {
    let pulse = 0.5 + 0.5 * (phase * std::f32::consts::TAU * 2.0).sin();
    unsafe {
        if let Some(ring) = solid_brush(ctx, Rgba::from_rgb(46, 184, 255, 0.24 + pulse * 0.16)) {
            ctx.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx, y: cy },
                    radiusX: r + 2.2 + pulse * 1.4,
                    radiusY: r + 2.2 + pulse * 1.4,
                },
                &ring,
            );
        }
        if let Some(core) = solid_brush(ctx, Rgba::from_rgb(38, 178, 255, 1.0)) {
            ctx.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r },
                &core,
            );
        }
        if let Some(spec) = solid_brush(ctx, Rgba::from_rgb(228, 248, 255, 0.92)) {
            ctx.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx - r * 0.30, y: cy - r * 0.30 },
                    radiusX: (r * 0.36).max(0.9),
                    radiusY: (r * 0.36).max(0.9),
                },
                &spec,
            );
        }
    }
}

/// 将归一化周长坐标 t ∈ [0, 1) 顺时针精确映射到圆角矩形边界点
pub fn sample_rounded_rect_point(rect: D2D_RECT_F, r: f32, t: f32) -> D2D_POINT_2F {
    let w = (rect.right - rect.left).max(2.0);
    let h = (rect.bottom - rect.top).max(2.0);
    let rad = r.min(w * 0.5).min(h * 0.5).max(0.0);
    let top_len = (w - 2.0 * rad).max(0.0);
    let side_len = (h - 2.0 * rad).max(0.0);
    let arc_len = FRAC_PI_2 * rad;
    let total = 2.0 * (top_len + side_len) + 4.0 * arc_len;
    if total <= 0.001 {
        return D2D_POINT_2F { x: rect.left, y: rect.top };
    }

    let mut d = t.rem_euclid(1.0) * total;

    // 1. 顶边（左 -> 右）
    if d <= top_len {
        return D2D_POINT_2F { x: rect.left + rad + d, y: rect.top };
    }
    d -= top_len;

    // 2. 右上圆角 (-PI/2 -> 0)
    if d <= arc_len && rad > 0.0 {
        let ang = -FRAC_PI_2 + (d / rad);
        return D2D_POINT_2F {
            x: rect.right - rad + rad * ang.cos(),
            y: rect.top + rad + rad * ang.sin(),
        };
    }
    d -= arc_len;

    // 3. 右边（上 -> 下）
    if d <= side_len {
        return D2D_POINT_2F { x: rect.right, y: rect.top + rad + d };
    }
    d -= side_len;

    // 4. 右下圆角 (0 -> PI/2)
    if d <= arc_len && rad > 0.0 {
        let ang = d / rad;
        return D2D_POINT_2F {
            x: rect.right - rad + rad * ang.cos(),
            y: rect.bottom - rad + rad * ang.sin(),
        };
    }
    d -= arc_len;

    // 5. 底边（右 -> 左）
    if d <= top_len {
        return D2D_POINT_2F { x: rect.right - rad - d, y: rect.bottom };
    }
    d -= top_len;

    // 6. 左下圆角 (PI/2 -> PI)
    if d <= arc_len && rad > 0.0 {
        let ang = FRAC_PI_2 + (d / rad);
        return D2D_POINT_2F {
            x: rect.left + rad + rad * ang.cos(),
            y: rect.bottom - rad + rad * ang.sin(),
        };
    }
    d -= arc_len;

    // 7. 左边（下 -> 上）
    if d <= side_len {
        return D2D_POINT_2F { x: rect.left, y: rect.bottom - rad - d };
    }
    d -= side_len;

    // 8. 左上圆角 (PI -> 3*PI/2)
    let ang = std::f32::consts::PI + if rad > 0.0 { d / rad } else { 0.0 };
    D2D_POINT_2F {
        x: rect.left + rad + rad * ang.cos(),
        y: rect.top + rad + rad * ang.sin(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rounded_rect_perimeter_continuity() {
        let rect = D2D_RECT_F { left: 10.0, top: 20.0, right: 210.0, bottom: 60.0 };
        let r = 20.0;
        let p0 = sample_rounded_rect_point(rect, r, 0.0);
        let p1 = sample_rounded_rect_point(rect, r, 0.9999);
        assert!((p0.x - 30.0).abs() < 0.1 && (p0.y - 20.0).abs() < 0.1);
        assert!((p1.x - p0.x).abs() < 1.0 && (p1.y - p0.y).abs() < 1.0);
    }

    #[test]
    fn test_ripple_lifecycle() {
        let mut rip = WaterRipple::spawn(100.0, 50.0, Rgba::from_rgb(38, 186, 255, 1.0));
        assert!(rip.active);
        rip.advance(0.5);
        assert!(rip.active);
        rip.advance(0.5);
        assert!(!rip.active);
    }
}
