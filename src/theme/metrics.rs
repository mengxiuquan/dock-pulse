// 4 DIP 严格间距栅格、透明投影边距与一体化灵动岛多态几何尺寸令牌

use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;

/// 边缘磁吸吸附阈值（物理像素）
pub const EDGE_SNAP_PX: i32 = 12;

/// 透明物理高斯投影四周留白（完整容纳 GPU 硬件高斯柔焦长阴影 + 悬浮展开耳，零截断）
pub const SHADOW_PAD_X: f32 = 24.0;
pub const SHADOW_PAD_TOP: f32 = 10.0;
pub const SHADOW_PAD_BOTTOM: f32 = 28.0;

/// 1. 极薄常驻硬件态参考尺寸（各皮肤实际使用 ThemePreset::compact_body_size 专属黄金纵横比）
#[allow(dead_code)]
pub const PILL_COMPACT_W: f32 = 496.0;
#[allow(dead_code)]
pub const PILL_COMPACT_H: f32 = 52.0;

/// 2. 极薄音乐融合态参考尺寸
#[allow(dead_code)]
pub const PILL_MUSIC_W: f32 = 532.0;
#[allow(dead_code)]
pub const PILL_MUSIC_H: f32 = 54.0;

/// 3. 微信 / QQ / 系统通知弹落横幅参考尺寸（实际按各皮肤黄金尺寸原生融合）
#[allow(dead_code)]
pub const PILL_NOTIFY_W: f32 = 428.0;
#[allow(dead_code)]
pub const PILL_NOTIFY_H: f32 = 60.0;

/// 4. 点击展开一体化高奢控制台态本体尺寸（音乐声波 + 三联硬件趋势卡 + 网速/磁盘双 Tab）
pub const PILL_EXPANDED_W: f32 = 468.0;
pub const PILL_EXPANDED_H: f32 = 342.0;

/// 灵动岛默认停靠距屏幕顶边的视觉留白（DIP，精准居中嵌入标准窗口标题栏空白区）
pub const DEFAULT_TOP_MARGIN_DIP: f32 = 4.0;

/// 嵌套圆角计算公式：inner = max(4, outer - pad)
#[allow(dead_code)]
pub fn nested_radius(outer: f32, padding: f32) -> f32 {
    (outer - padding).max(4.0)
}

/// 由本体 DIP 尺寸换算包含透明投影边的完整逻辑窗口画布尺寸
#[inline]
pub fn canvas_size_for_body(body_w: f32, body_h: f32) -> (f32, f32) {
    (body_w + SHADOW_PAD_X * 2.0, body_h + SHADOW_PAD_TOP + SHADOW_PAD_BOTTOM)
}

/// 由完整画布 DIP 尺寸还原居中胶囊本体矩形（所有内容布局都在此矩形内进行）
#[inline]
pub fn body_rect_in_canvas(canvas_w: f32, canvas_h: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left: SHADOW_PAD_X,
        top: SHADOW_PAD_TOP,
        right: (canvas_w - SHADOW_PAD_X).max(SHADOW_PAD_X + 40.0),
        bottom: (canvas_h - SHADOW_PAD_BOTTOM).max(SHADOW_PAD_TOP + 24.0),
    }
}

/// 根据当前本体高度连续平滑计算外轮廓圆角（极薄态全胶囊，展开态 20 DIP 超椭圆）
#[inline]
pub fn island_corner_radius(body_h: f32) -> f32 {
    if body_h <= 58.0 {
        body_h * 0.5
    } else {
        20.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_canvas_and_body_rect_symmetry() {
        let (cw, ch) = canvas_size_for_body(PILL_COMPACT_W, PILL_COMPACT_H);
        let r = body_rect_in_canvas(cw, ch);
        assert_eq!(r.right - r.left, PILL_COMPACT_W);
        assert_eq!(r.bottom - r.top, PILL_COMPACT_H);
        assert_eq!(island_corner_radius(PILL_COMPACT_H), PILL_COMPACT_H * 0.5);
        assert_eq!(island_corner_radius(PILL_EXPANDED_H), 20.0);
    }
}
