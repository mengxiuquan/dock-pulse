// 一体化灵动岛收起态（极薄硬件常驻条 / 音乐融合态）与微信/系统通知弹落横幅布局

use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::ID2D1DeviceContext;

use super::{IslandHitZones, IslandRenderParams};
use crate::core::stack_text::StackUtf16;
use crate::notify::{IslandNotification, NotifyKind};
use crate::render::primitives::audio_wave::draw_mini_wave;
use crate::render::primitives::droplet_fx::draw_water_drop_bead;
use crate::render::primitives::glass_surface::{
    draw_chevron, draw_notify_badge, draw_pill_button, draw_pulse_dot, draw_v_divider,
};
use crate::render::primitives::luxury_surface::draw_rounded_bitmap;
use crate::render::primitives::walnut_craft::draw_brass_ruby_crown;
use crate::render::resources::SharedStrokes;
use crate::render::text::{AlignH, FontKit};
use crate::theme::palette::{Rgba, ThemePalette};

/// 绘制极薄常驻硬件态（34 DIP）与音乐融合态（38 DIP，自动融入真圆角小封面 + 5 柱声纹）
pub fn draw_compact_strip(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    body: D2D_RECT_F,
    p: &IslandRenderParams<'_>,
    hits: &mut IslandHitZones,
) {
    let h = body.bottom - body.top;
    let mid_y = (body.top + body.bottom) * 0.5;
    let has_music = p.audio.is_audible || p.audio.title_len > 0 || p.album_cover.is_some();

    // 左侧：音乐态显示 24x24 真圆角专辑封面（点击切换播放/暂停）；静默态显示徕卡脉搏红点
    let mut x = body.left + 12.0;
    if has_music {
        let sz = (h - 12.0).clamp(20.0, 26.0);
        let cover_r = D2D_RECT_F {
            left: body.left + 8.0,
            top: mid_y - sz * 0.5,
            right: body.left + 8.0 + sz,
            bottom: mid_y + sz * 0.5,
        };
        if let Some(bmp) = p.album_cover {
            draw_rounded_bitmap(ctx, bmp, cover_r, 7.0, p.palette.border_top.with_alpha(0.35));
        } else {
            draw_pill_button(
                ctx,
                cover_r,
                7.0,
                p.album_accent.unwrap_or(p.palette.accent).with_alpha(0.28),
                Some(p.palette.border_top.with_alpha(0.22)),
            );
            if p.preset.is_european_walnut() {
                draw_brass_ruby_crown(ctx, (cover_r.left + cover_r.right) * 0.5, mid_y, 3.4, p.metrics.pulse_tick);
            } else if p.preset.has_droplet_marquee() {
                draw_water_drop_bead(ctx, (cover_r.left + cover_r.right) * 0.5, mid_y, 3.8, p.marquee_phase);
            } else {
                draw_pulse_dot(ctx, (cover_r.left + cover_r.right) * 0.5, mid_y, 3.0, p.palette.accent);
            }
        }
        hits.play_pause_rect = cover_r;
        x = cover_r.right + 10.0;
    } else {
        if p.preset.is_european_walnut() {
            draw_brass_ruby_crown(ctx, x + 4.0, mid_y, 3.1, p.metrics.pulse_tick);
        } else if p.preset.has_droplet_marquee() {
            draw_water_drop_bead(ctx, x + 4.0, mid_y, 3.5, p.marquee_phase);
        } else {
            let dot_r = if p.metrics.pulse_tick % 2 == 0 { 2.8 } else { 3.2 };
            draw_pulse_dot(ctx, x + 3.0, mid_y, dot_r, p.palette.accent);
        }
        x += 16.0;
    }

    // 右侧预留区：展开折线小箭头 +（音乐态）5 柱精致声纹
    let right_end = body.right - 10.0;
    let expand_rect = D2D_RECT_F {
        left: right_end - 22.0,
        top: body.top + 3.0,
        right: right_end,
        bottom: body.bottom - 3.0,
    };
    draw_chevron(
        ctx,
        strokes,
        (expand_rect.left + expand_rect.right) * 0.5,
        mid_y,
        3.6,
        true,
        p.palette.text_muted,
    );
    hits.expand_toggle_rect = expand_rect;

    let metrics_right = if has_music {
        let wave_rect = D2D_RECT_F {
            left: expand_rect.left - 34.0,
            top: mid_y - 8.5,
            right: expand_rect.left - 6.0,
            bottom: mid_y + 8.5,
        };
        let wave_pri = p.album_accent.unwrap_or(p.palette.wave_primary);
        draw_mini_wave(ctx, strokes, wave_rect, p.audio, wave_pri, p.palette.wave_secondary);
        draw_v_divider(ctx, wave_rect.left - 7.0, body.top + 9.0, body.bottom - 9.0, p.palette.divider);
        wave_rect.left - 12.0
    } else {
        expand_rect.left - 4.0
    };

    // 中部 4 组精雕等宽硬件指标：CPU · GPU · SSD · NET（NET 独占更宽比例以同时优雅展示 ↑上行 + ↓下行）
    let span = (metrics_right - x).max(180.0);
    let col_cpu = span * 0.225;
    let col_gpu = span * 0.225;
    let col_ssd = span * 0.255;
    let col_net = span - col_cpu - col_gpu - col_ssd;
    let m = p.metrics;
    let mut buf = StackUtf16::<16>::new();

    // 1. CPU（优先温度，无温度平滑回退使用率）
    buf.clear();
    let cpu_col = if m.cpu_temp_c.is_some() {
        buf.push_temp_c(m.cpu_temp_c);
        p.palette.temp_color(m.cpu_temp_c, p.warn_c, p.crit_c)
    } else {
        buf.push_pct(m.cpu_usage_pct);
        p.palette.text_primary
    };
    draw_inline_metric(ctx, fonts, x, col_cpu, body, "CPU", buf.as_slice(), cpu_col, p.palette);
    draw_v_divider(ctx, x + col_cpu, body.top + 10.0, body.bottom - 10.0, p.palette.divider);

    // 2. GPU
    let x1 = x + col_cpu;
    buf.clear();
    let gpu_col = if m.gpu_temp_c.is_some() {
        buf.push_temp_c(m.gpu_temp_c);
        p.palette.temp_color(m.gpu_temp_c, p.warn_c, p.crit_c)
    } else if let Some(u) = m.gpu_usage_pct {
        buf.push_pct(u);
        p.palette.text_primary
    } else {
        buf.push_str("--");
        p.palette.text_muted
    };
    draw_inline_metric(ctx, fonts, x1, col_gpu, body, "GPU", buf.as_slice(), gpu_col, p.palette);
    draw_v_divider(ctx, x1 + col_gpu, body.top + 10.0, body.bottom - 10.0, p.palette.divider);

    // 3. SSD（磁盘 / 外接硬盘盒总吞吐，点击直达磁盘明细 Tab）
    let x2 = x1 + col_gpu;
    buf.clear();
    buf.push_rate_compact(m.disk_read_kbps + m.disk_write_kbps);
    draw_inline_metric(ctx, fonts, x2, col_ssd, body, "SSD", buf.as_slice(), p.palette.text_primary, p.palette);
    hits.ssd_rect = D2D_RECT_F { left: x2, top: body.top, right: x2 + col_ssd, bottom: body.bottom };
    draw_v_divider(ctx, x2 + col_ssd, body.top + 10.0, body.bottom - 10.0, p.palette.divider);

    // 4. NET（上下双行精密等宽齐平：同时实时展示 ↑上行 与 ↓下行 带宽，点击直达进程网速排行）
    let x3 = x2 + col_ssd;
    draw_dual_net_metric(ctx, fonts, x3, col_net, body, m.net_up_kbps, m.net_down_kbps, p.palette);
    hits.net_rect = D2D_RECT_F { left: x3, top: body.top, right: x3 + col_net, bottom: body.bottom };
}

/// 双向实时带宽双行微排：左居中 NET 微标 + 右上下两行等宽对齐（上行 ↑ 温润高亮 / 下行 ↓ 主亮色）
#[allow(clippy::too_many_arguments)]
fn draw_dual_net_metric(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    left: f32,
    width: f32,
    body: D2D_RECT_F,
    up_kbps: f32,
    down_kbps: f32,
    palette: &ThemePalette,
) {
    let mid_y = (body.top + body.bottom) * 0.5;
    let label_r = D2D_RECT_F {
        left: left + 6.0,
        top: body.top + 0.5,
        right: left + 29.0,
        bottom: body.bottom,
    };
    fonts.draw_str(ctx, &fonts.label_xs, "NET", label_r, palette.text_muted, AlignH::Left);

    let val_left = left + 29.0;
    let val_right = left + width - 6.0;
    let up_r = D2D_RECT_F { left: val_left, top: mid_y - 13.5, right: val_right, bottom: mid_y - 0.5 };
    let dn_r = D2D_RECT_F { left: val_left, top: mid_y + 0.5, right: val_right, bottom: mid_y + 13.5 };

    let mut up_buf = StackUtf16::<16>::new();
    up_buf.push_u16(0x2191); // ↑
    up_buf.push_u16(b' ' as u16);
    up_buf.push_rate_compact(up_kbps);

    let mut dn_buf = StackUtf16::<16>::new();
    dn_buf.push_u16(0x2193); // ↓
    dn_buf.push_u16(b' ' as u16);
    dn_buf.push_rate_compact(down_kbps);

    let up_color = palette.accent.lerp(palette.text_primary, 0.35);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, up_buf.as_slice(), up_r, up_color, AlignH::Right);
    fonts.draw_utf16_tnum(ctx, &fonts.rate_dual, dn_buf.as_slice(), dn_r, palette.text_primary, AlignH::Right);
}

/// 行内单组「微标 + 等宽主读数」紧致精排（组内亲密、组间留白，形成高级精密仪表韵律）
#[allow(clippy::too_many_arguments)]
fn draw_inline_metric(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    left: f32,
    width: f32,
    body: D2D_RECT_F,
    label: &str,
    val_utf16: &[u16],
    val_color: Rgba,
    palette: &ThemePalette,
) {
    let mid = left + width * 0.44;
    let label_r = D2D_RECT_F {
        left: left + 4.0,
        top: body.top + 0.5,
        right: mid - 2.0,
        bottom: body.bottom,
    };
    let val_r = D2D_RECT_F {
        left: mid + 2.0,
        top: body.top,
        right: left + width - 5.0,
        bottom: body.bottom,
    };
    fonts.draw_str(ctx, &fonts.label_xs, label, label_r, palette.text_muted, AlignH::Right);
    fonts.draw_utf16_tnum(ctx, &fonts.value_pill, val_utf16, val_r, val_color, AlignH::Left);
}

/// 绘制微信 / QQ / 系统即时通知弹落横幅（点击整条直达应用，隐私模式由右键菜单/控制台/热键统一控制）
#[allow(clippy::too_many_arguments)]
pub fn draw_notification_banner(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    body: D2D_RECT_F,
    note: &IslandNotification,
    privacy_mode: bool,
    palette: &ThemePalette,
    hits: &mut IslandHitZones,
) {
    let badge_col = match note.kind {
        NotifyKind::WeChat => palette.wechat_green,
        NotifyKind::Qq | NotifyKind::System => palette.system_blue,
    };
    let mid_y = (body.top + body.bottom) * 0.5;
    let badge = D2D_RECT_F {
        left: body.left + 14.0,
        top: mid_y - 17.0,
        right: body.left + 48.0,
        bottom: mid_y + 17.0,
    };
    draw_notify_badge(ctx, badge, badge_col);

    // 右侧精致「查看」微按钮（移除横幅上的冗余小锁，避免误以为需在弹窗里设置隐私）
    let pill = D2D_RECT_F {
        left: body.right - 64.0,
        top: mid_y - 12.0,
        right: body.right - 14.0,
        bottom: mid_y + 12.0,
    };
    draw_pill_button(ctx, pill, 12.0, badge_col.with_alpha(0.20), Some(badge_col.with_alpha(0.42)));
    fonts.draw_str(ctx, &fonts.meta_xs, "查看", pill, palette.text_primary, AlignH::Center);

    // 中部两行通知头与正文（自动按全局隐私模式切换明文与脱敏）
    let (title_text, body_text) = note.display_lines(privacy_mode);
    let text_left = badge.right + 12.0;
    let text_right = pill.left - 10.0;
    let title_r = D2D_RECT_F { left: text_left, top: mid_y - 19.0, right: text_right, bottom: mid_y - 1.0 };
    let body_r = D2D_RECT_F { left: text_left, top: mid_y + 1.0, right: text_right, bottom: mid_y + 19.0 };

    fonts.draw_str(ctx, &fonts.title_zh, &title_text, title_r, palette.text_primary, AlignH::Left);
    fonts.draw_str(ctx, &fonts.body_zh, &body_text, body_r, palette.text_secondary, AlignH::Left);

    hits.notify_action_rect = Some(body);
    hits.expand_toggle_rect = pill;
}
