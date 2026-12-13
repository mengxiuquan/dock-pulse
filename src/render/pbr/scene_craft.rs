// 5 款 3D 欧洲典藏实体器物物理光追着色器
// 包含：德系博朗陶瓷 (BraunCeramic)、瑞士制表母贝 (SwissHorology)、皇家瓷蓝浮雕 (WedgwoodPorcelain)、
//       意式洞石木栅 (TravertineVilla)、欧式胡桃木黄铜 (EuropeanWalnut)

use std::f32::consts::PI;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;

use super::math3d::{
    bevel_height, guilloche_wave, sd_circle, sd_round_box, smoothstep, value_noise, Vec3,
};
use super::shading::{shade_3d_gem_sphere, shade_ceramic, shade_metal, Color4, ShellVisualMode};

/// 5. 德系博朗 · 陶瓷铝壳（洁净 3D 阳极银铝外圈 + 深凹哑光奶白陶瓷槽 + 物理凸起圆键）
pub fn eval_braun_ceramic(x: f32, y: f32, body: D2D_RECT_F, mode: ShellVisualMode) -> Color4 {
    let cx = (body.left + body.right) * 0.5;
    let cy = (body.top + body.bottom) * 0.5;
    let hx = (body.right - body.left) * 0.5;
    let hy = (body.bottom - body.top) * 0.5;

    let d_out = sd_round_box(x, y, cx, cy, hx, hy, hy);
    if d_out >= 1.5 {
        return Color4::transparent();
    }
    let cov = 1.0 - smoothstep(-0.7, 0.8, d_out);
    let rim = 4.6;
    let d_in = d_out + rim;

    let h_fn = |px: f32, py: f32| -> f32 {
        let do_ = sd_round_box(px, py, cx, cy, hx, hy, hy);
        let outer = bevel_height(do_, rim, 5.2);
        let di = do_ + rim;
        let tray = if di < 0.0 { -bevel_height(di, 5.0, 2.2) } else { 0.0 };
        outer + tray
    };
    let eps = 0.85;
    let n = Vec3::new(-(h_fn(x + eps, y) - h_fn(x - eps, y)) / (2.0 * eps), -(h_fn(x, y + eps) - h_fn(x, y - eps)) / (2.0 * eps), 1.0).norm();

    let mut out = if d_in > -0.5 {
        // 阳极氧化拉丝银铝外框
        let m = shade_metal(n, x, y, Vec3::new(0.84, 0.84, 0.82), 0.28, true, true, 1.0);
        Color4::new(m.x, m.y, m.z, cov)
    } else {
        // 温润奶白哑光陶瓷内槽（带边缘真实下凹微影）
        let ao = smoothstep(0.0, 5.0, -d_in) * 0.12 + 0.88;
        let c = shade_ceramic(n, x, y, Vec3::new(0.95, 0.94, 0.91), 0.42, true, ao);
        Color4::new(c.x, c.y, c.z, cov)
    };

    // 左端物理微凸奶白圆键 + Dieter Rams 工业亮橙圆芯
    let btn_cx = body.left + hy + 1.0;
    let btn_r = (hy * 0.56).clamp(15.0, 21.0);
    let d_bsh = sd_circle(x - 2.0, y - 2.8, btn_cx, cy, btn_r + 0.8);
    let d_btn = sd_circle(x, y, btn_cx, cy, btn_r);
    if d_bsh < 4.5 && d_btn >= 0.0 {
        let sh = (1.0 - smoothstep(-1.0, 4.5, d_bsh)) * 0.24;
        out.r *= 1.0 - sh;
        out.g *= 1.0 - sh;
        out.b *= 1.0 - sh;
    }
    if d_btn < 0.8 {
        let dx = (x - btn_cx) / btn_r;
        let dy = (y - cy) / btn_r;
        let rad = dx.hypot(dy);
        let col = if rad > 0.36 {
            let z = (1.0 - (dx * dx + dy * dy).min(0.98) * 0.55).sqrt();
            let nb = Vec3::new(dx * 0.65, dy * 0.65, z).norm();
            let c = shade_ceramic(nb, x, y, Vec3::new(0.97, 0.96, 0.94), 0.55, true, 1.0);
            Color4::new(c.x, c.y, c.z, 1.0)
        } else {
            let (ghi, gmid, gdeep) = mode.override_gem_colors().unwrap_or((
                Vec3::new(1.0, 0.54, 0.24),
                Vec3::new(0.92, 0.34, 0.14),
                Vec3::new(0.62, 0.18, 0.06),
            ));
            shade_3d_gem_sphere(x, y, btn_cx, cy, btn_r * 0.36, ghi, gmid, gdeep)
        };
        out = Color4::new(col.r, col.g, col.b, 1.0 - smoothstep(-0.6, 0.7, d_btn)).over(out);
    }
    out
}

/// 6. 瑞士制表 · 珍珠母贝（双阶 3D 银铂与 18K 鎏金表壳 + 真实 Guilloché 车床机雕法线盘 + 切面红/绿宝石表冠）
pub fn eval_swiss_horology(x: f32, y: f32, body: D2D_RECT_F, mode: ShellVisualMode) -> Color4 {
    let cx = (body.left + body.right) * 0.5;
    let cy = (body.top + body.bottom) * 0.5;
    let hx = (body.right - body.left) * 0.5;
    let hy = (body.bottom - body.top) * 0.5;

    let d_out = sd_round_box(x, y, cx, cy, hx, hy, 12.0);
    if d_out >= 1.5 {
        return Color4::transparent();
    }
    let cov = 1.0 - smoothstep(-0.7, 0.8, d_out);
    let d_gold = sd_round_box(x, y, cx, cy, hx - 4.0, hy - 4.0, 9.0);
    let d_dial = sd_round_box(x, y, cx, cy, hx - 8.0, hy - 7.5, (hy - 7.5).max(8.0));

    let h_fn = |px: f32, py: f32| -> f32 {
        let o = bevel_height(sd_round_box(px, py, cx, cy, hx, hy, 12.0), 4.5, 6.0);
        let g = bevel_height(sd_round_box(px, py, cx, cy, hx - 4.0, hy - 4.0, 9.0), 3.2, 2.2);
        let di = sd_round_box(px, py, cx, cy, hx - 8.0, hy - 7.5, (hy - 7.5).max(8.0));
        let sink = if di < 0.0 { -bevel_height(di, 4.5, 3.0) } else { 0.0 };
        o + g + sink
    };
    let eps = 0.85;
    let n = Vec3::new(-(h_fn(x + eps, y) - h_fn(x - eps, y)) / (2.0 * eps), -(h_fn(x, y + eps) - h_fn(x, y - eps)) / (2.0 * eps), 1.0).norm();

    let mut out = if d_gold > 0.0 {
        // 外圈抛光精钢银铂表壳
        let pt = shade_metal(n, x, y, Vec3::new(0.84, 0.83, 0.80), 0.18, true, true, 1.0);
        Color4::new(pt.x, pt.y, pt.z, cov)
    } else if d_dial > 0.0 {
        // 中层 18K 鎏金抛光表圈
        let au = shade_metal(n, x, y, Vec3::new(0.88, 0.74, 0.42), 0.16, false, true, 1.0);
        Color4::new(au.x, au.y, au.z, cov)
    } else {
        // 珍珠母贝 Guilloché 车床机雕内盘（真实微雕波纹法线扰动 + 柔和虹彩珠光！）
        let gw = guilloche_wave(x, y, cx, cy);
        let n_dial = Vec3::new(n.x + gw * 0.06, n.y + gw * 0.06, n.z).norm();
        let ao = smoothstep(0.0, 5.0, -d_dial) * 0.14 + 0.86;
        let irid = ((x * 0.04 + y * 0.06).sin() * 0.025).clamp(-0.03, 0.03);
        let pearl = Vec3::new(0.95 + irid, 0.94, 0.91 - irid);
        let c = shade_ceramic(n_dial, x, y, pearl, 0.65, true, ao);
        Color4::new(c.x, c.y, c.z, cov)
    };

    // 左端 3D 精钢爪托切面红宝石表冠
    let cr_cx = body.left + hy + 4.0;
    let cr_r = (hy * 0.48).clamp(14.0, 19.0);
    let d_cr = sd_circle(x, y, cr_cx, cy, cr_r);
    if d_cr < 1.0 {
        let dx = (x - cr_cx) / cr_r;
        let dy = (y - cy) / cr_r;
        let rad = dx.hypot(dy);
        let col = if rad > 0.66 {
            let petals = (dy.atan2(dx) * 10.0).sin() * 0.35;
            let nc = Vec3::new(dx + petals, dy - petals, 0.65).norm();
            let m = shade_metal(nc, x, y, Vec3::new(0.84, 0.84, 0.82), 0.16, false, true, 1.0);
            Color4::new(m.x, m.y, m.z, 1.0)
        } else {
            let (ghi, gmid, gdeep) = mode.override_gem_colors().unwrap_or((
                Vec3::new(0.98, 0.34, 0.48),
                Vec3::new(0.72, 0.08, 0.22),
                Vec3::new(0.28, 0.02, 0.08),
            ));
            shade_3d_gem_sphere(x, y, cr_cx, cy, cr_r * 0.66, ghi, gmid, gdeep)
        };
        out = Color4::new(col.r, col.g, col.b, 1.0 - smoothstep(-0.6, 0.7, d_cr)).over(out);
    }
    out
}

/// 7. 皇家瓷蓝 · 鎏金浮雕（韦奇伍德莫兰迪釉蓝骨瓷 + 3D 洁白浮雕珍珠滚边 + 鎏金内框 + 骨瓷白釉内盘）
pub fn eval_wedgwood_porcelain(x: f32, y: f32, body: D2D_RECT_F, mode: ShellVisualMode) -> Color4 {
    let cx = (body.left + body.right) * 0.5;
    let cy = (body.top + body.bottom) * 0.5;
    let hx = (body.right - body.left) * 0.5;
    let hy = (body.bottom - body.top) * 0.5;

    let d_out = sd_round_box(x, y, cx, cy, hx, hy, hy);
    if d_out >= 1.5 {
        return Color4::transparent();
    }
    let cov = 1.0 - smoothstep(-0.7, 0.8, d_out);
    let d_inner = d_out + 9.0;

    let h_fn = |px: f32, py: f32| -> f32 {
        let base = bevel_height(sd_round_box(px, py, cx, cy, hx, hy, hy), 7.5, 6.2);
        let di = sd_round_box(px, py, cx, cy, hx, hy, hy) + 9.0;
        let well = if di < 0.0 { -bevel_height(di, 3.5, 1.8) } else { 0.0 };
        // 外瓷圈上周期性 3D 立体珍珠浮雕凸点！
        let on_band = (di > 1.5 && di < 7.0) && (px > body.left + hy && px < body.right - hy);
        let pearl = if on_band {
            let phase = (((px - cx) * 0.52).cos()).max(0.0).powf(4.0);
            phase * 1.4
        } else {
            0.0
        };
        base + well + pearl
    };
    let eps = 0.85;
    let n = Vec3::new(-(h_fn(x + eps, y) - h_fn(x - eps, y)) / (2.0 * eps), -(h_fn(x, y + eps) - h_fn(x, y - eps)) / (2.0 * eps), 1.0).norm();

    let is_gold_rim = (d_out > -1.8) || (d_inner.abs() < 1.25);
    let mut col = if is_gold_rim {
        shade_metal(n, x, y, Vec3::new(0.86, 0.72, 0.42), 0.20, false, true, 1.0)
    } else if d_inner > 0.0 {
        // 韦奇伍德雾霾蓝骨瓷 + 洁白立体浮雕珠
        let on_pearl = (d_inner > 2.2 && d_inner < 6.4) && (x > body.left + hy && x < body.right - hy) && ((x - cx) * 0.52).cos() > 0.65;
        let alb = if on_pearl { Vec3::new(0.98, 0.97, 0.95) } else { Vec3::new(0.48, 0.60, 0.74) };
        shade_ceramic(n, x, y, alb, 0.70, true, 1.0)
    } else {
        let ao = smoothstep(0.0, 4.5, -d_inner) * 0.12 + 0.88;
        shade_ceramic(n, x, y, Vec3::new(0.98, 0.96, 0.92), 0.72, true, ao)
    };
    let _ = PI;
    let mut out = Color4::new(col.x, col.y, col.z, cov);

    // 左端鎏金托盘珊瑚朱红/通知变色宝石
    let (ghi, gmid, gdeep) = mode.override_gem_colors().unwrap_or((
        Vec3::new(0.98, 0.54, 0.44),
        Vec3::new(0.86, 0.34, 0.26),
        Vec3::new(0.48, 0.16, 0.12),
    ));
    let g = shade_3d_gem_sphere(x, y, body.left + hy + 4.0, cy, (hy * 0.34).clamp(10.0, 14.0), ghi, gmid, gdeep);
    col = Vec3::new(out.r, out.g, out.b);
    let _ = col;
    out = g.over(out);
    out
}

/// 8. 意式洞石 · 实木格栅（3D 香槟金椭圆框 + 左右真实 3D 凹凸深胡桃木百叶竖棱 + 天然孔隙洞石大理石面板！）
pub fn eval_travertine_villa(x: f32, y: f32, body: D2D_RECT_F, _mode: ShellVisualMode) -> Color4 {
    let cx = (body.left + body.right) * 0.5;
    let cy = (body.top + body.bottom) * 0.5;
    let hx = (body.right - body.left) * 0.5;
    let hy = (body.bottom - body.top) * 0.5;

    let d_out = sd_round_box(x, y, cx, cy, hx, hy, hy);
    if d_out >= 1.5 {
        return Color4::transparent();
    }
    let cov = 1.0 - smoothstep(-0.7, 0.8, d_out);
    let rim = 3.8;
    let d_in = d_out + rim;
    let cap_x = 34.0;
    let in_wood = x < body.left + cap_x || x > body.right - cap_x;

    let h_fn = |px: f32, py: f32| -> f32 {
        let do_ = sd_round_box(px, py, cx, cy, hx, hy, hy);
        let base = bevel_height(do_, rim, 5.2);
        let is_w = px < body.left + cap_x || px > body.right - cap_x;
        // 两端深胡桃木真实 3D 凹凸半圆柱百叶竖棱高度场！
        let flute = if do_ + rim < 0.0 && is_w {
            (((px * 1.45).sin()) * 1.4).clamp(-1.4, 1.4)
        } else {
            0.0
        };
        base + flute
    };
    let eps = 0.8;
    let n = Vec3::new(-(h_fn(x + eps, y) - h_fn(x - eps, y)) / (2.0 * eps), -(h_fn(x, y + eps) - h_fn(x, y - eps)) / (2.0 * eps), 1.0).norm();

    let col = if d_in > -0.5 {
        shade_metal(n, x, y, Vec3::new(0.84, 0.76, 0.64), 0.24, true, true, 1.0)
    } else if in_wood {
        // 深胡桃木百叶竖棱（暗缝自然凹陷、棱顶温暖木光泽）
        let wood_tone = Vec3::new(0.32, 0.20, 0.12).lerp(Vec3::new(0.46, 0.30, 0.19), (x * 1.45).sin() * 0.5 + 0.5);
        shade_ceramic(n, x, y, wood_tone, 0.30, true, 0.94)
    } else {
        // 天然意大利暖灰洞石：水平沉积层理微纹 + 微米石孔！
        let strata = value_noise(x * 0.035, y * 0.32);
        let pore = smoothstep(0.82, 0.94, value_noise(x * 0.55, y * 1.25)) * 0.14;
        let stone = Vec3::new(0.88, 0.84, 0.77).lerp(Vec3::new(0.95, 0.92, 0.87), strata).mul(1.0 - pore);
        let ao = smoothstep(0.0, 4.0, -d_in) * 0.10 + 0.90;
        shade_ceramic(n, x, y, stone, 0.22, true, ao)
    };
    Color4::new(col.x, col.y, col.z, cov)
}

/// 9. 欧式胡桃木 · 复古黄铜（3D 拉丝复古黄铜双嵌边 + 真实多层油漆木纹光泽弧面 + 暗角手工包浆）
pub fn eval_european_walnut(x: f32, y: f32, body: D2D_RECT_F, _mode: ShellVisualMode) -> Color4 {
    let cx = (body.left + body.right) * 0.5;
    let cy = (body.top + body.bottom) * 0.5;
    let hx = (body.right - body.left) * 0.5;
    let hy = (body.bottom - body.top) * 0.5;

    let d_out = sd_round_box(x, y, cx, cy, hx, hy, hy * 0.92);
    if d_out >= 1.5 {
        return Color4::transparent();
    }
    let cov = 1.0 - smoothstep(-0.7, 0.8, d_out);
    let h_fn = |px: f32, py: f32| -> f32 { bevel_height(sd_round_box(px, py, cx, cy, hx, hy, hy * 0.92), 6.0, 6.2) };
    let eps = 0.85;
    let n = Vec3::new(-(h_fn(x + eps, y) - h_fn(x - eps, y)) / (2.0 * eps), -(h_fn(x, y + eps) - h_fn(x, y - eps)) / (2.0 * eps), 1.0).norm();

    let is_brass = (d_out > -2.4) || ((d_out + 5.5).abs() < 0.75);
    let col = if is_brass {
        shade_metal(n, x, y, Vec3::new(0.84, 0.68, 0.38), 0.22, true, true, 1.0)
    } else {
        // 深度烘焙黑胡桃木流纹 + 手工木蜡油清漆光泽
        let w1 = value_noise(x * 0.045, y * 0.26);
        let swirl = (x * 0.05 + w1 * 4.5).sin() * 0.5 + 0.5;
        let wood = Vec3::new(0.14, 0.08, 0.045).lerp(Vec3::new(0.32, 0.19, 0.11), swirl);
        let ao = smoothstep(0.0, 6.5, -d_out) * 0.22 + 0.78;
        shade_ceramic(n, x, y, wood, 0.72, true, ao)
    };
    Color4::new(col.x, col.y, col.z, cov)
}
