// 精密实体微型仪表与各流派左端核心徽标原语（100% 原生矢量 Direct2D，零堆分配）
// 包含：CPU 刻度尺/弧环、GPU 真实温度可动指针弧表、SSD 活跃点阵/微标尺与 9 款专属左端表冠/镜头核心。

use std::f32::consts::PI;
use windows::Win32::Graphics::Direct2D::Common::{D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{ID2D1DeviceContext, D2D1_ELLIPSE, D2D1_ROUNDED_RECT};

use crate::render::resources::{solid_brush, SharedStrokes};
use crate::theme::palette::{Rgba, ThemePalette};
use crate::theme::ThemePreset;

/// 1. CPU 实时微型仪表（随真实占用率驱动：刻度尺 / 精密弧环 / 微光槽）
pub fn draw_cpu_gauge(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    rect: D2D_RECT_F,
    usage_pct: f32,
    preset: ThemePreset,
    palette: &ThemePalette,
) {
    let ratio = (usage_pct / 100.0).clamp(0.02, 1.0);
    match preset {
        ThemePreset::MechaAmber | ThemePreset::BraunCeramic => {
            draw_tick_ruler(ctx, rect, ratio, 16, palette.accent, palette.track_bg);
        }
        ThemePreset::LiquidSplit | ThemePreset::SwissHorology | ThemePreset::WedgwoodPorcelain => {
            let cx = (rect.left + rect.right) * 0.5;
            let cy = (rect.top + rect.bottom) * 0.5;
            let r = ((rect.right - rect.left).min(rect.bottom - rect.top) * 0.44).clamp(5.0, 12.0);
            draw_arc_ring(ctx, strokes, cx, cy, r, ratio, palette.accent, palette.track_bg);
        }
        _ => {
            // 极简发光线性微槽（灯管 / 翡翠 / 洞石 / 胡桃木）
            let mid_y = (rect.top + rect.bottom) * 0.5;
            let w = (rect.right - rect.left).max(8.0);
            unsafe {
                if let Some(bg) = solid_brush(ctx, palette.track_bg) {
                    ctx.DrawLine(
                        D2D_POINT_2F { x: rect.left, y: mid_y },
                        D2D_POINT_2F { x: rect.right, y: mid_y },
                        &bg,
                        2.0,
                        &strokes.round,
                    );
                }
                let fill_x = rect.left + (w * ratio).max(4.0);
                if let Some(fg) = solid_brush(ctx, palette.accent) {
                    ctx.DrawLine(
                        D2D_POINT_2F { x: rect.left, y: mid_y },
                        D2D_POINT_2F { x: fill_x, y: mid_y },
                        &fg,
                        2.2,
                        &strokes.round,
                    );
                }
            }
        }
    }
}

/// 2. GPU 真实温度可动指针弧表（30°C ~ 95°C 实时偏转指针角度）
pub fn draw_gpu_temp_dial(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    rect: D2D_RECT_F,
    temp_c: Option<f32>,
    preset: ThemePreset,
    palette: &ThemePalette,
) {
    let t = temp_c.unwrap_or(45.0);
    let norm = ((t - 28.0) / 67.0).clamp(0.05, 1.0);
    let cx = (rect.left + rect.right) * 0.5;

    match preset {
        ThemePreset::MechaAmber | ThemePreset::VacuumTube | ThemePreset::BraunCeramic | ThemePreset::SwissHorology => {
            // 经典扇形弧表 + 细密分度刻度 + 随温度偏转的精密指针
            let cy = rect.bottom + 3.5;
            let r = ((rect.right - rect.left) * 0.44).clamp(11.0, 22.0);
            let start_ang = -PI * 0.84;
            let end_ang = -PI * 0.16;
            let cur_ang = start_ang + (end_ang - start_ang) * norm;

            // 分度刻度
            if let Some(tick_b) = solid_brush(ctx, palette.text_muted.with_alpha(0.55)) {
                for i in 0..=10 {
                    let a = start_ang + (end_ang - start_ang) * (i as f32 / 10.0);
                    let r1 = r - if i % 5 == 0 { 3.5 } else { 2.0 };
                    let p1 = D2D_POINT_2F { x: cx + r1 * a.cos(), y: cy + r1 * a.sin() };
                    let p2 = D2D_POINT_2F { x: cx + r * a.cos(), y: cy + r * a.sin() };
                    unsafe { ctx.DrawLine(p1, p2, &tick_b, 0.85, None); }
                }
            }
            // 活跃弧段
            let hot_col = if preset == ThemePreset::SwissHorology { palette.accent } else { palette.warn };
            draw_arc_segment(ctx, strokes, cx, cy, r - 1.5, start_ang, cur_ang, 1.8, hot_col);

            // 可动实心指针（瑞士制表为烤蓝钢针，其余为琥珀/暖橘针）
            let needle_col = if preset == ThemePreset::SwissHorology {
                Rgba::from_rgb(38, 86, 146, 1.0)
            } else {
                palette.accent
            };
            if let Some(nb) = solid_brush(ctx, needle_col) {
                let tip = D2D_POINT_2F {
                    x: cx + (r - 1.0) * cur_ang.cos(),
                    y: cy + (r - 1.0) * cur_ang.sin(),
                };
                unsafe {
                    ctx.DrawLine(D2D_POINT_2F { x: cx, y: cy - 2.0 }, tip, &nb, 1.4, &strokes.round);
                    ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy - 2.0 }, radiusX: 1.6, radiusY: 1.6 },
                        &nb,
                    );
                }
            }
        }
        ThemePreset::LiquidSplit | ThemePreset::TravertineVilla => {
            let cy = (rect.top + rect.bottom) * 0.5;
            let r = ((rect.right - rect.left).min(rect.bottom - rect.top) * 0.44).clamp(6.0, 12.0);
            draw_arc_ring(ctx, strokes, cx, cy, r, norm, palette.warn, palette.track_bg);
        }
        _ => {
            // 翡翠/瓷蓝/胡桃木：细腻微弧波纹
            let mid_y = (rect.top + rect.bottom) * 0.5;
            let w = (rect.right - rect.left).max(12.0);
            let h = (rect.bottom - rect.top).max(6.0) * 0.42;
            if let Some(b) = solid_brush(ctx, palette.accent) {
                let mut prev = D2D_POINT_2F { x: rect.left, y: mid_y + h * 0.4 };
                for i in 1..=8 {
                    let u = i as f32 / 8.0;
                    let y = mid_y + ((u * 4.2 + norm * 2.0).sin() * 0.55 - norm * 0.25) * h;
                    let pt = D2D_POINT_2F { x: rect.left + u * w, y };
                    unsafe { ctx.DrawLine(prev, pt, &b, 1.35, &strokes.round); }
                    prev = pt;
                }
            }
        }
    }
}

/// 3. SSD 实时活跃度微图表（点阵 LED 矩阵 / 精密迷你柱状 / 标尺）
pub fn draw_ssd_activity_gauge(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    rect: D2D_RECT_F,
    total_kbps: f32,
    tick: u32,
    preset: ThemePreset,
    palette: &ThemePalette,
) {
    // 对数映射 0 ~ 200 MB/s 到 0.15 ~ 1.0，即便微读写也能看到细腻跳动
    let level = ((total_kbps.max(0.0) + 1.0).log10() / 5.4).clamp(0.14, 1.0);
    match preset {
        ThemePreset::MechaAmber | ThemePreset::VacuumTube => {
            // 3 行 × 11 列科幻微型 LED 点阵热力块
            const COLS: usize = 11;
            const ROWS: usize = 3;
            let cw = (rect.right - rect.left) / COLS as f32;
            let rh = (rect.bottom - rect.top) / ROWS as f32;
            for c in 0..COLS {
                let wave = (((c as u32 + tick) % 5) as f32 * 0.18 + level).clamp(0.1, 1.0);
                let lit_rows = ((wave * ROWS as f32).round() as usize).clamp(1, ROWS);
                for r in 0..ROWS {
                    let from_bot = ROWS - 1 - r;
                    let lit = from_bot < lit_rows && c <= (level * COLS as f32) as usize + 2;
                    let col = if lit { palette.accent.with_alpha(0.90) } else { palette.track_bg };
                    if let Some(b) = solid_brush(ctx, col) {
                        let cell = D2D_RECT_F {
                            left: rect.left + c as f32 * cw + 0.8,
                            top: rect.top + r as f32 * rh + 0.8,
                            right: rect.left + (c + 1) as f32 * cw - 0.8,
                            bottom: rect.top + (r + 1) as f32 * rh - 0.8,
                        };
                        unsafe { ctx.FillRectangle(&cell, &b); }
                    }
                }
            }
        }
        _ => {
            // 精密竖柱微频谱 / 标尺
            const BARS: usize = 8;
            let step = (rect.right - rect.left) / BARS as f32;
            let max_h = (rect.bottom - rect.top).max(4.0);
            for i in 0..BARS {
                let jitter = 0.35 + 0.65 * (((i * 3 + tick as usize) % 7) as f32 / 6.0);
                let bh = (max_h * level * jitter).clamp(2.0, max_h);
                let x = rect.left + (i as f32 + 0.5) * step;
                let col = if i % 3 == 0 { palette.accent } else { palette.text_muted.with_alpha(0.75) };
                if let Some(b) = solid_brush(ctx, col) {
                    unsafe {
                        ctx.DrawLine(
                            D2D_POINT_2F { x, y: rect.bottom },
                            D2D_POINT_2F { x, y: rect.bottom - bh },
                            &b,
                            1.5,
                            &strokes.round,
                        );
                    }
                }
            }
        }
    }
}

/// 4. 各流派左端专属实体核心徽标（红宝石光学镜头 / 博朗物理橙钮 / 瑞士切面红宝 / 意式古铜灯芯）
pub fn draw_theme_core_badge(
    ctx: &ID2D1DeviceContext,
    rect: D2D_RECT_F,
    preset: ThemePreset,
    tick: u32,
    palette: &ThemePalette,
) {
    let cx = (rect.left + rect.right) * 0.5;
    let cy = (rect.top + rect.bottom) * 0.5;
    let r = ((rect.right - rect.left).min(rect.bottom - rect.top) * 0.46).clamp(8.0, 18.0);
    let pulse = if tick % 2 == 0 { 0.0 } else { 0.45 };

    unsafe {
        // 外框托座（金属圈 / 陶瓷凸键 / 鎏金托）
        let (ring_col, core_col, spec_col) = match preset {
            ThemePreset::BraunCeramic => (
                Rgba::from_rgb(248, 246, 240, 1.0),
                Rgba::from_rgb(228, 86, 44, 1.0),
                Rgba::from_rgb(255, 224, 200, 0.85),
            ),
            ThemePreset::SwissHorology => (
                Rgba::from_rgb(206, 204, 198, 1.0),
                Rgba::from_rgb(186, 28, 56, 1.0),
                Rgba::from_rgb(255, 220, 232, 0.90),
            ),
            ThemePreset::WedgwoodPorcelain => (
                Rgba::from_rgb(208, 174, 108, 1.0),
                Rgba::from_rgb(218, 92, 74, 1.0),
                Rgba::from_rgb(255, 236, 224, 0.88),
            ),
            ThemePreset::TravertineVilla => (
                Rgba::from_rgb(102, 68, 44, 1.0),
                Rgba::from_rgb(218, 72, 54, 1.0),
                Rgba::from_rgb(255, 220, 204, 0.90),
            ),
            ThemePreset::EuropeanWalnut => (
                Rgba::from_rgb(214, 174, 104, 0.92),
                Rgba::from_rgb(176, 46, 40, 1.0),
                Rgba::from_rgb(255, 234, 210, 0.85),
            ),
            _ => (
                Rgba::from_rgb(76, 80, 88, 0.90),
                Rgba::from_rgb(228, 52, 46, 1.0),
                Rgba::from_rgb(255, 208, 198, 0.92),
            ),
        };

        // 底座外圈阴影与边框
        if let Some(bg) = solid_brush(ctx, ring_col) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &bg);
        }
        if let Some(bd) = solid_brush(ctx, palette.border_top.with_alpha(0.65)) {
            ctx.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &bd, 1.1, None);
        }

        // 内凹暗槽（深色光学镜头深度感）
        let inner_r = r * if preset == ThemePreset::BraunCeramic { 0.42 } else { 0.68 };
        if preset != ThemePreset::BraunCeramic {
            if let Some(well) = solid_brush(ctx, Rgba::from_rgb(28, 12, 12, 0.85)) {
                ctx.FillEllipse(
                    &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: inner_r + 1.5, radiusY: inner_r + 1.5 },
                    &well,
                );
            }
        }
        // 红宝石/橘红发光核心
        if let Some(halo) = solid_brush(ctx, core_col.with_alpha(0.28)) {
            ctx.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: inner_r + 1.4 + pulse, radiusY: inner_r + 1.4 + pulse },
                &halo,
            );
        }
        if let Some(core) = solid_brush(ctx, core_col) {
            ctx.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: inner_r, radiusY: inner_r },
                &core,
            );
        }
        // 左上光学弧面小高光点
        if let Some(sp) = solid_brush(ctx, spec_col) {
            ctx.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx - inner_r * 0.30, y: cy - inner_r * 0.32 },
                    radiusX: (inner_r * 0.32).max(1.1),
                    radiusY: (inner_r * 0.28).max(1.0),
                },
                &sp,
            );
        }
    }
}

fn draw_tick_ruler(
    ctx: &ID2D1DeviceContext,
    rect: D2D_RECT_F,
    ratio: f32,
    count: usize,
    active_col: Rgba,
    track_col: Rgba,
) {
    let w = (rect.right - rect.left).max(12.0);
    let step = w / count as f32;
    let lit = ((ratio * count as f32).ceil() as usize).clamp(1, count);
    let h = (rect.bottom - rect.top).max(4.0);
    for i in 0..count {
        let x = rect.left + (i as f32 + 0.5) * step;
        let tall = if i % 4 == 0 { h } else { h * 0.62 };
        let col = if i < lit { active_col } else { track_col };
        if let Some(b) = solid_brush(ctx, col) {
            unsafe {
                ctx.DrawLine(
                    D2D_POINT_2F { x, y: rect.bottom },
                    D2D_POINT_2F { x, y: rect.bottom - tall },
                    &b,
                    1.2,
                    None,
                );
            }
        }
    }
}

fn draw_arc_ring(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    cx: f32,
    cy: f32,
    r: f32,
    ratio: f32,
    fg: Rgba,
    bg: Rgba,
) {
    if let Some(b) = solid_brush(ctx, bg) {
        unsafe { ctx.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &b, 1.5, None); }
    }
    let start = -PI * 0.5;
    let end = start + (PI * 2.0 * ratio.clamp(0.06, 0.98));
    draw_arc_segment(ctx, strokes, cx, cy, r, start, end, 1.8, fg);
}

fn draw_arc_segment(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    cx: f32,
    cy: f32,
    r: f32,
    start_ang: f32,
    end_ang: f32,
    width: f32,
    color: Rgba,
) {
    let Some(b) = solid_brush(ctx, color) else { return };
    const STEPS: usize = 16;
    let mut prev = D2D_POINT_2F { x: cx + r * start_ang.cos(), y: cy + r * start_ang.sin() };
    for i in 1..=STEPS {
        let a = start_ang + (end_ang - start_ang) * (i as f32 / STEPS as f32);
        let pt = D2D_POINT_2F { x: cx + r * a.cos(), y: cy + r * a.sin() };
        unsafe { ctx.DrawLine(prev, pt, &b, width, &strokes.round); }
        prev = pt;
    }
}

/// 精巧螺钉头绘制（用于黑钛机甲六角钉与瑞士表框黄金一字槽螺丝）
pub fn draw_micro_screw(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, r: f32, color: Rgba, slotted: bool) {
    unsafe {
        if let Some(bg) = solid_brush(ctx, Rgba::from_rgb(18, 16, 14, 0.65)) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r + 0.6, radiusY: r + 0.6 }, &bg);
        }
        if let Some(head) = solid_brush(ctx, color) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &head);
        }
        if slotted {
            if let Some(slot) = solid_brush(ctx, Rgba::from_rgb(56, 42, 22, 0.78)) {
                ctx.DrawLine(
                    D2D_POINT_2F { x: cx - r * 0.65, y: cy - r * 0.35 },
                    D2D_POINT_2F { x: cx + r * 0.65, y: cy + r * 0.35 },
                    &slot,
                    0.75,
                    None,
                );
            }
        }
    }
}

#[allow(dead_code)]
fn _keep_rr_import(_: D2D1_ROUNDED_RECT) {}
