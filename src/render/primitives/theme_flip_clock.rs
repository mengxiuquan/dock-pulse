// 14. 机械翻页 · 拉丝铝表（CNC 拉丝银铝机身 + 滚花红宝镜头 + 双叶折缝翻页窗 + 暖钨丝声波窗 + 底部金属小下巴）

use std::f32::consts::PI;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED, D2D1_GRADIENT_STOP, D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1Factory1, ID2D1PathGeometry, ID2D1RenderTarget, D2D1_ELLIPSE,
    D2D1_EXTEND_MODE_CLAMP, D2D1_GAMMA_2_2, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_ROUNDED_RECT,
};

use super::glass_surface::{draw_chevron, draw_v_divider};
use super::lighting_fx::{
    draw_beveled_screw, draw_brushed_metal_sheen, draw_directional_shadow_geo,
    draw_directional_shadow_rr, draw_recessed_cavity,
};
use super::luxury_surface::draw_rounded_bitmap;
use crate::audio::AudioSnapshot;
use crate::core::stack_text::StackUtf16;
use crate::render::layouts::{IslandHitZones, IslandRenderParams};
use crate::render::resources::{d2d_color, solid_brush, SharedStrokes};
use crate::render::text::{AlignH, FontKit};
use crate::theme::palette::{Rgba, ThemePalette};

/// 绘制拉丝银铝机械翻页外壳（机身 + 底部一体梯形下巴 + 四颗精密一字螺丝 + 左滚花表圈）
pub fn draw_flip_clock_shell(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    body: D2D_RECT_F,
    palette: &ThemePalette,
) {
    let h = body.bottom - body.top;
    let r = if h <= 64.0 { h * 0.5 } else { 18.0 };
    let mx = (body.left + body.right) * 0.5;
    let mid_y = (body.top + body.bottom) * 0.5;

    // 1. 极薄常驻态底边正中一体金属梯形小下巴（独立右下定向落影 + 铝面渐变）
    if h <= 64.0 {
        if let Some(chin_geo) = build_chin_geo(factory, mx, body.bottom - 2.0, body.bottom + 10.5) {
            draw_directional_shadow_geo(ctx, &chin_geo, palette.shadow_color, 0.38);
            fill_aluminum_geo(ctx, &chin_geo, body.bottom - 2.0, body.bottom + 10.5);
        }
    }

    // 2. CNC 阳极拉丝银铝机身本体（沉重定向阴影 + 双层金属倒角 + 拉丝丝纹）
    draw_directional_shadow_rr(ctx, body, r, palette.shadow_color, 0.40);
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(242, 245, 248, 0.99)) },
        D2D1_GRADIENT_STOP { position: 0.18, color: d2d_color(Rgba::from_rgb(222, 226, 232, 0.99)) },
        D2D1_GRADIENT_STOP { position: 0.82, color: d2d_color(Rgba::from_rgb(194, 200, 208, 0.99)) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(Rgba::from_rgb(154, 160, 168, 0.99)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: D2D_POINT_2F { x: body.left, y: body.top }, endPoint: D2D_POINT_2F { x: body.left, y: body.bottom } };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: body, radiusX: r, radiusY: r }, &b);
            }
        }
        // 内层凹槽亮白高光环 + 外轮廓金属暗棱
        let inner = D2D_RECT_F { left: body.left + 2.5, top: body.top + 2.5, right: body.right - 2.5, bottom: body.bottom - 2.5 };
        if let Some(hl) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.86)) {
            ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: inner, radiusX: (r - 2.5).max(6.0), radiusY: (r - 2.5).max(6.0) }, &hl, 1.1, None);
        }
        if let Some(bd) = solid_brush(ctx, Rgba::from_rgb(104, 110, 118, 0.86)) {
            ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: body, radiusX: r, radiusY: r }, &bd, 1.0, None);
        }
    }
    draw_brushed_metal_sheen(ctx, body, 0.14);

    if h > 64.0 {
        return;
    }

    // 3. 四颗带斜光与凹孔阴影的精密一字槽银螺丝
    draw_beveled_screw(ctx, body.left + 49.0, body.top + 8.5, 2.0);
    draw_beveled_screw(ctx, body.left + 49.0, body.bottom - 8.5, 2.0);
    draw_beveled_screw(ctx, body.right - 72.0, body.top + 8.5, 2.0);
    draw_beveled_screw(ctx, body.right - 72.0, body.bottom - 8.5, 2.0);

    // 4. 左端精密滚花金属刻度表圈底座
    draw_knurled_bezel(ctx, body.left + 23.0, mid_y, (h * 0.41).clamp(16.5, 19.5));
}

/// 绘制机械翻页常驻微仪表条（左红宝滚花镜头 + CPU/GPU/SSD 拟物翻页窗 + NET 双小黑窗 + 暖钨丝声波窗）
pub fn draw_flip_clock_compact_strip(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    body: D2D_RECT_F,
    p: &IslandRenderParams<'_>,
    hits: &mut IslandHitZones,
) {
    let h = body.bottom - body.top;
    let hy = h * 0.5;
    let mid_y = (body.top + body.bottom) * 0.5;
    let mx = (body.left + body.right) * 0.5;

    // 1. 左端滚花表圈内的深邃红宝石光学镜头（常驻态已由 3D 光追高精渲染，播歌切专辑封面）
    let bezel_cx = body.left + hy;
    let gem_r = (hy * 0.48).clamp(13.0, 17.0);
    let core_r = D2D_RECT_F { left: bezel_cx - gem_r, top: mid_y - gem_r, right: bezel_cx + gem_r, bottom: mid_y + gem_r };
    if p.audio.is_audible && p.album_cover.is_some() {
        if let Some(bmp) = p.album_cover {
            draw_rounded_bitmap(ctx, bmp, core_r, gem_r, p.palette.border_bottom);
        }
    } else if p.pbr_shell.is_none() {
        draw_ruby_camera_eye(ctx, bezel_cx, mid_y, gem_r, p.metrics.pulse_tick);
    }
    hits.play_pause_rect = core_r;

    // 2. 底边正中金属小下巴内的展开箭头
    draw_chevron(ctx, strokes, mx, body.bottom + 5.5, 3.4, true, p.palette.text_primary.with_alpha(0.80));
    hits.expand_toggle_rect = D2D_RECT_F { left: mx - 42.0, top: body.bottom - 2.0, right: mx + 42.0, bottom: body.bottom + 15.0 };

    // 3. 右端玻璃罩暖钨丝电子管声波窗
    let eq_box = D2D_RECT_F { left: body.right - 72.0, top: mid_y - 21.0, right: body.right - 18.0, bottom: mid_y + 21.0 };
    draw_recessed_cavity(
        ctx,
        eq_box,
        5.0,
        Rgba::from_rgb(18, 20, 24, 0.99),
        Rgba::from_rgb(34, 36, 40, 0.99),
        Rgba::from_rgb(6, 8, 10, 0.94),
        Rgba::from_rgb(255, 255, 255, 0.88),
    );
    draw_tungsten_eq(ctx, strokes, D2D_RECT_F { left: eq_box.left + 6.0, top: eq_box.top + 6.0, right: eq_box.right - 6.0, bottom: eq_box.bottom - 6.0 }, p.audio, p.palette);
    // 玻璃罩 45° 斜向透明镜面反光带
    if let Some(glare) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.12)) {
        unsafe {
            ctx.DrawLine(
                D2D_POINT_2F { x: eq_box.left + 7.0, y: eq_box.bottom - 4.0 },
                D2D_POINT_2F { x: eq_box.right - 16.0, y: eq_box.top + 4.0 },
                &glare,
                7.5,
                None,
            );
        }
    }

    // 4. 中部 4 组宽大机械翻页视窗（围绕 mid_y 舒展排布）
    let x_start = body.left + hy * 2.0 + 18.0;
    let x_end = body.right - 92.0;
    let span = (x_end - x_start).max(240.0);
    let w_cpu = span * 0.23;
    let w_gpu = span * 0.245;
    let w_ssd = span * 0.275;

    let m = p.metrics;
    let mut buf = StackUtf16::<16>::new();
    let lbl_t = mid_y - 26.0;
    let lbl_b = mid_y - 15.0;
    let win_t = mid_y - 14.0;
    let win_b = mid_y + 23.0;
    let div_t = mid_y - 22.0;
    let div_b = mid_y + 22.0;

    // 4.1 CPU 翻页窗
    let x0 = x_start;
    buf.clear();
    if m.cpu_temp_c.is_some() { buf.push_temp_c(m.cpu_temp_c); } else { buf.push_pct(m.cpu_usage_pct); }
    fonts.draw_str(ctx, &fonts.label_xs, "CPU", D2D_RECT_F { left: x0 + 2.0, top: lbl_t, right: x0 + w_cpu - 6.0, bottom: lbl_b }, p.palette.text_muted, AlignH::Left);
    draw_flip_window(ctx, fonts, D2D_RECT_F { left: x0 + 2.0, top: win_t, right: x0 + w_cpu - 8.0, bottom: win_b }, buf.as_slice(), false, None, p.palette);
    draw_v_divider(ctx, x0 + w_cpu - 3.0, div_t, div_b, p.palette.divider);

    // 4.2 GPU 翻页窗（底部内嵌暖橙发光微刻度尺）
    let x1 = x0 + w_cpu;
    buf.clear();
    if m.gpu_temp_c.is_some() { buf.push_temp_c(m.gpu_temp_c); } else if let Some(u) = m.gpu_usage_pct { buf.push_pct(u); } else { buf.push_str("--"); }
    fonts.draw_str(ctx, &fonts.label_xs, "GPU", D2D_RECT_F { left: x1 + 2.0, top: lbl_t, right: x1 + w_gpu - 6.0, bottom: lbl_b }, p.palette.text_muted, AlignH::Left);
    draw_flip_window(ctx, fonts, D2D_RECT_F { left: x1 + 2.0, top: win_t, right: x1 + w_gpu - 8.0, bottom: win_b }, buf.as_slice(), true, m.gpu_temp_c, p.palette);
    draw_v_divider(ctx, x1 + w_gpu - 3.0, div_t, div_b, p.palette.divider);

    // 4.3 SSD 翻页窗
    let x2 = x1 + w_gpu;
    let ssd_total = m.disk_read_kbps + m.disk_write_kbps;
    buf.clear();
    buf.push_rate_compact(ssd_total);
    fonts.draw_str(ctx, &fonts.label_xs, "SSD", D2D_RECT_F { left: x2 + 2.0, top: lbl_t, right: x2 + w_ssd - 6.0, bottom: lbl_b }, p.palette.text_muted, AlignH::Left);
    draw_flip_window(ctx, fonts, D2D_RECT_F { left: x2 + 2.0, top: win_t, right: x2 + w_ssd - 8.0, bottom: win_b }, buf.as_slice(), false, None, p.palette);
    hits.ssd_rect = D2D_RECT_F { left: x2, top: body.top, right: x2 + w_ssd - 3.0, bottom: body.bottom };
    draw_v_divider(ctx, x2 + w_ssd - 3.0, div_t, div_b, p.palette.divider);

    // 4.4 NET 双联独立深黑机械小视窗
    let x3 = x2 + w_ssd;
    let net_l = x3 + 2.0;
    let net_r = x_end;
    fonts.draw_str(ctx, &fonts.label_xs, "NET", D2D_RECT_F { left: net_l, top: lbl_t, right: net_r, bottom: lbl_b }, p.palette.text_muted, AlignH::Left);
    let mut up_b = StackUtf16::<16>::new();
    up_b.push_u16(0x2191);
    up_b.push_u16(b' ' as u16);
    up_b.push_rate_compact(m.net_up_kbps);
    let mut dn_b = StackUtf16::<16>::new();
    dn_b.push_u16(0x2193);
    dn_b.push_u16(b' ' as u16);
    dn_b.push_rate_compact(m.net_down_kbps);

    let sub_h = (win_b - win_t - 2.5) * 0.5;
    let up_win = D2D_RECT_F { left: net_l, top: win_t, right: net_r, bottom: win_t + sub_h };
    let dn_win = D2D_RECT_F { left: net_l, top: win_b - sub_h, right: net_r, bottom: win_b };
    draw_mini_black_slot(ctx, fonts, up_win, up_b.as_slice(), p.palette.text_secondary);
    draw_mini_black_slot(ctx, fonts, dn_win, dn_b.as_slice(), Rgba::from_rgb(242, 246, 252, 0.96));
    hits.net_rect = D2D_RECT_F { left: x3, top: body.top, right: x_end + 4.0, bottom: body.bottom };
}

/// 拟物黑曜双叶翻页机械数字窗（内凹金属框 + 上下双叶明暗层次 + 中央水平折缝 + 左右金属合页 + 可选底微刻度）
fn draw_flip_window(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    rect: D2D_RECT_F,
    text: &[u16],
    show_gpu_ticks: bool,
    gpu_temp: Option<f32>,
    pal: &ThemePalette,
) {
    draw_recessed_cavity(
        ctx,
        rect,
        3.5,
        Rgba::from_rgb(40, 42, 46, 0.99),
        Rgba::from_rgb(18, 20, 24, 0.99),
        Rgba::from_rgb(8, 10, 12, 0.95),
        Rgba::from_rgb(255, 255, 255, 0.85),
    );
    let mid_y = (rect.top + rect.bottom) * 0.5;
    let text_r = if show_gpu_ticks {
        D2D_RECT_F { left: rect.left + 2.0, top: rect.top + 1.0, right: rect.right - 2.0, bottom: rect.bottom - 5.0 }
    } else {
        D2D_RECT_F { left: rect.left + 2.0, top: rect.top + 1.0, right: rect.right - 2.0, bottom: rect.bottom - 1.0 }
    };
    fonts.draw_utf16_tnum(ctx, &fonts.value_flip, text, text_r, Rgba::from_rgb(248, 250, 252, 0.98), AlignH::Center);

    unsafe {
        // 上半机械叶片极柔顶部受光镀膜反光（凸显上下双叶翻页立体材质）
        if let Some(top_glaze) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.055)) {
            ctx.FillRectangle(&D2D_RECT_F { left: rect.left + 1.5, top: rect.top + 1.5, right: rect.right - 1.5, bottom: mid_y - 0.5 }, &top_glaze);
        }
        // 中央水平翻页折缝（纯黑机械裂隙 + 微弱下沿冷白受光线）
        if let Some(split) = solid_brush(ctx, Rgba::from_rgb(4, 5, 6, 0.92)) {
            ctx.DrawLine(D2D_POINT_2F { x: rect.left + 1.0, y: mid_y }, D2D_POINT_2F { x: rect.right - 1.0, y: mid_y }, &split, 1.15, None);
        }
        if let Some(glint) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.14)) {
            ctx.DrawLine(D2D_POINT_2F { x: rect.left + 2.0, y: mid_y + 0.9 }, D2D_POINT_2F { x: rect.right - 2.0, y: mid_y + 0.9 }, &glint, 0.55, None);
        }
        // 左右两颗微型银色合页转轴
        if let Some(pin) = solid_brush(ctx, Rgba::from_rgb(138, 144, 152, 0.85)) {
            ctx.FillRectangle(&D2D_RECT_F { left: rect.left + 1.2, top: mid_y - 2.2, right: rect.left + 2.8, bottom: mid_y + 2.2 }, &pin);
            ctx.FillRectangle(&D2D_RECT_F { left: rect.right - 2.8, top: mid_y - 2.2, right: rect.right - 1.2, bottom: mid_y + 2.2 }, &pin);
        }
        // GPU 机械窗底部暖琥珀微刻度游标尺
        if show_gpu_ticks {
            let ticks = 14usize;
            let l = rect.left + 4.0;
            let w = (rect.right - rect.left - 8.0).max(16.0);
            let norm = ((gpu_temp.unwrap_or(46.0) - 28.0) / 65.0).clamp(0.08, 0.92);
            let cur_i = (norm * ticks as f32).round() as usize;
            for i in 0..=ticks {
                let x = l + w * (i as f32 / ticks as f32);
                let is_cur = i == cur_i;
                let col = if is_cur { pal.warn } else { Rgba::from_rgb(218, 174, 126, 0.45) };
                let th = if is_cur { 4.2 } else { 2.2 };
                if let Some(b) = solid_brush(ctx, col) {
                    ctx.DrawLine(D2D_POINT_2F { x, y: rect.bottom - 1.5 }, D2D_POINT_2F { x, y: rect.bottom - 1.5 - th }, &b, if is_cur { 1.3 } else { 0.75 }, None);
                }
            }
        }
    }
}

fn draw_mini_black_slot(ctx: &ID2D1DeviceContext, fonts: &FontKit, rect: D2D_RECT_F, text: &[u16], color: Rgba) {
    draw_recessed_cavity(
        ctx,
        rect,
        2.5,
        Rgba::from_rgb(34, 36, 40, 0.99),
        Rgba::from_rgb(16, 18, 22, 0.99),
        Rgba::from_rgb(8, 10, 12, 0.92),
        Rgba::from_rgb(255, 255, 255, 0.82),
    );
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, text, D2D_RECT_F { left: rect.left + 3.0, top: rect.top - 0.5, right: rect.right - 3.0, bottom: rect.bottom + 0.5 }, color, AlignH::Center);
}

fn draw_knurled_bezel(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, r: f32) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(248, 250, 252, 1.0)) },
        D2D1_GRADIENT_STOP { position: 0.55, color: d2d_color(Rgba::from_rgb(192, 198, 206, 1.0)) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(128, 134, 142, 1.0)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: D2D_POINT_2F { x: cx - r, y: cy - r }, endPoint: D2D_POINT_2F { x: cx + r, y: cy + r } };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &b);
            }
        }
        // 28 条精密滚花表圈刻度齿
        if let Some(tick) = solid_brush(ctx, Rgba::from_rgb(76, 82, 88, 0.72)) {
            for i in 0..28 {
                let a = (i as f32 / 28.0) * PI * 2.0;
                let r1 = r - 2.6;
                ctx.DrawLine(
                    D2D_POINT_2F { x: cx + r1 * a.cos(), y: cy + r1 * a.sin() },
                    D2D_POINT_2F { x: cx + r * a.cos(), y: cy + r * a.sin() },
                    &tick,
                    0.8,
                    None,
                );
            }
        }
        if let Some(well) = solid_brush(ctx, Rgba::from_rgb(38, 24, 24, 0.94)) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r * 0.73, radiusY: r * 0.73 }, &well);
        }
    }
}

fn draw_ruby_camera_eye(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, r: f32, tick: u32) {
    let shift = if tick % 2 == 0 { 0.0 } else { 0.05 };
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(252, 118, 126, 1.0)) },
        D2D1_GRADIENT_STOP { position: 0.45, color: d2d_color(Rgba::from_rgb(186, 26, 36, 1.0)) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(Rgba::from_rgb(64, 6, 12, 1.0)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: D2D_POINT_2F { x: cx, y: cy },
                gradientOriginOffset: D2D_POINT_2F { x: -r * (0.28 + shift), y: -r * 0.30 },
                radiusX: r,
                radiusY: r,
            };
            if let Ok(b) = ctx.CreateRadialGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &b);
            }
        }
        if let Some(sp) = solid_brush(ctx, Rgba::from_rgb(255, 242, 244, 0.90)) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx - r * 0.32, y: cy - r * 0.34 }, radiusX: r * 0.28, radiusY: r * 0.22 }, &sp);
        }
    }
}

fn draw_tungsten_eq(ctx: &ID2D1DeviceContext, strokes: &SharedStrokes, rect: D2D_RECT_F, audio: &AudioSnapshot, pal: &ThemePalette) {
    const BARS: usize = 6;
    const IDLE: [f32; BARS] = [0.68, 0.56, 0.44, 0.44, 0.58, 0.72];
    let step = (rect.right - rect.left) / BARS as f32;
    let h = (rect.bottom - rect.top).max(10.0);
    let bg = solid_brush(ctx, pal.wave_secondary);
    let glow = solid_brush(ctx, pal.accent.with_alpha(0.32));
    let core = solid_brush(ctx, pal.wave_primary);
    for i in 0..BARS {
        let x = rect.left + (i as f32 + 0.5) * step;
        if let Some(ref b) = bg { unsafe { ctx.DrawLine(D2D_POINT_2F { x, y: rect.top }, D2D_POINT_2F { x, y: rect.bottom }, b, 2.0, &strokes.round); } }
        let amp = if audio.is_audible { (audio.bands[(i * audio.bands.len()) / BARS] * 0.85 + 0.18).clamp(0.18, 0.96) } else { IDLE[i] };
        let top_y = rect.bottom - h * amp;
        if let Some(ref g) = glow { unsafe { ctx.DrawLine(D2D_POINT_2F { x, y: rect.bottom }, D2D_POINT_2F { x, y: top_y }, g, 4.0, &strokes.round); } }
        if let Some(ref c) = core { unsafe { ctx.DrawLine(D2D_POINT_2F { x, y: rect.bottom }, D2D_POINT_2F { x, y: top_y }, c, 1.7, &strokes.round); } }
    }
}

fn build_chin_geo(factory: &ID2D1Factory1, mx: f32, top: f32, bot: f32) -> Option<ID2D1PathGeometry> {
    unsafe {
        let geo = factory.CreatePathGeometry().ok()?;
        let sink = geo.Open().ok()?;
        sink.BeginFigure(D2D_POINT_2F { x: mx - 46.0, y: top }, D2D1_FIGURE_BEGIN_FILLED);
        sink.AddLine(D2D_POINT_2F { x: mx + 46.0, y: top });
        sink.AddLine(D2D_POINT_2F { x: mx + 34.0, y: bot });
        sink.AddLine(D2D_POINT_2F { x: mx - 34.0, y: bot });
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        sink.Close().ok()?;
        Some(geo.into())
    }
}

fn fill_aluminum_geo(ctx: &ID2D1DeviceContext, geo: &ID2D1PathGeometry, top: f32, bot: f32) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(220, 224, 230, 0.99)) },
        D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(172, 178, 186, 0.99)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: D2D_POINT_2F { x: 0.0, y: top }, endPoint: D2D_POINT_2F { x: 0.0, y: bot } };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) { ctx.FillGeometry(geo, &b, None); }
        }
        if let Some(bd) = solid_brush(ctx, Rgba::from_rgb(106, 112, 120, 0.85)) { ctx.DrawGeometry(geo, &bd, 0.9, None); }
    }
}
