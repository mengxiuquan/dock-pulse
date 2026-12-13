// 展开控制台底部双 Tab 明细列表组件（进程网速排行 / 磁盘与外接硬盘盒读写明细）

use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::ID2D1DeviceContext;

use super::{IslandHitZones, IslandRenderParams, IslandTab};
use crate::core::stack_text::StackUtf16;
use crate::render::primitives::glass_surface::draw_pill_button;
use crate::render::primitives::progress_bar::draw_progress_bar;
use crate::render::text::{AlignH, FontKit};
use crate::sensors::snapshot::DiskBusKind;

/// 绘制底部双 Tab 分段滑块与对应明细列表
#[allow(clippy::too_many_arguments)]
pub fn draw_bottom_tabs_section(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    top: f32,
    inner_l: f32,
    inner_r: f32,
    bottom: f32,
    p: &IslandRenderParams<'_>,
    hits: &mut IslandHitZones,
) {
    let tab_bar = D2D_RECT_F { left: inner_l, top, right: inner_l + 216.0, bottom: top + 28.0 };
    draw_pill_button(ctx, tab_bar, 9.0, p.palette.subcard_bg, Some(p.palette.subcard_border));

    let tab_net = D2D_RECT_F { left: tab_bar.left + 2.0, top: top + 2.0, right: tab_bar.left + 107.0, bottom: top + 26.0 };
    let tab_disk = D2D_RECT_F { left: tab_bar.left + 109.0, top: top + 2.0, right: tab_bar.right - 2.0, bottom: top + 26.0 };
    let active_r = if p.active_tab == IslandTab::Network { tab_net } else { tab_disk };
    draw_pill_button(ctx, active_r, 7.0, p.palette.pill_active_bg, None);

    fonts.draw_str(
        ctx,
        &fonts.meta_xs,
        "进程网速排行",
        tab_net,
        if p.active_tab == IslandTab::Network { p.palette.text_primary } else { p.palette.text_muted },
        AlignH::Center,
    );
    fonts.draw_str(
        ctx,
        &fonts.meta_xs,
        "磁盘 / 硬盘盒",
        tab_disk,
        if p.active_tab == IslandTab::Disk { p.palette.text_primary } else { p.palette.text_muted },
        AlignH::Center,
    );
    hits.tab_net_rect = tab_net;
    hits.tab_disk_rect = tab_disk;

    // 右侧总速率微标注
    let mut sum_buf = StackUtf16::<32>::new();
    if p.active_tab == IslandTab::Network {
        sum_buf.push_u16(0x2193);
        sum_buf.push_rate_compact(p.metrics.net_down_kbps);
        sum_buf.push_str("  ");
        sum_buf.push_u16(0x2191);
        sum_buf.push_rate_compact(p.metrics.net_up_kbps);
    } else {
        sum_buf.push_str("读 ");
        sum_buf.push_rate_compact(p.metrics.disk_read_kbps);
        sum_buf.push_str(" · 写 ");
        sum_buf.push_rate_compact(p.metrics.disk_write_kbps);
    }
    let sum_r = D2D_RECT_F { left: tab_bar.right + 8.0, top, right: inner_r, bottom: top + 28.0 };
    fonts.draw_utf16_tnum(ctx, &fonts.meta_xs, sum_buf.as_slice(), sum_r, p.palette.text_secondary, AlignH::Right);

    let list_top = top + 35.0;
    if p.active_tab == IslandTab::Network {
        draw_net_list(ctx, fonts, list_top, inner_l, inner_r, bottom, p, hits);
    } else {
        draw_disk_list(ctx, fonts, list_top, inner_l, inner_r, p);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_net_list(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    list_top: f32,
    inner_l: f32,
    inner_r: f32,
    bottom: f32,
    p: &IslandRenderParams<'_>,
    hits: &mut IslandHitZones,
) {
    let snap = p.proc_net;
    let show_elevate = !snap.is_elevated;
    let max_rows = if show_elevate { 4 } else { 5 };
    let row_h = 21.5;
    let max_metric = snap
        .entries
        .iter()
        .map(|e| if snap.etw_active { e.down_kbps + e.up_kbps } else { (e.tcp_conns + e.udp_endpoints) as f32 })
        .fold(1.0f32, f32::max);

    let mut val_buf = StackUtf16::<32>::new();
    for (i, entry) in snap.entries.iter().take(max_rows).enumerate() {
        let y = list_top + i as f32 * row_h;
        let name_r = D2D_RECT_F { left: inner_l, top: y, right: inner_r - 128.0, bottom: y + 15.5 };
        let val_r = D2D_RECT_F { left: inner_r - 126.0, top: y, right: inner_r, bottom: y + 15.5 };
        fonts.draw_str(ctx, &fonts.body_zh, &entry.name, name_r, p.palette.text_primary, AlignH::Left);

        val_buf.clear();
        let ratio = if snap.etw_active {
            val_buf.push_u16(0x2193);
            val_buf.push_rate_compact(entry.down_kbps);
            val_buf.push_str("  ");
            val_buf.push_u16(0x2191);
            val_buf.push_rate_compact(entry.up_kbps);
            (entry.down_kbps + entry.up_kbps) / max_metric
        } else {
            val_buf.push_u32(entry.tcp_conns + entry.udp_endpoints);
            val_buf.push_str(" 活跃连接");
            (entry.tcp_conns + entry.udp_endpoints) as f32 / max_metric
        };
        fonts.draw_utf16_tnum(ctx, &fonts.meta_xs, val_buf.as_slice(), val_r, p.palette.text_secondary, AlignH::Right);

        let bar_r = D2D_RECT_F { left: inner_l, top: y + 17.0, right: inner_r, bottom: y + 19.0 };
        draw_progress_bar(ctx, bar_r, ratio.max(0.03), p.palette.track_bg, p.palette.accent.with_alpha(0.75));
    }

    if snap.entries.is_empty() {
        let empty_r = D2D_RECT_F { left: inner_l, top: list_top + 16.0, right: inner_r, bottom: list_top + 42.0 };
        fonts.draw_str(ctx, &fonts.meta_xs, "当前暂无活跃联网进程", empty_r, p.palette.text_muted, AlignH::Center);
    }

    if show_elevate {
        let btn = D2D_RECT_F { left: inner_l, top: bottom - 24.0, right: inner_r, bottom };
        draw_pill_button(ctx, btn, 8.0, p.palette.accent_soft, Some(p.palette.accent.with_alpha(0.35)));
        fonts.draw_str(
            ctx,
            &fonts.meta_xs,
            "当前为免提权连接视图 · 点击以管理员身份启用精确进程网速",
            btn,
            p.palette.text_primary,
            AlignH::Center,
        );
        hits.elevate_btn_rect = Some(btn);
    }
}

fn draw_disk_list(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    list_top: f32,
    inner_l: f32,
    inner_r: f32,
    p: &IslandRenderParams<'_>,
) {
    let count = (p.metrics.disk_count as usize).min(4);
    let row_h = 26.0;
    let mut rate_buf = StackUtf16::<32>::new();

    for i in 0..count {
        let d = &p.metrics.disks[i];
        let y = list_top + i as f32 * row_h;
        let badge_r = D2D_RECT_F { left: inner_l, top: y + 3.0, right: inner_l + 54.0, bottom: y + 19.0 };
        let badge_bg = if d.bus_kind == DiskBusKind::UsbExternal { p.palette.accent_soft } else { p.palette.subcard_bg };
        draw_pill_button(ctx, badge_r, 5.0, badge_bg, Some(p.palette.subcard_border));
        fonts.draw_str(ctx, &fonts.meta_xs, d.bus_kind.label(), badge_r, p.palette.text_secondary, AlignH::Center);

        let name_r = D2D_RECT_F { left: badge_r.right + 8.0, top: y + 1.0, right: inner_r - 134.0, bottom: y + 21.0 };
        fonts.draw_str(ctx, &fonts.body_zh, d.name_str(), name_r, p.palette.text_primary, AlignH::Left);

        rate_buf.clear();
        rate_buf.push_str("R ");
        rate_buf.push_rate_compact(d.read_kbps);
        rate_buf.push_str("  W ");
        rate_buf.push_rate_compact(d.write_kbps);
        if let Some(t) = d.temp_c {
            rate_buf.push_str("  ");
            rate_buf.push_temp_c(Some(t));
        }
        let val_r = D2D_RECT_F { left: inner_r - 134.0, top: y + 1.0, right: inner_r, bottom: y + 21.0 };
        fonts.draw_utf16_tnum(ctx, &fonts.meta_xs, rate_buf.as_slice(), val_r, p.palette.text_secondary, AlignH::Right);
    }

    if count == 0 {
        let empty_r = D2D_RECT_F { left: inner_l, top: list_top + 20.0, right: inner_r, bottom: list_top + 46.0 };
        fonts.draw_str(ctx, &fonts.meta_xs, "未检测到可用物理磁盘或外接硬盘盒", empty_r, p.palette.text_muted, AlignH::Center);
    }
}
