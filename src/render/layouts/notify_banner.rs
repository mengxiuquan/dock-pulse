// 全 15 款 3D 拟物皮肤专属原生通知横幅布局（严丝合缝贴合每款物理机身舱室、零违和绿贴纸！）

use windows::Win32::Graphics::Direct2D::Common::{D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{ID2D1DeviceContext, D2D1_ELLIPSE};

use super::IslandHitZones;
use crate::notify::{IslandNotification, NotifyKind};
use crate::render::primitives::glass_surface::draw_pill_button;
use crate::render::primitives::lighting_fx::draw_recessed_cavity;
use crate::render::resources::solid_brush;
use crate::render::text::{AlignH, FontKit};
use crate::theme::palette::{Rgba, ThemePalette};
use crate::theme::ThemePreset;

/// 每款皮肤的通知专属物理舱室几何布局（主文本舱 + 右端物理动作按键舱 + 是否绘制内嵌指示灯）
struct NotifyChassisLayout {
    text_left: f32,
    text_right: f32,
    btn_rect: D2D_RECT_F,
    btn_radius: f32,
    /// 机械翻页铝表专属：中央融合深凹黑曜机械信息大屏
    flip_wide_screen: Option<D2D_RECT_F>,
    /// 4 款无固定 3D 宝石左镜头的皮肤在舱室左侧画一颗优雅微宝石指示点
    mini_dot_center: Option<(f32, f32)>,
}

/// 在当前皮肤的 3D 拟物物理机身内绘制严丝合缝的原生通知（左端 3D 宝石球已由 PBR 自动变色！）
#[allow(clippy::too_many_arguments)]
pub fn draw_skin_adapted_notification(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    body: D2D_RECT_F,
    preset: ThemePreset,
    note: &IslandNotification,
    privacy_mode: bool,
    palette: &ThemePalette,
    hits: &mut IslandHitZones,
) {
    let layout = compute_layout(preset, body);
    let mid_y = (body.top + body.bottom) * 0.5;
    let accent_col = if privacy_mode {
        palette.text_muted
    } else {
        match note.kind {
            NotifyKind::WeChat => palette.wechat_green,
            NotifyKind::Qq | NotifyKind::System => palette.system_blue,
        }
    };

    // 1. 机械翻页铝表专属：中央融合成一整块深凹黑曜机械大屏 + 右端凹陷黑窗「查看」物理微键！
    if let Some(scr) = layout.flip_wide_screen {
        draw_recessed_cavity(
            ctx,
            scr,
            4.5,
            Rgba::from_rgb(36, 38, 42, 0.99),
            Rgba::from_rgb(16, 18, 22, 0.99),
            Rgba::from_rgb(6, 8, 10, 0.96),
            Rgba::from_rgb(255, 255, 255, 0.88),
        );
        // 中央极淡翻页机械裂隙 + 左右银色合页销钉
        let smy = (scr.top + scr.bottom) * 0.5;
        unsafe {
            if let Some(sp) = solid_brush(ctx, Rgba::from_rgb(4, 5, 6, 0.55)) {
                ctx.DrawLine(D2D_POINT_2F { x: scr.left + 2.0, y: smy }, D2D_POINT_2F { x: scr.right - 2.0, y: smy }, &sp, 0.9, None);
            }
            if let Some(pin) = solid_brush(ctx, Rgba::from_rgb(138, 144, 152, 0.82)) {
                ctx.FillRectangle(&D2D_RECT_F { left: scr.left + 1.5, top: smy - 2.5, right: scr.left + 3.2, bottom: smy + 2.5 }, &pin);
                ctx.FillRectangle(&D2D_RECT_F { left: scr.right - 3.2, top: smy - 2.5, right: scr.right - 1.5, bottom: smy + 2.5 }, &pin);
            }
        }
        // 右端凹陷黑窗「查看」按键
        draw_recessed_cavity(
            ctx,
            layout.btn_rect,
            4.5,
            Rgba::from_rgb(26, 28, 32, 0.99),
            Rgba::from_rgb(14, 16, 20, 0.99),
            Rgba::from_rgb(6, 8, 10, 0.95),
            Rgba::from_rgb(255, 255, 255, 0.86),
        );
        let btn_txt_col = if privacy_mode {
            Rgba::from_rgb(220, 226, 234, 0.95)
        } else {
            accent_col.lerp(Rgba::from_rgb(255, 255, 255, 1.0), 0.35)
        };
        fonts.draw_str(ctx, &fonts.meta_xs, "查看", layout.btn_rect, btn_txt_col, AlignH::Center);

        let (title, msg) = note.display_lines(privacy_mode);
        let tr = D2D_RECT_F { left: scr.left + 10.0, top: smy - 18.0, right: scr.right - 10.0, bottom: smy - 1.0 };
        let br = D2D_RECT_F { left: scr.left + 10.0, top: smy + 1.0, right: scr.right - 10.0, bottom: smy + 18.0 };
        fonts.draw_str(ctx, &fonts.title_zh, &title, tr, Rgba::from_rgb(248, 250, 254, 0.98), AlignH::Left);
        fonts.draw_str(ctx, &fonts.body_zh, &msg, br, Rgba::from_rgb(186, 198, 214, 0.94), AlignH::Left);

        let mx = (body.left + body.right) * 0.5;
        if let Some(tb) = solid_brush(ctx, palette.text_muted.with_alpha(0.55)) {
            unsafe {
                ctx.DrawLine(
                    D2D_POINT_2F { x: mx - 10.0, y: body.bottom + 5.5 },
                    D2D_POINT_2F { x: mx + 10.0, y: body.bottom + 5.5 },
                    &tb,
                    1.6,
                    None,
                );
            }
        }
        hits.notify_action_rect = Some(body);
        hits.expand_toggle_rect = layout.btn_rect;
        return;
    }

    // 2. 无独立左端 3D 宝石镜头的 4 款皮肤（洞石/胡桃木/灯管/翡翠）：在安全舱左侧绘制克制柔光指示宝石点
    if let Some((dx, dy)) = layout.mini_dot_center {
        unsafe {
            if let Some(halo) = solid_brush(ctx, accent_col.with_alpha(0.24)) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: dx, y: dy }, radiusX: 7.5, radiusY: 7.5 }, &halo);
            }
            if let Some(core) = solid_brush(ctx, accent_col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: dx, y: dy }, radiusX: 4.5, radiusY: 4.5 }, &core);
            }
        }
    }

    // 3. 右端专属物理动作按键（完美贴合琥珀尾泡 / 白甲斜切舱 / 实验室凹槽盒 / 其余皮肤微按钮）
    let (btn_bg, btn_bd, btn_txt_col) = match preset {
        ThemePreset::AmberDrop | ThemePreset::LabAcrylic | ThemePreset::MechaFrost | ThemePreset::LiquidSplit => {
            // 这 4 款本身已有独立物理尾泡 / 斜切尾舱 / 凹槽盒承载动作键，只叠加极克制文字与轻柔边界！
            (accent_col.with_alpha(0.10), Some(accent_col.with_alpha(0.28)), palette.text_primary)
        }
        ThemePreset::MechaAmber | ThemePreset::VacuumTube | ThemePreset::EmeraldCrystal | ThemePreset::EuropeanWalnut => {
            (accent_col.with_alpha(0.18), Some(accent_col.with_alpha(0.45)), palette.text_primary)
        }
        _ => {
            (palette.subcard_bg, Some(palette.subcard_border), palette.text_primary)
        }
    };
    draw_pill_button(ctx, layout.btn_rect, layout.btn_radius, btn_bg, btn_bd);
    fonts.draw_str(ctx, &fonts.meta_xs, "查看", layout.btn_rect, btn_txt_col, AlignH::Center);

    // 4. 中央专属安全舱室双行清晰消息排版（严格避开所有物理结构边界）
    let (title, msg) = note.display_lines(privacy_mode);
    let text_align = if preset == ThemePreset::CrescentGlass { AlignH::Center } else { AlignH::Left };
    let y_center = if preset == ThemePreset::CrescentGlass {
        body.bottom - (body.bottom - body.top) * 0.38
    } else {
        mid_y
    };

    let title_r = D2D_RECT_F { left: layout.text_left, top: y_center - 19.0, right: layout.text_right, bottom: y_center - 1.0 };
    let body_r = D2D_RECT_F { left: layout.text_left, top: y_center + 1.0, right: layout.text_right, bottom: y_center + 19.0 };

    // 标题主色 + 来源小色点自然呼应，正文柔和次色，绝不糊成一片！
    fonts.draw_str(ctx, &fonts.title_zh, &title, title_r, palette.text_primary, text_align);
    let body_col = if preset.prefers_dark_chrome() {
        palette.text_secondary
    } else {
        palette.text_primary.with_alpha(0.72)
    };
    fonts.draw_str(ctx, &fonts.body_zh, &msg, body_r, body_col, text_align);

    // 底部独立物理展开耳 / 下巴 / 水滴坠的极简呼吸指示短线（通知态也不显空洞）
    let mx = (body.left + body.right) * 0.5;
    let tab_bar = match preset {
        ThemePreset::FlipClock => Some((mx, body.bottom + 5.5, 10.0)),
        ThemePreset::MechaFrost => Some((mx, body.bottom + 9.0, 8.0)),
        ThemePreset::LabAcrylic => Some((body.right - 52.0, body.bottom + 5.8, 8.0)),
        ThemePreset::CrescentGlass => Some((mx, body.bottom + 11.0, 6.0)),
        _ => None,
    };
    if let Some((tx, ty, half_w)) = tab_bar {
        if let Some(tb) = solid_brush(ctx, palette.text_muted.with_alpha(0.55)) {
            unsafe {
                ctx.DrawLine(
                    D2D_POINT_2F { x: tx - half_w, y: ty },
                    D2D_POINT_2F { x: tx + half_w, y: ty },
                    &tb,
                    1.6,
                    None,
                );
            }
        }
    }

    hits.notify_action_rect = Some(body);
    hits.expand_toggle_rect = layout.btn_rect;
}

/// 按全部 15 款皮肤各自真实的 3D 物理几何结构，返回精准不越界的舱室坐标
fn compute_layout(preset: ThemePreset, body: D2D_RECT_F) -> NotifyChassisLayout {
    let h = body.bottom - body.top;
    let hy = h * 0.5;
    let mid_y = (body.top + body.bottom) * 0.5;

    match preset {
        // 琥珀吹制玻璃：左珠变色，主双峰腹排文字，右圆润尾泡正好做「查看」圆键！
        ThemePreset::AmberDrop => {
            let orb_r = (h * 0.215).clamp(16.0, 22.0);
            let tail_r = h * 0.335;
            let tail_cx = body.right - tail_r - 3.0;
            NotifyChassisLayout {
                text_left: body.left + orb_r * 2.0 + 36.0,
                text_right: tail_cx - tail_r - 22.0,
                btn_rect: D2D_RECT_F { left: tail_cx - 21.0, top: mid_y - 12.0, right: tail_cx + 21.0, bottom: mid_y + 12.0 },
                btn_radius: 12.0,
                flip_wide_screen: None,
                mini_dot_center: None,
            }
        }
        // 机械翻页铝表：左滚花表冠变色，中央融合成超宽深黑翻页信息大屏，右黑窗变「查看」键！
        ThemePreset::FlipClock => NotifyChassisLayout {
            text_left: body.left + hy * 2.0 + 24.0,
            text_right: body.right - 96.0,
            btn_rect: D2D_RECT_F { left: body.right - 72.0, top: mid_y - 18.0, right: body.right - 18.0, bottom: mid_y + 18.0 },
            btn_radius: 5.0,
            flip_wide_screen: Some(D2D_RECT_F {
                left: body.left + hy * 2.0 + 18.0,
                top: mid_y - 21.0,
                right: body.right - 88.0,
                bottom: mid_y + 21.0,
            }),
            mini_dot_center: None,
        },
        // 实验室铝亚克力：左橙钮变色，透明阶梯亚克力区排文字，右端 3D 凹陷方盒直接做「查看」键！
        ThemePreset::LabAcrylic => {
            let knob_r = (h * 0.36).clamp(19.0, 26.0);
            NotifyChassisLayout {
                text_left: body.left + knob_r * 1.45 + 42.0,
                text_right: body.right - 88.0,
                btn_rect: D2D_RECT_F { left: body.right - 70.0, top: mid_y - 15.0, right: body.right - 26.0, bottom: mid_y + 15.0 },
                btn_radius: 5.0,
                flip_wide_screen: None,
                mini_dot_center: None,
            }
        }
        // 白瓷机甲四体分体：左圆盾变色，中央斜切白瓷主舱排文字，右独立斜切舱正好做「查看」键！
        ThemePreset::MechaFrost => {
            let pod_r = (h * 0.38).clamp(18.0, 24.0);
            NotifyChassisLayout {
                text_left: body.left + pod_r * 2.0 + 34.0,
                text_right: body.right - 78.0,
                btn_rect: D2D_RECT_F { left: body.right - 46.0, top: mid_y - 13.0, right: body.right - 8.0, bottom: mid_y + 13.0 },
                btn_radius: 8.0,
                flip_wide_screen: None,
                mini_dot_center: None,
            }
        }
        // 液态水银三体分体：左圆球变色，中央收腰主舱排文字，右独立声波舱做「查看」键！
        ThemePreset::LiquidSplit => NotifyChassisLayout {
            text_left: body.left + h * 0.88 + 26.0,
            text_right: body.right - 104.0,
            btn_rect: D2D_RECT_F { left: body.right - 74.0, top: mid_y - 13.0, right: body.right - 12.0, bottom: mid_y + 13.0 },
            btn_radius: 13.0,
            flip_wide_screen: None,
            mini_dot_center: None,
        },
        // 黑钛机甲：左红宝变色，文字与琥珀/翠绿「查看」键全部收在中央深黑防眩屏内！
        ThemePreset::MechaAmber => NotifyChassisLayout {
            text_left: body.left + 78.0,
            text_right: body.right - 154.0,
            btn_rect: D2D_RECT_F { left: body.right - 146.0, top: mid_y - 12.0, right: body.right - 98.0, bottom: mid_y + 12.0 },
            btn_radius: 5.0,
            flip_wide_screen: None,
            mini_dot_center: None,
        },
        // 新月冰弧：左翼珠变色，中央宽腹居中排版文字，右翼上扬区显示轻透「查看」键！
        ThemePreset::CrescentGlass => {
            let w = body.right - body.left;
            let half_w = w * 0.475;
            let mx = (body.left + body.right) * 0.5;
            let arch = h * 0.34;
            let rx = mx + half_w * 0.78;
            let ry = (body.bottom - h * 0.36) - arch * 0.78 * 0.78;
            NotifyChassisLayout {
                text_left: body.left + 92.0,
                text_right: body.right - 96.0,
                btn_rect: D2D_RECT_F { left: rx - 22.0, top: ry - 10.5, right: rx + 22.0, bottom: ry + 10.5 },
                btn_radius: 10.5,
                flip_wide_screen: None,
                mini_dot_center: None,
            }
        }
        // 意式洞石实木格栅：严格避开左右 34px 胡桃百叶格栅！
        ThemePreset::TravertineVilla => NotifyChassisLayout {
            text_left: body.left + 64.0,
            text_right: body.right - 104.0,
            btn_rect: D2D_RECT_F { left: body.right - 94.0, top: mid_y - 12.0, right: body.right - 44.0, bottom: mid_y + 12.0 },
            btn_radius: 12.0,
            flip_wide_screen: None,
            mini_dot_center: Some((body.left + 50.0, mid_y)),
        },
        // 真空灯管 / 翡翠水晶 / 欧式胡桃木：安全边距内带优雅柔光指示珠
        ThemePreset::VacuumTube | ThemePreset::EmeraldCrystal | ThemePreset::EuropeanWalnut => NotifyChassisLayout {
            text_left: body.left + 58.0,
            text_right: body.right - 98.0,
            btn_rect: D2D_RECT_F { left: body.right - 88.0, top: mid_y - 12.0, right: body.right - 36.0, bottom: mid_y + 12.0 },
            btn_radius: 12.0,
            flip_wide_screen: None,
            mini_dot_center: Some((body.left + 42.0, mid_y)),
        },
        // 光学液玻 / 德系博朗 / 瑞士制表 / 皇家瓷蓝（均自带左端 3D 变色宝石镜头）
        _ => NotifyChassisLayout {
            text_left: body.left + h + 12.0,
            text_right: body.right - 82.0,
            btn_rect: D2D_RECT_F { left: body.right - 74.0, top: mid_y - 12.5, right: body.right - 22.0, bottom: mid_y + 12.5 },
            btn_radius: 12.5,
            flip_wide_screen: None,
            mini_dot_center: None,
        },
    }
}
