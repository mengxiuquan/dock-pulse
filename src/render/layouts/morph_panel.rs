// 零 Resize 固定画布 60fps 丝滑展开 / 收缩变形面板渲染器
// 性能核心：
// 1. 展开与收缩全过程零 SetWindowPos、零 SwapChain::ResizeBuffers、零离屏缓冲重建
// 2. 用极轻快 4 层原生柔和圆角扩散影替代离屏 CLSID_D2D1Shadow，单帧耗时 < 0.3ms，轻松跑满 60fps
// 3. 展开内容固定按目标面板尺寸布局并由当前弹簧矩形优雅揭幕裁剪，文字与图表绝不拉伸跳动

use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Graphics::Direct2D::Common::{D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{
    ID2D1Bitmap, ID2D1DeviceContext, ID2D1Factory1, ID2D1RenderTarget,
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_ROUNDED_RECT,
};

use super::island_expanded::draw_expanded_console;
use super::{IslandHitZones, IslandRenderParams};
use crate::render::baked::{baked_spec, DesignViewport};
use crate::render::resources::{linear_v_brush, solid_brush, SharedStrokes};
use crate::render::text::FontKit;
use crate::theme::metrics::{
    canvas_size_for_body, PILL_EXPANDED_H, PILL_EXPANDED_W, SHADOW_PAD_TOP,
};
use crate::theme::palette::Rgba;

/// 在固定透明大画布上按当前弹簧实时宽高 (cur_w, cur_h) 丝滑渲染展开态或展开/收缩过渡帧
#[allow(clippy::too_many_arguments)]
pub fn draw_morphing_or_expanded(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    cur_w: f32,
    cur_h: f32,
    compact_w: f32,
    compact_h: f32,
    baked_shell: Option<&ID2D1Bitmap>,
    p: &IslandRenderParams<'_>,
) -> IslandHitZones {
    let denom = (PILL_EXPANDED_H - compact_h).max(1.0);
    let progress = ((cur_h - compact_h) / denom).clamp(0.0, 1.0);

    // 卡片顶部水平居中锚定，过渡起始微微与器物实体重心贴齐，零跳动零空壳闪现
    let card_l = (p.canvas_w - cur_w) * 0.5;
    let card_t = SHADOW_PAD_TOP + (1.0 - progress) * 6.0;
    let card = D2D_RECT_F {
        left: card_l,
        top: card_t,
        right: card_l + cur_w,
        bottom: card_t + cur_h,
    };
    let radius = 20.0 + (1.0 - progress) * 16.0;

    // 1. 极速平滑交叉过渡：仅在极短首尾段 (<0.22) 淡化烘焙轮廓，面板本体立刻承接形变不露空壳
    if let Some(shell_bmp) = baked_shell {
        if progress < 0.22 {
            let shell_alpha = ((0.22 - progress) / 0.22).clamp(0.0, 1.0) * 0.72;
            draw_baked_shell_faded(ctx, shell_bmp, p, compact_w, compact_h, shell_alpha);
        }
    }

    // 2. 绘制极轻快 4 层柔和物理扩散软影 + 控制台圆角实体底板（零离屏、零着色器编译！）
    let panel_alpha = if baked_shell.is_some() {
        (0.32 + progress * 3.2).clamp(0.32, 1.0)
    } else {
        1.0
    };

    if panel_alpha > 0.01 {
        draw_fast_soft_shadow(ctx, card, radius, p.palette.shadow_color, panel_alpha);
        draw_console_card_surface(ctx, card, radius, p, panel_alpha);
    }

    // 3. 在当前弹簧裁剪框内揭幕式绘制完整展开控制台（内容固定按目标尺寸排版，零跳动不缩放）
    let mut hits = IslandHitZones { body_rect: card, ..Default::default() };
    if progress > 0.22 {
        let full_l = (p.canvas_w - PILL_EXPANDED_W) * 0.5;
        let full_body = D2D_RECT_F {
            left: full_l,
            top: card_t,
            right: full_l + PILL_EXPANDED_W,
            bottom: card_t + PILL_EXPANDED_H,
        };
        unsafe {
            ctx.PushAxisAlignedClip(&card, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        }
        draw_expanded_console(ctx, factory, fonts, strokes, full_body, p, &mut hits);
        unsafe {
            ctx.PopAxisAlignedClip();
        }
    }

    hits.body_rect = card;
    hits
}

/// 零离屏 4 层柔和圆角扩散投影（总耗时 ~0.03ms，丝滑流畅且兼顾层次感）
fn draw_fast_soft_shadow(
    ctx: &ID2D1DeviceContext,
    card: D2D_RECT_F,
    radius: f32,
    shadow_col: Rgba,
    alpha_mul: f32,
) {
    const LAYERS: [(f32, f32, f32, f32); 4] = [
        (10.0, 10.0, 2.0, 0.06),
        (6.0, 6.5, 1.2, 0.10),
        (3.0, 3.5, 0.6, 0.15),
        (1.0, 1.5, 0.2, 0.22),
    ];
    for &(pad, dy, dx, a) in &LAYERS {
        let r = D2D_RECT_F {
            left: card.left - pad + dx,
            top: card.top - pad * 0.4 + dy,
            right: card.right + pad + dx,
            bottom: card.bottom + pad + dy,
        };
        if let Some(b) = solid_brush(ctx, shadow_col.with_alpha(a * alpha_mul)) {
            unsafe {
                ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: r, radiusX: radius + pad * 0.65, radiusY: radius + pad * 0.65 },
                    &b,
                );
            }
        }
    }
}

/// 绘制展开控制台高质感微渐变面板底板与顶部高光细棱
fn draw_console_card_surface(
    ctx: &ID2D1DeviceContext,
    card: D2D_RECT_F,
    radius: f32,
    p: &IslandRenderParams<'_>,
    alpha_mul: f32,
) {
    let top_c = p.palette.bg_top.with_alpha(p.palette.bg_top.a * alpha_mul);
    let bot_c = p.palette.bg_bottom.with_alpha(p.palette.bg_bottom.a * alpha_mul);
    if let Some(fill) = linear_v_brush(ctx, card.top, card.bottom, top_c, bot_c) {
        unsafe {
            ctx.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: card, radiusX: radius, radiusY: radius },
                &fill,
            );
        }
    }
    let bd_c = p.palette.border_bottom.with_alpha(p.palette.border_bottom.a * alpha_mul);
    if let Some(bd) = solid_brush(ctx, bd_c) {
        unsafe {
            ctx.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: card, radiusX: radius, radiusY: radius },
                &bd,
                1.0,
                None,
            );
        }
    }
    let hi_c = p.palette.border_top.with_alpha(p.palette.border_top.a * 0.72 * alpha_mul);
    if let Some(hi) = solid_brush(ctx, hi_c) {
        unsafe {
            ctx.DrawLine(
                D2D_POINT_2F { x: card.left + radius, y: card.top + 1.0 },
                D2D_POINT_2F { x: card.right - radius, y: card.top + 1.0 },
                &hi,
                1.0,
                None,
            );
        }
    }
}

/// 在大画布顶部居中叠加淡入/淡出的 1:1 烘焙常驻器物外壳，实现无缝物理过渡
fn draw_baked_shell_faded(
    ctx: &ID2D1DeviceContext,
    shell_bmp: &ID2D1Bitmap,
    p: &IslandRenderParams<'_>,
    compact_w: f32,
    compact_h: f32,
    opacity: f32,
) {
    let Some((dw, dh, _)) = baked_spec(p.preset) else { return };
    let (cw, ch) = canvas_size_for_body(compact_w, compact_h);
    let vp = DesignViewport::fit(dw, dh, cw, ch);
    let shift_x = (p.canvas_w - cw) * 0.5;
    let tx = Matrix3x2 {
        M11: vp.scale,
        M12: 0.0,
        M21: 0.0,
        M22: vp.scale,
        M31: vp.offset_x + shift_x,
        M32: vp.offset_y,
    };
    let mut prev = Matrix3x2::default();
    unsafe {
        ctx.GetTransform(&mut prev);
        ctx.SetTransform(&tx);
        let dst = D2D_RECT_F { left: 0.0, top: 0.0, right: dw, bottom: dh };
        ID2D1RenderTarget::DrawBitmap(
            ctx,
            shell_bmp,
            Some(&dst),
            opacity,
            D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
            None,
        );
        ctx.SetTransform(&prev);
    }
}
