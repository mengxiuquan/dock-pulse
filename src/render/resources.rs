// Direct2D 色彩转换、圆帽描边样式与可复用绘制辅助原语

use windows::Win32::Graphics::Direct2D::Common::{D2D1_COLOR_F, D2D1_GRADIENT_STOP, D2D_POINT_2F};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1Factory, ID2D1Factory1, ID2D1LinearGradientBrush,
    ID2D1RadialGradientBrush, ID2D1RenderTarget, ID2D1SolidColorBrush, ID2D1StrokeStyle,
    D2D1_CAP_STYLE_ROUND, D2D1_EXTEND_MODE_CLAMP, D2D1_GAMMA_2_2,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_LINE_JOIN_ROUND,
    D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_STROKE_STYLE_PROPERTIES,
};

use crate::theme::palette::Rgba;

/// 将内部主题色无损转为 Direct2D D2D1_COLOR_F
#[inline]
pub const fn d2d_color(c: Rgba) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r: c.r, g: c.g, b: c.b, a: c.a }
}

/// 便捷创建单色画刷（用于轻量单帧局部上色，底层由 COM RAII 自动释放）
#[inline]
pub fn solid_brush(ctx: &ID2D1DeviceContext, c: Rgba) -> Option<ID2D1SolidColorBrush> {
    unsafe { ctx.CreateSolidColorBrush(&d2d_color(c), None).ok() }
}

/// 垂直线性双色渐变画刷（用于机械翻页叶片、立体微键与金属凹槽）
pub fn linear_v_brush(
    ctx: &ID2D1DeviceContext,
    top_y: f32,
    bottom_y: f32,
    top_col: Rgba,
    bot_col: Rgba,
) -> Option<ID2D1LinearGradientBrush> {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(top_col) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(bot_col) },
    ];
    unsafe {
        let col = ID2D1RenderTarget::CreateGradientStopCollection(
            ctx,
            &stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        )
        .ok()?;
        let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: D2D_POINT_2F { x: 0.0, y: top_y },
            endPoint: D2D_POINT_2F { x: 0.0, y: bottom_y },
        };
        ctx.CreateLinearGradientBrush(&props, None, &col).ok()
    }
}

/// 三段径向渐变画刷（用于深邃光学宝石凸透镜折射球）
#[allow(clippy::too_many_arguments)]
pub fn radial_brush(
    ctx: &ID2D1DeviceContext,
    center: D2D_POINT_2F,
    origin_offset: D2D_POINT_2F,
    rx: f32,
    ry: f32,
    c0: Rgba,
    c1: Rgba,
    c2: Rgba,
) -> Option<ID2D1RadialGradientBrush> {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(c0) },
        D2D1_GRADIENT_STOP { position: 0.50, color: d2d_color(c1) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(c2) },
    ];
    unsafe {
        let col = ID2D1RenderTarget::CreateGradientStopCollection(
            ctx,
            &stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        )
        .ok()?;
        let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
            center,
            gradientOriginOffset: origin_offset,
            radiusX: rx,
            radiusY: ry,
        };
        ctx.CreateRadialGradientBrush(&props, None, &col).ok()
    }
}

/// 进程级共享圆帽抗锯齿描边样式（用于折线曲线与动态声纹）
pub struct SharedStrokes {
    pub round: ID2D1StrokeStyle,
}

impl SharedStrokes {
    pub fn new(factory: &ID2D1Factory1) -> windows::core::Result<Self> {
        let props = D2D1_STROKE_STYLE_PROPERTIES {
            startCap: D2D1_CAP_STYLE_ROUND,
            endCap: D2D1_CAP_STYLE_ROUND,
            lineJoin: D2D1_LINE_JOIN_ROUND,
            ..Default::default()
        };
        let round = unsafe { ID2D1Factory::CreateStrokeStyle(factory, &props, None)? };
        Ok(Self { round })
    }
}
