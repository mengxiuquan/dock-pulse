// Direct2D 色彩转换、圆帽描边样式与可复用绘制辅助原语

use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1Factory, ID2D1Factory1, ID2D1SolidColorBrush, ID2D1StrokeStyle,
    D2D1_CAP_STYLE_ROUND, D2D1_LINE_JOIN_ROUND, D2D1_STROKE_STYLE_PROPERTIES,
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
