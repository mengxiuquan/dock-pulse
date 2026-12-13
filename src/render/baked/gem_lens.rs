// 高精物理光学宝石三色变色覆盖渲染 + 公共等宽指标/通知排版微组件
// 设计铁律：
// - 常驻态直接复用底壳原装红宝镜头（零额外绘制）
// - 收到微信/系统/隐私通知时，仅对左端光学镜头核心进行深邃宝石折射覆写（零外发光、零卡通白圆斑）
// - 所有高频数字均通过 StackUtf16 栈缓冲零堆分配绘制

use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN, D2D_POINT_2F, D2D_RECT_F, D2D_SIZE_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_SMALL, D2D1_ELLIPSE,
    D2D1_SWEEP_DIRECTION_CLOCKWISE, D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
};

use crate::core::stack_text::StackUtf16;
use crate::notify::{IslandNotification, NotifyKind};
use crate::render::layouts::IslandRenderParams;
use crate::render::resources::{radial_brush, solid_brush, SharedStrokes};
use crate::render::text::{AlignH, FontKit};
use crate::theme::palette::Rgba;

/// 通知状态对应的物理光学宝石三色方案（与设计稿 data.js 严格一致）
#[derive(Clone, Copy)]
pub struct GemColors {
    pub hi: Rgba,
    pub mid: Rgba,
    pub deep: Rgba,
    pub dot: Rgba,
    pub accent_light: Rgba,
    pub accent_dark: Rgba,
}

pub fn gem_colors_for_notify(note: &IslandNotification, privacy: bool) -> GemColors {
    if privacy {
        GemColors {
            hi: Rgba::from_rgb(240, 244, 248, 1.0),
            mid: Rgba::from_rgb(156, 166, 178, 1.0),
            deep: Rgba::from_rgb(72, 82, 94, 1.0),
            dot: Rgba::from_rgb(138, 150, 164, 1.0),
            accent_light: Rgba::from_rgb(82, 93, 107, 1.0),
            accent_dark: Rgba::from_rgb(200, 208, 218, 1.0),
        }
    } else if note.kind == NotifyKind::WeChat {
        GemColors {
            hi: Rgba::from_rgb(112, 226, 168, 1.0),
            mid: Rgba::from_rgb(30, 158, 96, 1.0),
            deep: Rgba::from_rgb(10, 74, 43, 1.0),
            dot: Rgba::from_rgb(31, 161, 100, 1.0),
            accent_light: Rgba::from_rgb(22, 122, 74, 1.0),
            accent_dark: Rgba::from_rgb(94, 226, 160, 1.0),
        }
    } else {
        GemColors {
            hi: Rgba::from_rgb(130, 198, 255, 1.0),
            mid: Rgba::from_rgb(46, 128, 232, 1.0),
            deep: Rgba::from_rgb(16, 56, 118, 1.0),
            dot: Rgba::from_rgb(54, 134, 236, 1.0),
            accent_light: Rgba::from_rgb(34, 98, 186, 1.0),
            accent_dark: Rgba::from_rgb(138, 198, 255, 1.0),
        }
    }
}

/// 在左端光学镜头圆心处按当前状态叠加：
/// - 通知态：深邃翡翠 / 蓝宝 / 冷银光学凸透镜（零外发光）
/// - 常驻态：始终保留烘焙外壳的原装精雕红宝/珊瑚光学镜头（不被浏览器默认图标贴脸遮盖，展开控制台时再展示高清专辑封面）
pub fn draw_left_lens_overlay(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    cx: f32,
    cy: f32,
    r: f32,
    p: &IslandRenderParams<'_>,
) {
    if let Some(note) = p.notification {
        let g = gem_colors_for_notify(note, p.notify_privacy_mode);
        draw_optical_gem(ctx, strokes, cx, cy, r, g);
    }
}

/// 精雕深邃光学凸透镜（多层次径向折射 + 底部凸透镜聚光月牙 + 顶弧极纤细镜膜弧光）
pub fn draw_optical_gem(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    cx: f32,
    cy: f32,
    r: f32,
    g: GemColors,
) {
    let center = D2D_POINT_2F { x: cx, y: cy };
    let offset = D2D_POINT_2F { x: -r * 0.22, y: -r * 0.26 };
    // 先用不透明深底完全盖住下方烘焙红宝核心，再铺多层光学宝石渐变
    if let Some(base) = solid_brush(ctx, g.deep) {
        unsafe { ctx.FillEllipse(&D2D1_ELLIPSE { point: center, radiusX: r + 0.5, radiusY: r + 0.5 }, &base); }
    }
    if let Some(rad) = radial_brush(ctx, center, offset, r * 1.15, r * 1.15, g.hi, g.mid, g.deep) {
        unsafe { ctx.FillEllipse(&D2D1_ELLIPSE { point: center, radiusX: r, radiusY: r }, &rad); }
    }
    // 底部柔和凸透镜内部聚焦月牙（无卡通大白点）
    draw_small_arc(
        ctx,
        strokes,
        cx,
        cy,
        r * 0.68,
        130.0,
        50.0,
        Rgba::from_rgb(236, 255, 246, 0.44),
        (r * 0.11).clamp(1.1, 1.9),
        false,
    );
    // 左上顶弧纤细玻璃镀膜反光
    draw_small_arc(
        ctx,
        strokes,
        cx,
        cy,
        r * 0.74,
        215.0,
        282.0,
        Rgba::from_rgb(255, 255, 255, 0.68),
        (r * 0.10).clamp(1.0, 1.6),
        true,
    );
}

/// 通用零堆分配单段圆弧绘制（用于光学月牙反光与微弧刻度）
#[allow(clippy::too_many_arguments)]
pub fn draw_small_arc(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    cx: f32,
    cy: f32,
    r: f32,
    start_deg: f32,
    end_deg: f32,
    color: Rgba,
    width: f32,
    clockwise: bool,
) {
    let Ok(factory) = (unsafe { ctx.GetFactory() }) else { return };
    let Ok(path) = (unsafe { factory.CreatePathGeometry() }) else { return };
    let Ok(sink) = (unsafe { path.Open() }) else { return };
    let s_rad = start_deg.to_radians();
    let e_rad = end_deg.to_radians();
    let p0 = D2D_POINT_2F { x: cx + r * s_rad.cos(), y: cy + r * s_rad.sin() };
    let p1 = D2D_POINT_2F { x: cx + r * e_rad.cos(), y: cy + r * e_rad.sin() };
    let sweep = if clockwise {
        D2D1_SWEEP_DIRECTION_CLOCKWISE
    } else {
        D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE
    };
    unsafe {
        sink.BeginFigure(p0, D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: p1,
            size: D2D_SIZE_F { width: r, height: r },
            rotationAngle: 0.0,
            sweepDirection: sweep,
            arcSize: D2D1_ARC_SIZE_SMALL,
        });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
        let _ = sink.Close();
        if let Some(b) = solid_brush(ctx, color) {
            ctx.DrawGeometry(&path, &b, width, Some(&strokes.round));
        }
    }
}

/// 通用格式化 CPU / GPU / SSD 零堆文本辅助
pub fn format_cpu_val(p: &IslandRenderParams<'_>, buf: &mut StackUtf16<16>) -> Rgba {
    buf.clear();
    let m = p.metrics;
    if m.cpu_temp_c.is_some() {
        buf.push_temp_c(m.cpu_temp_c);
        p.palette.temp_color(m.cpu_temp_c, p.warn_c, p.crit_c)
    } else {
        buf.push_pct(m.cpu_usage_pct);
        p.palette.text_primary
    }
}

pub fn format_gpu_val(p: &IslandRenderParams<'_>, buf: &mut StackUtf16<16>, fallback_col: Rgba) -> Rgba {
    buf.clear();
    let m = p.metrics;
    if m.gpu_temp_c.is_some() {
        buf.push_temp_c(m.gpu_temp_c);
        p.palette.temp_color(m.gpu_temp_c, p.warn_c, p.crit_c)
    } else if let Some(u) = m.gpu_usage_pct {
        buf.push_pct(u);
        fallback_col
    } else {
        buf.push_str("--");
        p.palette.text_muted
    }
}

pub fn format_net_pair(p: &IslandRenderParams<'_>, up: &mut StackUtf16<16>, dn: &mut StackUtf16<16>) {
    up.clear();
    up.push_u16(0x2191);
    up.push_u16(b' ' as u16);
    up.push_rate_compact(p.metrics.net_up_kbps);
    dn.clear();
    dn.push_u16(0x2193);
    dn.push_u16(b' ' as u16);
    dn.push_rate_compact(p.metrics.net_down_kbps);
}

/// 公共克制原生通知双行排版（小状态圆点 + 标题 + 柔和正文，严格对齐设计稿）
#[allow(clippy::too_many_arguments)]
pub fn draw_clean_notify_copy(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    x: f32,
    top_y: f32,
    right_x: f32,
    note: &IslandNotification,
    privacy: bool,
    title_col: Rgba,
    body_col: Rgba,
    dot_col: Rgba,
) {
    let (title, body) = note.display_lines(privacy);
    if let Some(db) = solid_brush(ctx, dot_col) {
        unsafe {
            ctx.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: x + 4.0, y: top_y + 10.5 }, radiusX: 3.4, radiusY: 3.4 },
                &db,
            );
        }
    }
    let tr = D2D_RECT_F { left: x + 13.0, top: top_y, right: right_x, bottom: top_y + 21.0 };
    let br = D2D_RECT_F { left: x, top: top_y + 21.0, right: right_x, bottom: top_y + 42.0 };
    fonts.draw_str(ctx, &fonts.title_zh, &title, tr, title_col, AlignH::Left);
    fonts.draw_str(ctx, &fonts.body_zh, &body, br, body_col, AlignH::Left);
}

/// 通用实时动态竖直声波柱（严格复刻设计稿每个皮肤的柱数、色阶与对齐方式）
#[allow(clippy::too_many_arguments)]
pub fn draw_eq_bars(
    ctx: &ID2D1DeviceContext,
    x0: f32,
    center_y: f32,
    step: f32,
    bar_w: f32,
    min_h: f32,
    max_h: f32,
    count: usize,
    bottom_aligned: bool,
    bottom_y: f32,
    p: &IslandRenderParams<'_>,
    bar_col: Rgba,
    track_col: Option<(Rgba, f32, f32)>,
) {
    let live = p.audio.is_audible;
    let tick = p.metrics.pulse_tick as f32;
    for i in 0..count {
        let x = x0 + i as f32 * step;
        if let Some((tc, ty, th)) = track_col {
            if let Some(tb) = solid_brush(ctx, tc) {
                unsafe {
                    ctx.FillRoundedRectangle(
                        &windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: x, top: ty, right: x + bar_w, bottom: ty + th },
                            radiusX: bar_w * 0.5,
                            radiusY: bar_w * 0.5,
                        },
                        &tb,
                    );
                }
            }
        }
        let level = if live {
            let b_idx = (i * 12 / count.max(1)).min(11);
            p.audio.bands[b_idx].clamp(0.18, 1.0)
        } else {
            // 静默态保持设计稿同款自然错落的精致波峰（不死板一字排平，也不乱抖耗电）
            const REST: [f32; 7] = [0.42, 0.78, 0.56, 0.92, 0.48, 0.68, 0.36];
            let base = REST[i % REST.len()];
            (base + (tick * 0.25 + i as f32 * 0.7).sin() * 0.04).clamp(0.2, 1.0)
        };
        let h = min_h + level * (max_h - min_h);
        let top = if bottom_aligned { bottom_y - h } else { center_y - h * 0.5 };
        if let Some(bb) = solid_brush(ctx, bar_col) {
            unsafe {
                ctx.FillRoundedRectangle(
                    &windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F { left: x, top, right: x + bar_w, bottom: top + h },
                        radiusX: bar_w * 0.5,
                        radiusY: bar_w * 0.5,
                    },
                    &bb,
                );
            }
        }
    }
}
