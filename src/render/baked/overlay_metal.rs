// 金属 / CNC 铝 / 黑钛机甲流派 1:1 实时硬件仪表与原生融合通知覆盖层
// 严格对齐定稿设计图坐标系：FlipClock / LabAcrylic / MechaAmber

use windows::Win32::Graphics::Direct2D::Common::{D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, D2D1_ELLIPSE, D2D1_ROUNDED_RECT,
};

use super::gem_lens::{
    draw_clean_notify_copy, draw_eq_bars, draw_left_lens_overlay, draw_small_arc,
    format_cpu_val, format_gpu_val, format_net_pair, gem_colors_for_notify,
};
use crate::core::stack_text::StackUtf16;
use crate::render::layouts::{IslandHitZones, IslandRenderParams};
use crate::render::primitives::glass_surface::draw_chevron;
use crate::render::resources::{linear_v_brush, solid_brush, SharedStrokes};
use crate::render::text::{AlignH, FontKit};
use crate::theme::palette::Rgba;

/// 02 机械翻页 · 拉丝铝表（权威画布 568 × 154）
pub fn draw_flip_clock(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    p: &IslandRenderParams<'_>,
) -> IslandHitZones {
    let mut hits = IslandHitZones {
        body_rect: D2D_RECT_F { left: 23.0, top: 22.0, right: 545.0, bottom: 108.0 },
        play_pause_rect: D2D_RECT_F { left: 36.0, top: 34.0, right: 100.0, bottom: 96.0 },
        expand_toggle_rect: D2D_RECT_F { left: 220.0, top: 108.0, right: 348.0, bottom: 126.0 },
        ..Default::default()
    };
    draw_left_lens_overlay(ctx, strokes, 68.0, 65.0, 18.2, p);

    if let Some(note) = p.notification {
        let g = gem_colors_for_notify(note, p.notify_privacy_mode);
        // 中央 4 格翻页窗翻转合体为一整块宽幅双叶机械黑屏（带折页中缝、左右合页扣与左翡翠立柱）
        let scr = rect(120.0, 36.0, 436.0, 94.0);
        draw_flip_panel_shell(ctx, scr, 7.0);
        if let Some(bar) = solid_brush(ctx, g.dot) {
            unsafe {
                ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: rect(131.0, 44.0, 133.8, 86.0), radiusX: 1.4, radiusY: 1.4 },
                    &bar,
                );
            }
        }
        let (title, body) = note.display_lines(p.notify_privacy_mode);
        fonts.draw_str(ctx, &fonts.title_zh, &title, rect(142.0, 41.0, 426.0, 63.0), Rgba::from_rgb(242, 245, 248, 0.98), AlignH::Left);
        fonts.draw_str(ctx, &fonts.body_zh, &body, rect(142.0, 66.0, 426.0, 88.0), Rgba::from_rgb(185, 194, 206, 0.94), AlignH::Left);

        // 右凹槽立体倒角深黑机械物理按压键「查看」
        let btn = rect(454.0, 38.0, 514.0, 92.0);
        draw_metal_keycap(ctx, btn, g.dot);
        fonts.draw_str(ctx, &fonts.title_zh, "查看", rect(456.0, 58.0, 512.0, 86.0), Rgba::from_rgb(241, 244, 247, 0.98), AlignH::Center);
        hits.notify_action_rect = Some(hits.body_rect);
        hits.expand_toggle_rect = btn;
        return hits;
    }

    // 常驻态：冲压格间细凹线（左暗右亮工业冲压细节）
    for &gx in &[184.0f32, 268.0, 364.0] {
        if let Some(d) = solid_brush(ctx, Rgba::from_rgb(158, 165, 174, 0.62)) {
            unsafe { ctx.DrawLine(D2D_POINT_2F { x: gx, y: 34.0 }, D2D_POINT_2F { x: gx, y: 96.0 }, &d, 0.8, None); }
        }
        if let Some(l) = solid_brush(ctx, Rgba::from_rgb(246, 248, 250, 0.65)) {
            unsafe { ctx.DrawLine(D2D_POINT_2F { x: gx + 1.0, y: 34.0 }, D2D_POINT_2F { x: gx + 1.0, y: 96.0 }, &l, 0.8, None); }
        }
    }

    let lbl_col = Rgba::from_rgb(93, 100, 109, 0.96);
    fonts.draw_str(ctx, &fonts.label_xs, "CPU", rect(122.0, 31.0, 166.0, 43.0), lbl_col, AlignH::Left);
    fonts.draw_str(ctx, &fonts.label_xs, "GPU", rect(193.0, 31.0, 240.0, 43.0), lbl_col, AlignH::Left);
    fonts.draw_str(ctx, &fonts.label_xs, "SSD", rect(277.0, 31.0, 326.0, 43.0), lbl_col, AlignH::Left);
    fonts.draw_str(ctx, &fonts.label_xs, "NET", rect(373.0, 31.0, 420.0, 43.0), lbl_col, AlignH::Left);

    let mut buf = StackUtf16::<16>::new();
    let m = p.metrics;
    let white = Rgba::from_rgb(241, 244, 247, 0.98);

    // 1. CPU 翻页窗（120, 44, 56x51）
    let _ = format_cpu_val(p, &mut buf);
    draw_single_flip_cell(ctx, fonts, rect(120.0, 44.0, 176.0, 95.0), buf.as_slice(), white, false);

    // 2. GPU 翻页窗（192, 44, 68x51）+ 底部精密微橘铜标尺
    let gpu_col = if m.gpu_temp_c.is_some_and(|t| t >= p.warn_c) {
        p.palette.temp_color(m.gpu_temp_c, p.warn_c, p.crit_c)
    } else {
        white
    };
    let _ = format_gpu_val(p, &mut buf, white);
    draw_single_flip_cell(ctx, fonts, rect(192.0, 44.0, 260.0, 95.0), buf.as_slice(), gpu_col, true);

    // 3. SSD 翻页窗（276, 44, 80x51）
    buf.clear();
    buf.push_rate_compact(m.disk_read_kbps + m.disk_write_kbps);
    draw_single_flip_cell(ctx, fonts, rect(276.0, 44.0, 356.0, 95.0), buf.as_slice(), white, false);
    hits.ssd_rect = rect(274.0, 32.0, 358.0, 98.0);

    // 4. NET 上下两格微翻页黑槽（372, 44 / 71.5）
    let mut up_b = StackUtf16::<16>::new();
    let mut dn_b = StackUtf16::<16>::new();
    format_net_pair(p, &mut up_b, &mut dn_b);
    draw_mini_black_slot(ctx, rect(372.0, 44.0, 432.0, 67.5), Rgba::from_rgb(39, 42, 48, 1.0), Rgba::from_rgb(23, 25, 29, 1.0));
    draw_mini_black_slot(ctx, rect(372.0, 71.5, 432.0, 95.0), Rgba::from_rgb(31, 34, 39, 1.0), Rgba::from_rgb(18, 20, 24, 1.0));
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, up_b.as_slice(), rect(374.0, 45.0, 430.0, 66.5), Rgba::from_rgb(136, 186, 237, 0.98), AlignH::Center);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, dn_b.as_slice(), rect(374.0, 72.5, 430.0, 94.0), white, AlignH::Center);
    hits.net_rect = rect(370.0, 32.0, 434.0, 98.0);

    // 5. 右侧独立黑玻璃音频槽 + 6 根暖钨丝发光竖条
    draw_mini_black_slot(ctx, rect(454.0, 40.0, 514.0, 95.0), Rgba::from_rgb(27, 30, 35, 1.0), Rgba::from_rgb(14, 16, 19, 1.0));
    draw_eq_bars(
        ctx, 463.0, 68.0, 7.6, 3.0, 12.0, 36.0, 6, false, 0.0, p,
        Rgba::from_rgb(242, 199, 142, 0.96),
        Some((Rgba::from_rgb(42, 40, 37, 0.95), 46.0, 44.0)),
    );
    hits
}

/// 03 实验室铝 · 阶梯亚克力（权威画布 560 × 154）
pub fn draw_lab_acrylic(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    p: &IslandRenderParams<'_>,
) -> IslandHitZones {
    let mut hits = IslandHitZones {
        body_rect: D2D_RECT_F { left: 53.0, top: 23.0, right: 524.0, bottom: 107.0 },
        play_pause_rect: D2D_RECT_F { left: 54.0, top: 43.0, right: 102.0, bottom: 91.0 },
        expand_toggle_rect: D2D_RECT_F { left: 448.0, top: 102.0, right: 492.0, bottom: 124.0 },
        ..Default::default()
    };
    draw_left_lens_overlay(ctx, strokes, 78.0, 67.0, 15.4, p);

    let text_main = Rgba::from_rgb(24, 25, 27, 0.96);
    let text_muted = Rgba::from_rgb(119, 120, 121, 0.92);
    let cobalt = Rgba::from_rgb(54, 103, 214, 0.98);

    if let Some(note) = p.notification {
        let g = gem_colors_for_notify(note, p.notify_privacy_mode);
        draw_clean_notify_copy(
            ctx, fonts, 158.0, 46.0, 424.0, note, p.notify_privacy_mode,
            text_main, Rgba::from_rgb(70, 72, 76, 0.92), g.dot,
        );
        // 右侧凹陷方形冰块腔体化身实体磨砂按键「查看」+ 右上翡翠微灯
        let btn = rect(438.0, 45.0, 498.0, 89.0);
        if let Some(fill) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.72)) {
            unsafe { ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: btn, radiusX: 7.0, radiusY: 7.0 }, &fill); }
        }
        if let Some(bd) = solid_brush(ctx, Rgba::from_rgb(120, 122, 126, 0.30)) {
            unsafe { ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: btn, radiusX: 7.0, radiusY: 7.0 }, &bd, 1.0, None); }
        }
        if let Some(dot) = solid_brush(ctx, g.dot) {
            unsafe { ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: 487.0, y: 54.0 }, radiusX: 2.6, radiusY: 2.6 }, &dot); }
        }
        fonts.draw_str(ctx, &fonts.title_zh, "查看", btn, g.accent_light, AlignH::Center);
        hits.notify_action_rect = Some(hits.body_rect);
        hits.expand_toggle_rect = btn;
        return hits;
    }

    let mut buf = StackUtf16::<16>::new();
    let m = p.metrics;

    // CPU + 极简蓝色细条
    let _ = format_cpu_val(p, &mut buf);
    fonts.draw_str(ctx, &fonts.label_xs, "CPU", rect(158.0, 44.0, 194.0, 58.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(158.0, 60.0, 206.0, 80.0), text_main, AlignH::Left);
    draw_rounded_bar(ctx, 158.0, 88.0, 46.0, 2.4, Rgba::from_rgb(213, 215, 218, 1.0));
    draw_rounded_bar(ctx, 158.0, 88.0, (46.0 * m.cpu_usage_pct / 100.0).clamp(6.0, 46.0), 2.4, cobalt);

    // GPU + 12 枚微圆点阵
    let gpu_col = format_gpu_val(p, &mut buf, text_main);
    fonts.draw_str(ctx, &fonts.label_xs, "GPU", rect(226.0, 44.0, 260.0, 58.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(226.0, 60.0, 276.0, 80.0), gpu_col, AlignH::Left);
    let lit_dots = (((m.gpu_temp_c.unwrap_or(46.0) - 25.0) / 65.0) * 12.0).clamp(2.0, 12.0) as usize;
    for i in 0..12 {
        let c = if i < lit_dots { Rgba::from_rgb(220, 102, 57, 0.96) } else { Rgba::from_rgb(213, 198, 188, 0.92) };
        if let Some(b) = solid_brush(ctx, c) {
            unsafe { ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: 227.5 + i as f32 * 4.5, y: 89.0 }, radiusX: 1.45, radiusY: 1.45 }, &b); }
        }
    }

    // SSD + 16 根极细竖刻度
    buf.clear();
    let ssd_tot = m.disk_read_kbps + m.disk_write_kbps;
    buf.push_rate_compact(ssd_tot);
    fonts.draw_str(ctx, &fonts.label_xs, "SSD", rect(298.0, 44.0, 334.0, 58.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(298.0, 60.0, 358.0, 80.0), text_main, AlignH::Left);
    let lit_t = ((ssd_tot / 2048.0).clamp(0.25, 1.0) * 14.0) as usize;
    for i in 0..16 {
        let c = if i < lit_t.max(5) { Rgba::from_rgb(74, 78, 85, 0.95) } else { Rgba::from_rgb(197, 199, 203, 0.90) };
        draw_rounded_bar(ctx, 298.0 + i as f32 * 3.2, 85.0, 1.4, 7.0, c);
    }
    hits.ssd_rect = rect(294.0, 34.0, 362.0, 100.0);

    // NET 双行
    let mut up_b = StackUtf16::<16>::new();
    let mut dn_b = StackUtf16::<16>::new();
    format_net_pair(p, &mut up_b, &mut dn_b);
    fonts.draw_str(ctx, &fonts.label_xs, "NET", rect(368.0, 44.0, 404.0, 58.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, up_b.as_slice(), rect(368.0, 60.0, 428.0, 76.0), cobalt, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, dn_b.as_slice(), rect(368.0, 77.0, 428.0, 93.0), text_main, AlignH::Left);
    hits.net_rect = rect(364.0, 34.0, 430.0, 100.0);

    // 右侧凹陷方形冰块腔体声波（底部锚定）
    draw_eq_bars(
        ctx, 445.0, 67.0, 7.2, 2.6, 10.0, 31.0, 7, true, 84.0, p,
        Rgba::from_rgb(70, 74, 81, 0.94),
        Some((Rgba::from_rgb(90, 94, 100, 0.16), 50.0, 34.0)),
    );
    hits
}

/// 06 黑钛机甲 · 熔岩琥珀（权威画布 580 × 142）
pub fn draw_mecha_amber(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    p: &IslandRenderParams<'_>,
) -> IslandHitZones {
    let mut hits = IslandHitZones {
        body_rect: D2D_RECT_F { left: 22.0, top: 28.0, right: 558.0, bottom: 108.0 },
        play_pause_rect: D2D_RECT_F { left: 72.0, top: 48.0, right: 110.0, bottom: 88.0 },
        ..Default::default()
    };
    draw_left_lens_overlay(ctx, strokes, 91.0, 68.0, 11.0, p);

    let text_main = Rgba::from_rgb(243, 245, 247, 0.98);
    let text_muted = Rgba::from_rgb(140, 144, 153, 0.92);
    let amber = Rgba::from_rgb(245, 178, 99, 0.98);

    if let Some(note) = p.notification {
        let g = gem_colors_for_notify(note, p.notify_privacy_mode);
        if let Some(bar) = solid_brush(ctx, g.dot) {
            unsafe {
                ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: rect(142.0, 51.0, 144.8, 86.0), radiusX: 1.4, radiusY: 1.4 },
                    &bar,
                );
            }
        }
        let (title, body) = note.display_lines(p.notify_privacy_mode);
        fonts.draw_str(ctx, &fonts.title_zh, &title, rect(154.0, 48.0, 448.0, 69.0), text_main, AlignH::Left);
        fonts.draw_str(ctx, &fonts.body_zh, &body, rect(154.0, 69.0, 448.0, 90.0), Rgba::from_rgb(182, 189, 200, 0.94), AlignH::Left);

        // 右斜切尾舱实体压感战术「查看」微键
        let btn = rect(474.0, 51.0, 526.0, 85.0);
        draw_mini_black_slot(ctx, btn, Rgba::from_rgb(46, 50, 58, 0.98), Rgba::from_rgb(26, 29, 34, 0.98));
        fonts.draw_str(ctx, &fonts.title_zh, "查看", btn, g.accent_dark, AlignH::Center);
        hits.notify_action_rect = Some(hits.body_rect);
        hits.expand_toggle_rect = btn;
        return hits;
    }

    let mut buf = StackUtf16::<16>::new();
    let m = p.metrics;

    // CPU + 15 颗暖金点阵 LED 条
    let _ = format_cpu_val(p, &mut buf);
    fonts.draw_str(ctx, &fonts.label_xs, "CPU", rect(136.0, 47.0, 164.0, 64.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(163.0, 46.0, 204.0, 65.0), text_main, AlignH::Left);
    let cpu_lit = ((m.cpu_usage_pct / 100.0) * 15.0).clamp(2.0, 15.0) as usize;
    for i in 0..15 {
        let c = if i < cpu_lit { Rgba::from_rgb(244, 173, 94, 0.96) } else { Rgba::from_rgb(74, 59, 43, 0.62) };
        draw_rounded_bar(ctx, 136.0 + i as f32 * 4.2, 77.0, 2.4, 5.0, c);
    }

    // GPU + 弧形机械刻度仪表盘与发光竖指针
    let gpu_col = format_gpu_val(p, &mut buf, text_main);
    fonts.draw_str(ctx, &fonts.label_xs, "GPU", rect(212.0, 47.0, 240.0, 64.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(239.0, 46.0, 280.0, 65.0), gpu_col, AlignH::Left);
    draw_small_arc(ctx, strokes, 242.0, 114.0, 36.0, -138.0, -42.0, Rgba::from_rgb(232, 157, 76, 0.85), 1.3, true);
    let gpu_idx = (((m.gpu_temp_c.unwrap_or(46.0) - 25.0) / 65.0) * 14.0).clamp(2.0, 14.0) as usize;
    for i in 0..=14 {
        let deg = -140.0 + i as f32 * 7.2;
        let rad = deg.to_radians();
        let r1 = 36.0;
        let r2 = if i % 7 == 0 { 30.5 } else { 32.8 };
        let c = if i <= gpu_idx { Rgba::from_rgb(242, 168, 88, 0.95) } else { Rgba::from_rgb(109, 91, 71, 0.72) };
        if let Some(b) = solid_brush(ctx, c) {
            unsafe {
                ctx.DrawLine(
                    D2D_POINT_2F { x: 242.0 + rad.cos() * r1, y: 114.0 + rad.sin() * r1 },
                    D2D_POINT_2F { x: 242.0 + rad.cos() * r2, y: 114.0 + rad.sin() * r2 },
                    &b,
                    if i % 7 == 0 { 1.1 } else { 0.75 },
                    None,
                );
            }
        }
    }
    if let Some(needle) = solid_brush(ctx, Rgba::from_rgb(255, 227, 186, 0.98)) {
        let nr = (-140.0 + gpu_idx as f32 * 7.2).to_radians();
        unsafe {
            ctx.DrawLine(
                D2D_POINT_2F { x: 242.0 + nr.cos() * 38.0, y: 114.0 + nr.sin() * 38.0 },
                D2D_POINT_2F { x: 242.0 + nr.cos() * 29.0, y: 114.0 + nr.sin() * 29.0 },
                &needle,
                1.5,
                Some(&strokes.round),
            );
        }
    }

    // SSD + 3x14 琥珀 LED 点阵矩阵
    buf.clear();
    let ssd_tot = m.disk_read_kbps + m.disk_write_kbps;
    buf.push_rate_compact(ssd_tot);
    fonts.draw_str(ctx, &fonts.label_xs, "SSD", rect(288.0, 47.0, 314.0, 64.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(314.0, 46.0, 368.0, 65.0), text_main, AlignH::Left);
    const MAT: [u8; 14] = [3, 3, 2, 1, 2, 3, 2, 1, 1, 2, 1, 1, 1, 1];
    let active_cols = ((ssd_tot / 1024.0).clamp(0.3, 1.0) * 12.0) as usize;
    for (c_idx, &lv) in MAT.iter().enumerate() {
        for r in 0..3u8 {
            let lit = (3 - r) <= lv && c_idx < active_cols.max(5);
            let col = if lit { Rgba::from_rgb(240, 168, 91, 0.94) } else { Rgba::from_rgb(69, 58, 47, 0.48) };
            draw_rounded_bar(ctx, 288.0 + c_idx as f32 * 4.1, 73.0 + r as f32 * 3.4, 2.3, 2.2, col);
        }
    }
    hits.ssd_rect = rect(284.0, 38.0, 368.0, 98.0);

    // NET 双行（琥珀上行 + 冷白下行）
    let mut up_b = StackUtf16::<16>::new();
    let mut dn_b = StackUtf16::<16>::new();
    format_net_pair(p, &mut up_b, &mut dn_b);
    fonts.draw_str(ctx, &fonts.label_xs, "NET", rect(376.0, 47.0, 402.0, 64.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, up_b.as_slice(), rect(400.0, 47.0, 456.0, 64.0), amber, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, dn_b.as_slice(), rect(398.0, 68.0, 456.0, 86.0), text_main, AlignH::Left);
    hits.net_rect = rect(374.0, 38.0, 458.0, 98.0);

    // 右侧斜切尾舱琥珀光柱 + 展开箭
    draw_eq_bars(ctx, 476.0, 68.0, 5.4, 2.6, 9.0, 26.0, 6, false, 0.0, p, Rgba::from_rgb(236, 164, 82, 0.96), None);
    draw_chevron(ctx, strokes, 521.0, 68.0, 4.2, true, Rgba::from_rgb(229, 176, 117, 0.94));
    hits.expand_toggle_rect = rect(508.0, 50.0, 538.0, 86.0);
    hits
}

#[inline]
fn rect(l: f32, t: f32, r: f32, b: f32) -> D2D_RECT_F {
    D2D_RECT_F { left: l, top: t, right: r, bottom: b }
}

#[inline]
fn draw_rounded_bar(ctx: &ID2D1DeviceContext, x: f32, y: f32, w: f32, h: f32, col: Rgba) {
    if let Some(b) = solid_brush(ctx, col) {
        let r = (w.min(h) * 0.5).max(0.4);
        unsafe {
            ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rect(x, y, x + w, y + h), radiusX: r, radiusY: r }, &b);
        }
    }
}

/// 机械翻页双叶片黑底壳（深凹阴影槽 + 上下双叶片 + 叠页底边 + 左右不锈钢合页扣）
fn draw_flip_panel_shell(ctx: &ID2D1DeviceContext, r: D2D_RECT_F, radius: f32) {
    let mid_y = (r.top + r.bottom) * 0.5;
    if let Some(outer) = solid_brush(ctx, Rgba::from_rgb(125, 132, 140, 0.52)) {
        unsafe {
            ctx.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: rect(r.left - 1.5, r.top - 1.5, r.right + 1.5, r.bottom + 1.5), radiusX: radius + 1.5, radiusY: radius + 1.5 },
                &outer,
            );
        }
    }
    if let Some(bg) = solid_brush(ctx, Rgba::from_rgb(11, 12, 14, 1.0)) {
        unsafe { ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r, radiusX: radius, radiusY: radius }, &bg); }
    }
    let top_leaf = rect(r.left + 1.5, r.top + 1.5, r.right - 1.5, mid_y - 0.6);
    if let Some(tb) = linear_v_brush(ctx, top_leaf.top, top_leaf.bottom, Rgba::from_rgb(39, 42, 48, 1.0), Rgba::from_rgb(23, 25, 29, 1.0)) {
        unsafe { ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: top_leaf, radiusX: radius - 1.5, radiusY: radius - 1.5 }, &tb); }
    }
    let bot_leaf = rect(r.left + 1.5, mid_y + 0.8, r.right - 1.5, r.bottom - 3.0);
    if let Some(bb) = linear_v_brush(ctx, bot_leaf.top, bot_leaf.bottom, Rgba::from_rgb(31, 34, 39, 1.0), Rgba::from_rgb(18, 20, 24, 1.0)) {
        unsafe { ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: bot_leaf, radiusX: radius - 1.5, radiusY: radius - 1.5 }, &bb); }
    }
    if let Some(stack) = solid_brush(ctx, Rgba::from_rgb(53, 56, 62, 1.0)) {
        unsafe { ctx.DrawLine(D2D_POINT_2F { x: r.left + 5.0, y: r.bottom - 1.5 }, D2D_POINT_2F { x: r.right - 5.0, y: r.bottom - 1.5 }, &stack, 1.0, None); }
    }
    if let Some(hinge) = solid_brush(ctx, Rgba::from_rgb(99, 105, 114, 0.96)) {
        unsafe {
            ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rect(r.left + 1.5, mid_y - 4.0, r.left + 3.9, mid_y + 4.0), radiusX: 1.0, radiusY: 1.0 }, &hinge);
            ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rect(r.right - 3.9, mid_y - 4.0, r.right - 1.5, mid_y + 4.0), radiusX: 1.0, radiusY: 1.0 }, &hinge);
        }
    }
    if let Some(rim) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.50)) {
        unsafe {
            ctx.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: rect(r.left - 0.5, r.top - 0.5, r.right + 0.5, r.bottom + 0.5), radiusX: radius + 0.5, radiusY: radius + 0.5 },
                &rim,
                0.8,
                None,
            );
        }
    }
}

/// 单个机械翻页大字窗（先绘大字再叠加半透明机械中缝，呈现物理翻页真实感）
fn draw_single_flip_cell(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    r: D2D_RECT_F,
    val: &[u16],
    val_col: Rgba,
    with_gpu_scale: bool,
) {
    draw_flip_panel_shell(ctx, r, 6.0);
    let mid_y = (r.top + r.bottom) * 0.5;
    let text_r = if with_gpu_scale {
        rect(r.left + 3.0, r.top + 1.0, r.right - 3.0, r.bottom - 7.0)
    } else {
        rect(r.left + 3.0, r.top + 1.0, r.right - 3.0, r.bottom - 2.0)
    };
    fonts.draw_utf16_tnum(ctx, &fonts.value_flip, val, text_r, val_col, AlignH::Center);
    // 物理翻页暗裂隙
    if let Some(split) = solid_brush(ctx, Rgba::from_rgb(8, 9, 11, 0.72)) {
        unsafe { ctx.DrawLine(D2D_POINT_2F { x: r.left + 1.5, y: mid_y }, D2D_POINT_2F { x: r.right - 1.5, y: mid_y }, &split, 1.25, None); }
    }
    if with_gpu_scale {
        for i in 0..19 {
            let x = r.left + 5.0 + i as f32 * 3.05;
            let is_mid = i == 9;
            let h = if is_mid { 6.5 } else if i % 3 == 0 { 4.2 } else { 2.6 };
            let c = if is_mid { Rgba::from_rgb(232, 122, 62, 0.98) } else { Rgba::from_rgb(160, 120, 90, 0.76) };
            if let Some(b) = solid_brush(ctx, c) {
                unsafe { ctx.DrawLine(D2D_POINT_2F { x, y: r.bottom - 3.0 - h }, D2D_POINT_2F { x, y: r.bottom - 3.0 }, &b, if is_mid { 1.35 } else { 0.85 }, None); }
            }
        }
    }
}

fn draw_mini_black_slot(ctx: &ID2D1DeviceContext, r: D2D_RECT_F, top_c: Rgba, bot_c: Rgba) {
    if let Some(fill) = linear_v_brush(ctx, r.top, r.bottom, top_c, bot_c) {
        unsafe { ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r, radiusX: 5.5, radiusY: 5.5 }, &fill); }
    }
    if let Some(bd) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.16)) {
        unsafe { ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r, radiusX: 5.5, radiusY: 5.5 }, &bd, 0.85, None); }
    }
}

fn draw_metal_keycap(ctx: &ID2D1DeviceContext, r: D2D_RECT_F, dot_col: Rgba) {
    if let Some(well) = solid_brush(ctx, Rgba::from_rgb(14, 16, 19, 1.0)) {
        unsafe { ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r, radiusX: 8.0, radiusY: 8.0 }, &well); }
    }
    let cap = rect(r.left + 2.5, r.top + 2.5, r.right - 2.5, r.bottom - 2.5);
    if let Some(fill) = linear_v_brush(ctx, cap.top, cap.bottom, Rgba::from_rgb(45, 49, 56, 1.0), Rgba::from_rgb(24, 27, 31, 1.0)) {
        unsafe { ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: cap, radiusX: 6.0, radiusY: 6.0 }, &fill); }
    }
    if let Some(rim) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.18)) {
        unsafe { ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: cap, radiusX: 6.0, radiusY: 6.0 }, &rim, 0.9, None); }
    }
    if let Some(dot) = solid_brush(ctx, dot_col) {
        unsafe { ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: (r.left + r.right) * 0.5, y: r.top + 14.0 }, radiusX: 2.6, radiusY: 2.6 }, &dot); }
    }
}
