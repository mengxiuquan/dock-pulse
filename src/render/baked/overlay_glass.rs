// 玻璃 / 光学 / 白瓷流派 1:1 实时硬件仪表与原生融合通知覆盖层
// 严格对齐定稿设计图坐标系：AmberDrop / OpticalGlass / MechaFrost / CrescentGlass

use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN, D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, D2D1_ELLIPSE, D2D1_ROUNDED_RECT,
};

use super::gem_lens::{
    draw_clean_notify_copy, draw_eq_bars, draw_left_lens_overlay, draw_small_arc,
    format_cpu_val, format_gpu_val, format_net_pair, gem_colors_for_notify,
};
use crate::core::ring_buffer::RingBuffer;
use crate::core::stack_text::StackUtf16;
use crate::render::layouts::{IslandHitZones, IslandRenderParams};
use crate::render::primitives::glass_surface::{draw_chevron, draw_pill_button};
use crate::render::resources::{solid_brush, SharedStrokes};
use crate::render::text::{AlignH, FontKit};
use crate::theme::palette::Rgba;

/// 01 琥珀液滴 · 吹制玻璃（权威画布 564 × 162）
pub fn draw_amber_drop(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    p: &IslandRenderParams<'_>,
) -> IslandHitZones {
    let mut hits = IslandHitZones {
        body_rect: D2D_RECT_F { left: 36.0, top: 24.0, right: 524.0, bottom: 124.0 },
        play_pause_rect: D2D_RECT_F { left: 38.0, top: 48.0, right: 90.0, bottom: 100.0 },
        ..Default::default()
    };
    draw_left_lens_overlay(ctx, strokes, 64.0, 74.0, 12.2, p);

    let text_main = Rgba::from_rgb(43, 28, 16, 0.96);
    let text_muted = Rgba::from_rgb(122, 93, 68, 0.92);
    let accent_amber = Rgba::from_rgb(196, 92, 28, 0.98);

    if let Some(note) = p.notification {
        let g = gem_colors_for_notify(note, p.notify_privacy_mode);
        draw_clean_notify_copy(
            ctx, fonts, 144.0, 52.0, 412.0, note, p.notify_privacy_mode,
            text_main, Rgba::from_rgb(78, 56, 38, 0.90), g.dot,
        );
        // 右侧独立圆润玻璃尾泡直接化作轻透内凹「查看」圆形按键
        let btn = D2D_RECT_F { left: 464.0, top: 53.0, right: 506.0, bottom: 95.0 };
        draw_pill_button(
            ctx, btn, 21.0,
            Rgba::from_rgb(255, 255, 255, 0.44),
            Some(Rgba::from_rgb(122, 90, 60, 0.30)),
        );
        fonts.draw_str(ctx, &fonts.meta_xs, "查看", btn, g.accent_light, AlignH::Center);
        hits.notify_action_rect = Some(hits.body_rect);
        hits.expand_toggle_rect = btn;
        return hits;
    }

    let mut buf = StackUtf16::<16>::new();
    let m = p.metrics;

    // CPU（139, 58）+ 底部极细暖铜微弧轨与指示珠
    let _ = format_cpu_val(p, &mut buf);
    fonts.draw_str(ctx, &fonts.label_xs, "CPU", rect(139.0, 56.0, 166.0, 75.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(164.0, 54.0, 198.0, 76.0), text_main, AlignH::Left);
    draw_small_arc(ctx, strokes, 163.0, 32.0, 56.0, 65.0, 115.0, Rgba::from_rgb(138, 92, 54, 0.34), 1.4, true);
    let cpu_frac = (m.cpu_usage_pct / 100.0).clamp(0.08, 1.0);
    draw_small_arc(ctx, strokes, 163.0, 32.0, 56.0, 115.0 - 50.0 * cpu_frac, 115.0, accent_amber, 1.7, true);
    if let Some(b) = solid_brush(ctx, Rgba::from_rgb(185, 88, 36, 0.96)) {
        unsafe { ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: 141.0, y: 82.5 }, radiusX: 2.2, radiusY: 2.2 }, &b); }
    }

    // GPU（206, 58）+ 平滑橙色实时曲线
    let gpu_col = format_gpu_val(p, &mut buf, text_main);
    fonts.draw_str(ctx, &fonts.label_xs, "GPU", rect(206.0, 56.0, 234.0, 75.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(232.0, 54.0, 268.0, 76.0), gpu_col, AlignH::Left);
    draw_smooth_wave(ctx, strokes, 207.0, 88.0, 52.0, 10.0, &m.gpu_history, Rgba::from_rgb(217, 116, 48, 0.95));

    // SSD（277, 58）+ 星尘微散点轨迹
    buf.clear();
    let ssd_total = m.disk_read_kbps + m.disk_write_kbps;
    buf.push_rate_compact(ssd_total);
    fonts.draw_str(ctx, &fonts.label_xs, "SSD", rect(277.0, 56.0, 303.0, 75.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(302.0, 54.0, 346.0, 76.0), text_main, AlignH::Left);
    const DOTS_Y: [f32; 8] = [85.0, 83.5, 86.0, 82.5, 84.8, 86.8, 83.2, 85.4];
    for (i, &dy) in DOTS_Y.iter().enumerate() {
        let active = (ssd_total / 2048.0).clamp(0.25, 1.0);
        let r = if i == 3 { 1.6 } else { 1.15 };
        if let Some(b) = solid_brush(ctx, Rgba::from_rgb(166, 116, 76, (0.45 + 0.45 * active).min(0.95))) {
            unsafe {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: 280.0 + i as f32 * 7.5, y: dy }, radiusX: r, radiusY: r }, &b);
            }
        }
    }
    hits.ssd_rect = rect(274.0, 40.0, 346.0, 108.0);

    // NET（350, 56）上下双行对齐
    let mut up_b = StackUtf16::<16>::new();
    let mut dn_b = StackUtf16::<16>::new();
    format_net_pair(p, &mut up_b, &mut dn_b);
    fonts.draw_str(ctx, &fonts.label_xs, "NET", rect(350.0, 62.0, 375.0, 84.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, up_b.as_slice(), rect(374.0, 54.0, 418.0, 72.0), accent_amber, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, dn_b.as_slice(), rect(374.0, 71.0, 418.0, 89.0), text_main, AlignH::Left);
    hits.net_rect = rect(348.0, 40.0, 418.0, 108.0);

    // 右尾泡暖铜声波 + 展开箭
    draw_eq_bars(
        ctx, 460.0, 74.0, 5.2, 2.4, 8.0, 26.0, 6, false, 0.0, p,
        Rgba::from_rgb(164, 106, 56, 0.94), None,
    );
    draw_chevron(ctx, strokes, 507.5, 74.0, 4.2, true, Rgba::from_rgb(95, 64, 40, 0.92));
    hits.expand_toggle_rect = rect(492.0, 54.0, 520.0, 94.0);
    hits
}

/// 04 光学液玻 · 钛白镜圈（权威画布 560 × 156）
pub fn draw_optical_glass(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    p: &IslandRenderParams<'_>,
) -> IslandHitZones {
    let mut hits = IslandHitZones {
        body_rect: D2D_RECT_F { left: 42.0, top: 27.0, right: 518.0, bottom: 113.0 },
        play_pause_rect: D2D_RECT_F { left: 66.0, top: 47.0, right: 112.0, bottom: 93.0 },
        ..Default::default()
    };
    draw_left_lens_overlay(ctx, strokes, 89.0, 70.0, 14.4, p);

    let text_main = Rgba::from_rgb(30, 30, 29, 0.96);
    let text_muted = Rgba::from_rgb(124, 121, 115, 0.92);
    let net_up_col = Rgba::from_rgb(90, 110, 136, 0.96);

    if let Some(note) = p.notification {
        let g = gem_colors_for_notify(note, p.notify_privacy_mode);
        draw_clean_notify_copy(
            ctx, fonts, 142.0, 50.0, 426.0, note, p.notify_privacy_mode,
            text_main, Rgba::from_rgb(78, 75, 71, 0.90), g.dot,
        );
        let btn = rect(438.0, 50.0, 502.0, 90.0);
        draw_pill_button(
            ctx, btn, 20.0,
            Rgba::from_rgb(236, 233, 227, 0.96),
            Some(Rgba::from_rgb(128, 120, 108, 0.30)),
        );
        fonts.draw_str(ctx, &fonts.meta_xs, "查看", btn, g.accent_light, AlignH::Center);
        hits.notify_action_rect = Some(hits.body_rect);
        hits.expand_toggle_rect = btn;
        return hits;
    }

    let mut buf = StackUtf16::<16>::new();
    let m = p.metrics;

    // CPU + 精密微型圆弧刻度表盘
    let _ = format_cpu_val(p, &mut buf);
    fonts.draw_str(ctx, &fonts.label_xs, "CPU", rect(142.0, 48.0, 174.0, 62.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(142.0, 64.0, 182.0, 84.0), text_main, AlignH::Left);
    let cx = 186.0;
    let cy = 70.0;
    for i in 0..24 {
        let a = (-110.0 + i as f32 * 12.2f32).to_radians();
        let r1 = 16.5;
        let r2 = if i % 5 == 0 { 12.8 } else { 14.3 };
        let col = Rgba::from_rgb(143, 139, 133, if i < 6 { 0.88 } else { 0.44 });
        if let Some(b) = solid_brush(ctx, col) {
            unsafe {
                ctx.DrawLine(
                    D2D_POINT_2F { x: cx + a.cos() * r1, y: cy + a.sin() * r1 },
                    D2D_POINT_2F { x: cx + a.cos() * r2, y: cy + a.sin() * r2 },
                    &b,
                    if i % 5 == 0 { 0.95 } else { 0.68 },
                    None,
                );
            }
        }
    }
    let sweep_deg = (m.cpu_usage_pct / 100.0 * 240.0).clamp(24.0, 240.0);
    draw_small_arc(ctx, strokes, cx, cy, 16.5, -110.0, -110.0 + sweep_deg.min(165.0), Rgba::from_rgb(63, 62, 60, 0.94), 1.8, true);

    // GPU + 精密直尺刻度 + 珊瑚定位珠
    let gpu_col = format_gpu_val(p, &mut buf, text_main);
    fonts.draw_str(ctx, &fonts.label_xs, "GPU", rect(226.0, 48.0, 260.0, 62.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(226.0, 64.0, 276.0, 84.0), gpu_col, AlignH::Left);
    for i in 0..19 {
        let tx = 226.0 + i as f32 * 2.9;
        let th = if i % 6 == 0 { 7.5 } else if i % 3 == 0 { 5.5 } else { 3.8 };
        if let Some(b) = solid_brush(ctx, Rgba::from_rgb(138, 133, 126, 0.72)) {
            unsafe { ctx.DrawLine(D2D_POINT_2F { x: tx, y: 98.0 - th }, D2D_POINT_2F { x: tx, y: 98.0 }, &b, 0.85, None); }
        }
    }
    let gpu_ratio = ((m.gpu_temp_c.unwrap_or(45.0) - 25.0) / 65.0).clamp(0.1, 0.92);
    if let Some(b) = solid_brush(ctx, Rgba::from_rgb(201, 100, 59, 0.98)) {
        unsafe { ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: 226.0 + gpu_ratio * 52.0, y: 87.0 }, radiusX: 2.2, radiusY: 2.2 }, &b); }
    }

    // SSD + 极细石墨灰波形
    buf.clear();
    buf.push_rate_compact(m.disk_read_kbps + m.disk_write_kbps);
    fonts.draw_str(ctx, &fonts.label_xs, "SSD", rect(302.0, 48.0, 340.0, 62.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(302.0, 64.0, 368.0, 84.0), text_main, AlignH::Left);
    draw_smooth_wave(ctx, strokes, 302.0, 96.0, 58.0, 10.0, &m.cpu_history, Rgba::from_rgb(90, 88, 84, 0.92));
    hits.ssd_rect = rect(298.0, 36.0, 370.0, 106.0);

    // NET 上下双行
    let mut up_b = StackUtf16::<16>::new();
    let mut dn_b = StackUtf16::<16>::new();
    format_net_pair(p, &mut up_b, &mut dn_b);
    fonts.draw_str(ctx, &fonts.label_xs, "NET", rect(382.0, 48.0, 418.0, 62.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, up_b.as_slice(), rect(382.0, 63.0, 434.0, 79.0), net_up_col, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, dn_b.as_slice(), rect(382.0, 79.0, 434.0, 96.0), text_main, AlignH::Left);
    hits.net_rect = rect(378.0, 36.0, 436.0, 106.0);

    // 右侧石墨竖声波 + 下拉箭
    draw_eq_bars(ctx, 442.0, 70.0, 5.6, 2.4, 10.0, 29.0, 6, false, 0.0, p, Rgba::from_rgb(93, 91, 88, 0.85), None);
    draw_chevron(ctx, strokes, 492.5, 70.0, 4.2, true, Rgba::from_rgb(77, 74, 70, 0.92));
    hits.expand_toggle_rect = rect(478.0, 50.0, 508.0, 92.0);
    hits
}

/// 05 白瓷机甲 · 冰晶分体（权威画布 580 × 156）
pub fn draw_mecha_frost(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    p: &IslandRenderParams<'_>,
) -> IslandHitZones {
    let mut hits = IslandHitZones {
        body_rect: D2D_RECT_F { left: 39.0, top: 26.0, right: 522.0, bottom: 108.0 },
        play_pause_rect: D2D_RECT_F { left: 40.0, top: 40.0, right: 92.0, bottom: 92.0 },
        expand_toggle_rect: D2D_RECT_F { left: 246.0, top: 112.0, right: 304.0, bottom: 138.0 },
        ..Default::default()
    };
    draw_left_lens_overlay(ctx, strokes, 66.0, 66.0, 10.4, p);

    let text_main = Rgba::from_rgb(28, 35, 46, 0.96);
    let text_muted = Rgba::from_rgb(125, 136, 152, 0.92);
    let cobalt = Rgba::from_rgb(60, 110, 224, 0.98);

    if let Some(note) = p.notification {
        let g = gem_colors_for_notify(note, p.notify_privacy_mode);
        draw_clean_notify_copy(
            ctx, fonts, 144.0, 46.0, 424.0, note, p.notify_privacy_mode,
            text_main, Rgba::from_rgb(70, 82, 99, 0.90), g.dot,
        );
        // 右侧独立悬浮斜切冰晶副翼直接化身专属「查看」悬浮触发翼片
        if let Some(bar) = solid_brush(ctx, g.dot) {
            unsafe {
                ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: rect(480.0, 49.0, 500.0, 51.8), radiusX: 1.4, radiusY: 1.4 },
                    &bar,
                );
            }
        }
        let wing_btn = rect(462.0, 32.0, 518.0, 102.0);
        fonts.draw_str(ctx, &fonts.title_zh, "查看", rect(466.0, 58.0, 514.0, 84.0), g.accent_light, AlignH::Center);
        hits.notify_action_rect = Some(hits.body_rect);
        hits.expand_toggle_rect = wing_btn;
        return hits;
    }

    let mut buf = StackUtf16::<16>::new();
    let m = p.metrics;

    // CPU + 浅蓝微条
    let _ = format_cpu_val(p, &mut buf);
    fonts.draw_str(ctx, &fonts.label_xs, "CPU", rect(142.0, 44.0, 174.0, 58.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(142.0, 60.0, 188.0, 80.0), text_main, AlignH::Left);
    draw_bar_pill(ctx, 142.0, 88.0, 44.0, 3.2, Rgba::from_rgb(220, 227, 238, 1.0));
    draw_bar_pill(ctx, 142.0, 88.0, (44.0 * m.cpu_usage_pct / 100.0).clamp(6.0, 44.0), 3.2, Rgba::from_rgb(93, 127, 217, 0.98));

    // GPU + 珊瑚橙丝滑波形
    let gpu_col = format_gpu_val(p, &mut buf, text_main);
    fonts.draw_str(ctx, &fonts.label_xs, "GPU", rect(208.0, 44.0, 240.0, 58.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(208.0, 60.0, 256.0, 80.0), gpu_col, AlignH::Left);
    draw_smooth_wave(ctx, strokes, 208.0, 91.0, 50.0, 9.5, &m.gpu_history, Rgba::from_rgb(224, 103, 76, 0.96));

    // SSD + 15 根细密灰蓝柱
    buf.clear();
    let ssd_tot = m.disk_read_kbps + m.disk_write_kbps;
    buf.push_rate_compact(ssd_tot);
    fonts.draw_str(ctx, &fonts.label_xs, "SSD", rect(282.0, 44.0, 316.0, 58.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(282.0, 60.0, 344.0, 80.0), text_main, AlignH::Left);
    const SSD_H: [f32; 15] = [5.0, 8.0, 12.0, 7.0, 13.0, 10.0, 14.0, 9.0, 11.0, 6.0, 8.0, 10.0, 7.0, 5.0, 6.0];
    let lit_n = ((ssd_tot / 1024.0).clamp(0.2, 1.0) * 12.0) as usize;
    for (i, &bh) in SSD_H.iter().enumerate() {
        let c = if i <= lit_n.max(5) { Rgba::from_rgb(107, 124, 150, 0.94) } else { Rgba::from_rgb(186, 197, 212, 0.85) };
        draw_bar_pill(ctx, 282.0 + i as f32 * 3.1, 96.0 - bh, 1.6, bh, c);
    }
    hits.ssd_rect = rect(278.0, 34.0, 346.0, 102.0);

    // NET 双行
    let mut up_b = StackUtf16::<16>::new();
    let mut dn_b = StackUtf16::<16>::new();
    format_net_pair(p, &mut up_b, &mut dn_b);
    fonts.draw_str(ctx, &fonts.label_xs, "NET", rect(356.0, 44.0, 390.0, 58.0), text_muted, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, up_b.as_slice(), rect(356.0, 60.0, 418.0, 76.0), cobalt, AlignH::Left);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, dn_b.as_slice(), rect(356.0, 77.0, 418.0, 93.0), text_main, AlignH::Left);
    hits.net_rect = rect(352.0, 34.0, 424.0, 102.0);

    // 右侧独立冰晶副翼蓝灰声波
    draw_eq_bars(ctx, 472.0, 67.0, 5.6, 2.4, 11.0, 32.0, 6, false, 0.0, p, Rgba::from_rgb(84, 116, 184, 0.94), None);
    hits
}

/// 07 新月冰弧 · 悬浮玻璃（权威画布 560 × 170）
pub fn draw_crescent_glass(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    p: &IslandRenderParams<'_>,
) -> IslandHitZones {
    let mut hits = IslandHitZones {
        body_rect: D2D_RECT_F { left: 34.0, top: 24.0, right: 526.0, bottom: 126.0 },
        play_pause_rect: D2D_RECT_F { left: 68.0, top: 40.0, right: 100.0, bottom: 72.0 },
        expand_toggle_rect: D2D_RECT_F { left: 260.0, top: 126.0, right: 300.0, bottom: 156.0 },
        ..Default::default()
    };
    draw_left_lens_overlay(ctx, strokes, 84.0, 56.0, 7.0, p);

    let text_main = Rgba::from_rgb(24, 33, 50, 0.96);
    let text_muted = Rgba::from_rgb(111, 123, 144, 0.92);
    let cobalt = Rgba::from_rgb(60, 110, 224, 0.98);

    if let Some(note) = p.notification {
        let g = gem_colors_for_notify(note, p.notify_privacy_mode);
        draw_clean_notify_copy(
            ctx, fonts, 154.0, 62.0, 426.0, note, p.notify_privacy_mode,
            text_main, Rgba::from_rgb(63, 77, 99, 0.92), g.dot,
        );
        let btn = rect(444.0, 44.0, 498.0, 72.0);
        draw_pill_button(
            ctx, btn, 14.0,
            Rgba::from_rgb(255, 255, 255, 0.74),
            Some(Rgba::from_rgb(115, 134, 166, 0.36)),
        );
        fonts.draw_str(ctx, &fonts.meta_xs, "查看", btn, g.accent_light, AlignH::Center);
        hits.notify_action_rect = Some(hits.body_rect);
        hits.expand_toggle_rect = btn;
        return hits;
    }

    let mut buf = StackUtf16::<16>::new();
    let m = p.metrics;

    // CPU 随月弧左翼略抬（154, 60）
    let _ = format_cpu_val(p, &mut buf);
    fonts.draw_str(ctx, &fonts.label_xs, "CPU", rect(148.0, 58.0, 192.0, 72.0), text_muted, AlignH::Center);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(146.0, 72.0, 194.0, 92.0), text_main, AlignH::Center);
    draw_small_arc(ctx, strokes, 170.0, 54.0, 46.0, 66.0, 114.0, Rgba::from_rgb(105, 124, 158, 0.34), 1.5, true);
    let c_span = (m.cpu_usage_pct / 100.0 * 48.0).clamp(10.0, 48.0);
    draw_small_arc(ctx, strokes, 170.0, 54.0, 46.0, 114.0 - c_span, 114.0, cobalt, 1.9, true);

    // GPU（224, 64）
    let gpu_col = format_gpu_val(p, &mut buf, text_main);
    fonts.draw_str(ctx, &fonts.label_xs, "GPU", rect(218.0, 62.0, 262.0, 76.0), text_muted, AlignH::Center);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(216.0, 76.0, 264.0, 96.0), gpu_col, AlignH::Center);
    draw_small_arc(ctx, strokes, 240.0, 58.0, 46.0, 66.0, 114.0, Rgba::from_rgb(105, 124, 158, 0.30), 1.5, true);
    let g_span = (((m.gpu_temp_c.unwrap_or(46.0) - 25.0) / 65.0) * 48.0).clamp(14.0, 48.0);
    draw_small_arc(ctx, strokes, 240.0, 58.0, 46.0, 114.0 - g_span, 114.0, Rgba::from_rgb(230, 100, 68, 0.96), 2.0, true);

    // SSD（292, 64）
    buf.clear();
    buf.push_rate_compact(m.disk_read_kbps + m.disk_write_kbps);
    fonts.draw_str(ctx, &fonts.label_xs, "SSD", rect(288.0, 62.0, 336.0, 76.0), text_muted, AlignH::Center);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, buf.as_slice(), rect(282.0, 76.0, 342.0, 96.0), text_main, AlignH::Center);
    const C_COLS: [f32; 14] = [3.0, 6.0, 4.0, 9.0, 6.0, 11.0, 8.0, 5.0, 7.0, 4.0, 6.0, 3.0, 5.0, 4.0];
    for (i, &ch) in C_COLS.iter().enumerate() {
        let c = if i < 7 { Rgba::from_rgb(103, 114, 194, 0.92) } else { Rgba::from_rgb(181, 190, 219, 0.86) };
        draw_bar_pill(ctx, 291.0 + i as f32 * 3.1, 106.0 - ch, 1.6, ch, c);
    }
    hits.ssd_rect = rect(280.0, 54.0, 344.0, 114.0);

    // NET（362, 57）
    let mut up_b = StackUtf16::<16>::new();
    let mut dn_b = StackUtf16::<16>::new();
    format_net_pair(p, &mut up_b, &mut dn_b);
    fonts.draw_str(ctx, &fonts.label_xs, "NET", rect(354.0, 55.0, 404.0, 69.0), text_muted, AlignH::Center);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, up_b.as_slice(), rect(348.0, 69.0, 412.0, 84.0), cobalt, AlignH::Center);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, dn_b.as_slice(), rect(348.0, 84.0, 412.0, 100.0), text_main, AlignH::Center);
    hits.net_rect = rect(346.0, 50.0, 414.0, 110.0);

    // 右月翼冷蓝紫对称声波
    draw_eq_bars(ctx, 456.0, 58.0, 5.2, 2.2, 9.0, 25.0, 6, false, 0.0, p, Rgba::from_rgb(84, 102, 198, 0.92), None);
    hits
}

#[inline]
fn rect(l: f32, t: f32, r: f32, b: f32) -> D2D_RECT_F {
    D2D_RECT_F { left: l, top: t, right: r, bottom: b }
}

#[inline]
fn draw_bar_pill(ctx: &ID2D1DeviceContext, x: f32, y: f32, w: f32, h: f32, col: Rgba) {
    if let Some(b) = solid_brush(ctx, col) {
        let r = (w.min(h) * 0.5).max(0.5);
        unsafe {
            ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rect(x, y, x + w, y + h), radiusX: r, radiusY: r }, &b);
        }
    }
}

/// 利用最近历史缓冲或自然平滑微波形绘制极细实时曲线
#[allow(clippy::too_many_arguments)]
fn draw_smooth_wave(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    x0: f32,
    base_y: f32,
    w: f32,
    amp: f32,
    hist: &RingBuffer<u8, 30>,
    color: Rgba,
) {
    let Ok(factory) = (unsafe { ctx.GetFactory() }) else { return };
    let Ok(path) = (unsafe { factory.CreatePathGeometry() }) else { return };
    let Ok(sink) = (unsafe { path.Open() }) else { return };
    const N: usize = 10;
    let mut vals = [0.12, 0.25, 0.65, 0.58, 0.28, 0.42, 0.78, 0.85, 0.68, 0.74f32];
    if hist.len() >= 3 {
        let len = hist.len();
        let take = len.min(N);
        let start = len - take;
        let mut any_pos = false;
        for i in 0..take {
            let v = hist.get(start + i).unwrap_or(0) as f32 / 100.0;
            if v > 0.02 {
                any_pos = true;
            }
            vals[N - take + i] = v;
        }
        if !any_pos {
            vals = [0.12, 0.25, 0.65, 0.58, 0.28, 0.42, 0.78, 0.85, 0.68, 0.74];
        }
    }
    unsafe {
        let p0 = D2D_POINT_2F { x: x0, y: base_y - vals[0] * amp };
        sink.BeginFigure(p0, D2D1_FIGURE_BEGIN_HOLLOW);
        for (i, &v) in vals.iter().enumerate().skip(1) {
            let x = x0 + (i as f32 / (N - 1) as f32) * w;
            let y = base_y - v.clamp(0.08, 1.0) * amp;
            sink.AddLine(D2D_POINT_2F { x, y });
        }
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
        let _ = sink.Close();
        if let Some(b) = solid_brush(ctx, color) {
            ctx.DrawGeometry(&path, &b, 1.45, Some(&strokes.round));
        }
    }
}
