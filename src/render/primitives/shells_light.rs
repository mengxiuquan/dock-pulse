// 4 款浅色高奢/欧洲典藏实体器物外壳引擎（Direct2D 1.1 纯矢量硬件光栅）
// 5. 德系博朗陶瓷 (BraunCeramic)   6. 瑞士制表母贝 (SwissHorology)
// 7. 皇家瓷蓝浮雕 (WedgwoodPorcelain) 8. 意式洞石木栅 (TravertineVilla)

use windows::Win32::Graphics::Direct2D::Common::{D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_ELLIPSE, D2D1_ROUNDED_RECT,
};

use super::mini_gauges::draw_micro_screw;
use super::shells_dark::{draw_soft_shadow, fill_rounded_gradient};
use crate::render::resources::solid_brush;
use crate::theme::palette::{Rgba, ThemePalette};

/// 5. 德系博朗 · 陶瓷铝壳（阳极氧化银铝外框 + 内凹哑光奶白陶瓷槽 + 双微银螺钉）
pub fn draw_braun_ceramic_shell(ctx: &ID2D1DeviceContext, body: D2D_RECT_F, radius: f32, palette: &ThemePalette) {
    draw_soft_shadow(ctx, body, radius, palette.shadow_color, 0.24);

    // 阳极氧化冷银铝外框
    fill_rounded_gradient(
        ctx,
        body,
        radius,
        Rgba::from_rgb(242, 242, 238, 0.98),
        Rgba::from_rgb(186, 185, 180, 0.99),
        Rgba::from_rgb(142, 140, 136, 0.72),
    );

    // 内缩 3.4 DIP 温润奶白陶瓷凹槽（附细微内阴影营造下凹厚度）
    let inner = inset_rect(body, 3.4);
    let ir = (radius - 3.4).max(6.0);
    fill_rounded_gradient(ctx, inner, ir, palette.bg_top, palette.bg_bottom, Rgba::from_rgb(166, 162, 154, 0.42));

    // 左端两颗精密德系微银螺钉
    let h = body.bottom - body.top;
    if h <= 64.0 {
        let sx = body.left + 44.0;
        let silver = Rgba::from_rgb(176, 176, 172, 0.95);
        draw_micro_screw(ctx, sx, body.top + 11.0, 1.6, silver, true);
        draw_micro_screw(ctx, sx, body.bottom - 11.0, 1.6, silver, true);
    }
}

/// 6. 瑞士制表 · 珍珠母贝外壳（银铂表壳 + 双层拉丝鎏金圈 + 黄金一字槽螺丝 + Guilloché 同心雕花盘）
pub fn draw_swiss_horology_shell(ctx: &ID2D1DeviceContext, body: D2D_RECT_F, radius: f32, palette: &ThemePalette) {
    draw_soft_shadow(ctx, body, radius, palette.shadow_color, 0.28);

    // 1. 银铂拉丝外框
    let outer_r = if body.bottom - body.top <= 64.0 { 10.0 } else { 14.0 };
    fill_rounded_gradient(
        ctx,
        body,
        outer_r,
        Rgba::from_rgb(236, 234, 228, 0.99),
        Rgba::from_rgb(168, 166, 160, 0.99),
        Rgba::from_rgb(122, 118, 110, 0.85),
    );

    // 2. 中层鎏金表圈
    let gold_r = inset_rect(body, 3.0);
    fill_rounded_gradient(
        ctx,
        gold_r,
        (outer_r - 2.0).max(6.0),
        Rgba::from_rgb(232, 206, 146, 0.98),
        Rgba::from_rgb(168, 134, 72, 0.98),
        Rgba::from_rgb(132, 102, 48, 0.75),
    );

    // 3. 珍珠母贝白内表盘 + Guilloché 极细同心涟漪雕花
    let dial = inset_rect(body, 5.5);
    let dial_r = if body.bottom - body.top <= 64.0 { (dial.bottom - dial.top) * 0.48 } else { 10.0 };
    fill_rounded_gradient(ctx, dial, dial_r, palette.bg_top, palette.bg_bottom, Rgba::from_rgb(196, 168, 110, 0.65));

    // Guilloché 雕花（极低透明同心圆环，裁剪在表盘内）
    unsafe {
        ctx.PushAxisAlignedClip(&dial, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        if let Some(gb) = solid_brush(ctx, Rgba::from_rgb(154, 142, 124, 0.12)) {
            let cy = (dial.top + dial.bottom) * 0.5;
            for step in 0..5 {
                let cx = dial.left + (dial.right - dial.left) * (step as f32 * 0.25);
                for ring in 1..=6 {
                    let rr = ring as f32 * 9.0;
                    ctx.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: rr, radiusY: rr }, &gb, 0.55, None);
                }
            }
        }
        ctx.PopAxisAlignedClip();
    }

    // 4. 上下左右四颗黄金一字槽表螺丝
    let gold = Rgba::from_rgb(218, 184, 110, 1.0);
    let mx = (body.left + body.right) * 0.5;
    let my = (body.top + body.bottom) * 0.5;
    draw_micro_screw(ctx, mx, body.top + 3.0, 2.0, gold, true);
    draw_micro_screw(ctx, mx, body.bottom - 3.0, 2.0, gold, true);
    draw_micro_screw(ctx, body.left + 3.2, my, 2.0, gold, true);
    draw_micro_screw(ctx, body.right - 3.2, my, 2.0, gold, true);
}

/// 7. 皇家瓷蓝 · 鎏金浮雕外壳（韦奇伍德雾霾蓝瓷框 + 珍珠滚边 + 洁白桂冠叶浮雕 + 骨瓷白内盘）
pub fn draw_wedgwood_shell(ctx: &ID2D1DeviceContext, body: D2D_RECT_F, radius: f32, palette: &ThemePalette) {
    draw_soft_shadow(ctx, body, radius, palette.shadow_color, 0.26);

    // 1. 莫兰迪雾霾蓝韦奇伍德瓷釉外框 + 鎏金外沿
    fill_rounded_gradient(
        ctx,
        body,
        radius,
        Rgba::from_rgb(152, 178, 206, 0.99),
        Rgba::from_rgb(106, 134, 166, 0.99),
        Rgba::from_rgb(212, 180, 110, 0.95),
    );

    // 2. 奶白骨瓷内盘 + 内鎏金边
    let inner = inset_rect(body, 6.8);
    let ir = (radius - 6.8).max(8.0);
    fill_rounded_gradient(ctx, inner, ir, palette.bg_top, palette.bg_bottom, Rgba::from_rgb(208, 176, 108, 0.85));

    // 3. 顶边与底边细密洁白珍珠滚边 + 中央对称桂冠月桂叶浮雕
    let pearl = Rgba::from_rgb(252, 250, 246, 0.90);
    if let Some(pb) = solid_brush(ctx, pearl) {
        let mut x = body.left + radius;
        let x_end = body.right - radius;
        while x <= x_end {
            unsafe {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x, y: body.top + 3.4 }, radiusX: 1.05, radiusY: 1.05 }, &pb);
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x, y: body.bottom - 3.4 }, radiusX: 1.05, radiusY: 1.05 }, &pb);
            }
            x += 5.5;
        }
        // 中央白色古典浮雕花结（顶与底）
        let mx = (body.left + body.right) * 0.5;
        for dy in [body.top + 3.4, body.bottom - 3.4] {
            unsafe {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: mx, y: dy }, radiusX: 4.5, radiusY: 1.8 }, &pb);
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: mx - 8.0, y: dy }, radiusX: 3.4, radiusY: 1.3 }, &pb);
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: mx + 8.0, y: dy }, radiusX: 3.4, radiusY: 1.3 }, &pb);
            }
        }
    }
}

/// 8. 意式洞石 · 实木格栅外壳（香槟金椭圆框 + 左右两端深胡桃木百叶格栅 + 意大利洞石大理石面板）
pub fn draw_travertine_villa_shell(ctx: &ID2D1DeviceContext, body: D2D_RECT_F, radius: f32, palette: &ThemePalette) {
    draw_soft_shadow(ctx, body, radius, palette.shadow_color, 0.28);

    // 1. 香槟金拉丝椭圆外框
    fill_rounded_gradient(
        ctx,
        body,
        radius,
        Rgba::from_rgb(228, 212, 186, 0.99),
        Rgba::from_rgb(164, 142, 114, 0.99),
        Rgba::from_rgb(132, 112, 86, 0.85),
    );

    let inner = inset_rect(body, 2.8);
    let ir = (radius - 2.8).max(8.0);
    let h = inner.bottom - inner.top;
    let is_compact = h <= 64.0;

    // 2. 先填充两端深胡桃木竖条纹格栅底色（覆盖整个内椭圆，随后用中央洞石板盖住中段）
    fill_rounded_gradient(
        ctx,
        inner,
        ir,
        Rgba::from_rgb(98, 66, 44, 0.99),
        Rgba::from_rgb(56, 36, 22, 0.99),
        Rgba::from_rgb(138, 114, 86, 0.50),
    );

    // 竖向实木百叶格栅棱线（按半圆弧几何弦长精确裁剪每根竖棱高度，严丝合缝零冒头）
    let cap_span = if is_compact { 26.0 } else { 14.0 };
    let mid_y = (inner.top + inner.bottom) * 0.5;
    unsafe {
        if let Some(groove) = solid_brush(ctx, Rgba::from_rgb(26, 14, 8, 0.68)) {
            let draw_fluted_line = |x: f32, arc_cx: f32| {
                let dx = (x - arc_cx).abs();
                let half_h = if dx < ir {
                    ((ir * ir - dx * dx).max(0.0).sqrt() - 1.2).max(0.0)
                } else {
                    0.0
                };
                if half_h > 2.0 {
                    ctx.DrawLine(
                        D2D_POINT_2F { x, y: mid_y - half_h },
                        D2D_POINT_2F { x, y: mid_y + half_h },
                        &groove,
                        1.3,
                        None,
                    );
                }
            };
            let mut x = inner.left + 4.5;
            while x < inner.left + cap_span - 1.0 {
                draw_fluted_line(x, inner.left + ir);
                x += 3.2;
            }
            let mut xr = inner.right - cap_span + 2.0;
            while xr < inner.right - 3.5 {
                draw_fluted_line(xr, inner.right - ir);
                xr += 3.2;
            }
        }
    }

    // 3. 中央暖白天然意大利洞石大理石面板（含柔和天然石材层积横纹）
    let stone = D2D_RECT_F {
        left: inner.left + cap_span,
        top: inner.top + 0.5,
        right: inner.right - cap_span,
        bottom: inner.bottom - 0.5,
    };
    fill_rounded_gradient(ctx, stone, 2.5, palette.bg_top, palette.bg_bottom, Rgba::from_rgb(164, 146, 122, 0.55));
    if let Some(vein) = solid_brush(ctx, Rgba::from_rgb(168, 146, 118, 0.18)) {
        let sh = stone.bottom - stone.top;
        for frac in [0.22f32, 0.48, 0.74] {
            let y = stone.top + sh * frac;
            unsafe {
                ctx.DrawLine(
                    D2D_POINT_2F { x: stone.left + 4.0, y },
                    D2D_POINT_2F { x: stone.right - 4.0, y: y + 1.2 },
                    &vein,
                    1.2,
                    None,
                );
            }
        }
    }
}

#[inline]
fn inset_rect(r: D2D_RECT_F, d: f32) -> D2D_RECT_F {
    D2D_RECT_F { left: r.left + d, top: r.top + d, right: r.right - d, bottom: r.bottom - d }
}

#[allow(dead_code)]
fn _keep_rr(_: D2D1_ROUNDED_RECT) {}
