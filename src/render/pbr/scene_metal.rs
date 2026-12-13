// 6 款 3D 金属 / 机甲 / 机械仪器 / 水晶物理光追着色器
// 包含：机械翻页铝表 (FlipClock)、实验室铝亚克力 (LabAcrylic)、白瓷机甲 (MechaFrost)、
//       黑钛机甲 (MechaAmber)、赛博真空灯管 (VacuumTube)、翡翠多面水晶 (EmeraldCrystal)

use std::f32::consts::PI;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;

use super::math3d::{
    bevel_height, sd_circle, sd_polygon, sd_round_box, smin, smoothstep, Vec3,
};
use super::shading::{shade_3d_gem_sphere, shade_blown_glass, shade_metal, Color4, ShellVisualMode};

/// 通用 3D 凹陷金属一字槽精密螺丝叠加器
fn apply_3d_screw(base: Color4, x: f32, y: f32, sx: f32, sy: f32, r: f32, gold: bool) -> Color4 {
    let d = sd_circle(x, y, sx, sy, r + 1.0);
    if d > 1.2 {
        return base;
    }
    let dx = (x - sx) / r;
    let dy = (y - sy) / r;
    let rad = dx.hypot(dy);
    if rad > 1.0 {
        // 凹孔边缘微暗影与下高光
        let rim_t = 1.0 - smoothstep(1.0, 1.38, rad);
        let shade = if dy < 0.0 { 1.0 - 0.38 * rim_t } else { 1.0 + 0.16 * rim_t };
        return Color4::new((base.r * shade).clamp(0.0, 1.0), (base.g * shade).clamp(0.0, 1.0), (base.b * shade).clamp(0.0, 1.0), base.a);
    }
    let z = (1.0 - (dx * dx + dy * dy).min(0.99)).sqrt();
    let n = Vec3::new(dx * 0.7, dy * 0.7, z).norm();
    let tint = if gold { Vec3::new(0.88, 0.72, 0.36) } else { Vec3::new(0.84, 0.86, 0.89) };
    let mut col = shade_metal(n, x, y, tint, 0.24, false, gold, 1.0);
    // 斜 30° 凹陷一字槽
    let slot_dist = (dx * 0.52 - dy * 0.85).abs();
    if slot_dist < 0.22 && rad < 0.82 {
        col = col.mul(0.28);
    }
    Color4::new(col.x, col.y, col.z, 1.0)
}

/// 14. 机械翻页 · 拉丝铝表（洁净 MacBook 级 CNC 阳极细砂银铝机身 + 32 齿 3D 滚花红/绿宝石表冠 + 凹孔螺丝）
pub fn eval_flip_clock(x: f32, y: f32, body: D2D_RECT_F, mode: ShellVisualMode) -> Color4 {
    let cx = (body.left + body.right) * 0.5;
    let cy = (body.top + body.bottom) * 0.5;
    let hx = (body.right - body.left) * 0.5;
    let hy = (body.bottom - body.top) * 0.5;

    let chin_pts = [
        (cx - 50.0, body.bottom - 5.0),
        (cx + 50.0, body.bottom - 5.0),
        (cx + 36.0, body.bottom + 12.0),
        (cx - 36.0, body.bottom + 12.0),
    ];
    let sdf_all = |px: f32, py: f32| -> f32 {
        let d_body = sd_round_box(px, py, cx, cy, hx, hy, hy);
        let d_chin = sd_polygon(px, py, &chin_pts) - 1.5;
        smin(d_body, d_chin, 4.5)
    };

    let d = sdf_all(x, y);
    if d >= 1.5 {
        return Color4::transparent();
    }
    let cov = 1.0 - smoothstep(-0.7, 0.8, d);
    if cov <= 0.001 {
        return Color4::transparent();
    }

    // 3D 倒角高度场（外缘细腻 4.5px CNC 金属圆弧倒角 + 略微内沉的中控平面）
    let h_fn = |px: f32, py: f32| -> f32 {
        let sd = sdf_all(px, py);
        let outer = bevel_height(sd, 5.2, 6.2);
        // 机身外环一圈微凸跑道亮筋
        let d_in = sd_round_box(px, py, cx, cy, hx - 3.6, hy - 3.6, (hy - 3.6).max(4.0));
        let groove = if d_in < 0.0 { -0.65 * smoothstep(0.0, 2.2, -d_in) } else { 0.0 };
        outer + groove
    };
    let eps = 0.85;
    let dzdx = (h_fn(x + eps, y) - h_fn(x - eps, y)) / (2.0 * eps);
    let dzdy = (h_fn(x, y + eps) - h_fn(x, y - eps)) / (2.0 * eps);
    let n = Vec3::new(-dzdx, -dzdy, 1.0).norm();

    // 洁净高明度阳极氧化细砂银铝（彻底消除粗糙脏黑条纹！）
    let alum = shade_metal(n, x, y, Vec3::new(0.90, 0.91, 0.93), 0.34, false, false, 1.0);
    let mut out = Color4::new(alum.x, alum.y, alum.z, cov);

    // 左端 3D 精密滚花金属刻度表冠 + 深邃红宝石光学球镜头
    let bezel_cx = body.left + hy;
    let bezel_r = (hy * 0.78).clamp(20.0, 29.0);
    let d_bez = sd_circle(x, y, bezel_cx, cy, bezel_r);
    // 表冠向铝板右下投下的真实接触阴影
    let d_bsh = sd_circle(x - 2.2, y - 3.2, bezel_cx, cy, bezel_r + 0.8);
    if d_bsh < 5.0 && d_bez >= 0.0 {
        let sh = (1.0 - smoothstep(-1.0, 5.0, d_bsh)) * 0.34;
        out.r *= 1.0 - sh;
        out.g *= 1.0 - sh;
        out.b *= 1.0 - sh;
    }
    if d_bez < 0.8 {
        let dx = x - bezel_cx;
        let dy = y - cy;
        let rad = dx.hypot(dy) / bezel_r;
        let ang = dy.atan2(dx);
        let col = if rad > 0.62 {
            // 32 齿 3D 滚花法线高低起伏 + 内凹斜面反光！
            let knurl = (ang * 32.0).sin() * if rad > 0.80 { 0.42 } else { 0.0 };
            let slope = if rad > 0.78 { 0.95 } else { -0.95 };
            let nb = Vec3::new(
                (dx / bezel_r) * slope - ang.sin() * knurl,
                (dy / bezel_r) * slope + ang.cos() * knurl,
                0.62,
            )
            .norm();
            let m = shade_metal(nb, x, y, Vec3::new(0.85, 0.87, 0.90), 0.22, false, false, 1.0);
            Color4::new(m.x, m.y, m.z, 1.0)
        } else {
            let (ghi, gmid, gdeep) = mode.override_gem_colors().unwrap_or((
                Vec3::new(0.98, 0.34, 0.36),
                Vec3::new(0.66, 0.08, 0.12),
                Vec3::new(0.20, 0.02, 0.04),
            ));
            shade_3d_gem_sphere(x, y, bezel_cx, cy, bezel_r * 0.60, ghi, gmid, gdeep)
        };
        let bcov = 1.0 - smoothstep(-0.6, 0.7, d_bez);
        out = Color4::new(col.r, col.g, col.b, col.a * bcov).over(out);
    }

    // 四颗 3D 拟物凹孔一字槽精密银螺丝
    let sxl = body.left + hy * 2.0 + 10.0;
    let sxr = body.right - 84.0;
    out = apply_3d_screw(out, x, y, sxl, body.top + 11.0, 2.5, false);
    out = apply_3d_screw(out, x, y, sxl, body.bottom - 11.0, 2.5, false);
    out = apply_3d_screw(out, x, y, sxr, body.top + 11.0, 2.5, false);
    out = apply_3d_screw(out, x, y, sxr, body.bottom - 11.0, 2.5, false);

    out.a = (out.a * cov).clamp(0.0, 1.0);
    out
}

/// 12. 实验室铝 · 阶梯亚克力（洁净 CNC 哑光银铝 C 型抱圆 + 左抛光银环穹顶钮 + 3D 阶梯厚亚克力盖）
pub fn eval_lab_acrylic(x: f32, y: f32, body: D2D_RECT_F, mode: ShellVisualMode) -> Color4 {
    let l = body.left;
    let r = body.right;
    let t = body.top;
    let b = body.bottom;
    let h = b - t;
    let cy = (t + b) * 0.5;

    let knob_r = (h * 0.36).clamp(19.0, 26.0);
    let knob_cx = l + knob_r + 2.0;

    // 1. CNC 银白铝底座（左端精确圆弧 C 型内切凹湾）+ 右下独立小拉舌
    let base_l = l + knob_r * 1.45;
    let base_cx = (base_l + r) * 0.5;
    let base_hx = (r - base_l) * 0.5;
    let base_hy = h * 0.48;

    let tab_cx = r - 52.0;
    let tab_cy = b + 5.5;

    let sdf_base = |px: f32, py: f32| -> f32 {
        let box_d = sd_round_box(px, py, base_cx, cy, base_hx, base_hy, 6.0);
        let cutout = -sd_circle(px, py, knob_cx, cy, knob_r + 5.0);
        let with_cut = box_d.max(cutout);
        let tab_d = sd_round_box(px, py, tab_cx, tab_cy, 17.5, 8.0, 4.0);
        with_cut.min(tab_d)
    };

    // 2. 浮扣 3D 阶梯厚透明亚克力面板（顶左抬高阶梯倒角！）
    let ac_l = base_l + 30.0;
    let ac_r = r - 8.0;
    let ac_t = t + 5.0;
    let ac_b = b - 6.0;
    let step_x = ac_l + (ac_r - ac_l) * 0.38;
    let ac_pts = [
        (ac_l, ac_t - 3.0),
        (step_x, ac_t - 3.0),
        (step_x + 11.0, ac_t + 3.0),
        (ac_r, ac_t + 3.0),
        (ac_r, ac_b),
        (ac_l, ac_b),
    ];
    let sdf_ac = |px: f32, py: f32| -> f32 { sd_polygon(px, py, &ac_pts) - 3.5 };

    // 3. 左端独立 CNC 抛光银环炽橙红圆钮
    let d_knob = sd_circle(x, y, knob_cx, cy, knob_r);
    if d_knob < 1.2 {
        let cov = 1.0 - smoothstep(-0.7, 0.8, d_knob);
        let dx = (x - knob_cx) / knob_r;
        let dy = (y - cy) / knob_r;
        let rad = dx.hypot(dy);
        let col = if rad > 0.64 {
            // CNC 抛光金属斜面外圈
            let slope = if rad > 0.82 { 0.92 } else { -0.92 };
            let n = Vec3::new(dx * slope, dy * slope, 0.58).norm();
            let m = shade_metal(n, x, y, Vec3::new(0.88, 0.88, 0.86), 0.16, true, true, 1.0);
            Color4::new(m.x, m.y, m.z, 1.0)
        } else {
            let (ghi, gmid, gdeep) = mode.override_gem_colors().unwrap_or((
                Vec3::new(1.0, 0.54, 0.16),
                Vec3::new(0.92, 0.22, 0.05),
                Vec3::new(0.42, 0.06, 0.02),
            ));
            shade_3d_gem_sphere(x, y, knob_cx, cy, knob_r * 0.63, ghi, gmid, gdeep)
        };
        return Color4::new(col.r, col.g, col.b, col.a * cov);
    }

    let d_base = sdf_base(x, y);
    let d_ac = sdf_ac(x, y);
    if d_base >= 1.5 && d_ac >= 1.5 {
        return Color4::transparent();
    }

    let mut out = Color4::transparent();
    if d_base < 1.5 {
        let cov = 1.0 - smoothstep(-0.7, 0.8, d_base);
        let h_b = |px: f32, py: f32| -> f32 { bevel_height(sdf_base(px, py), 4.0, 4.8) };
        let eps = 0.8;
        let n = Vec3::new(-(h_b(x + eps, y) - h_b(x - eps, y)) / (2.0 * eps), -(h_b(x, y + eps) - h_b(x, y - eps)) / (2.0 * eps), 1.0).norm();
        let metal = shade_metal(n, x, y, Vec3::new(0.90, 0.89, 0.87), 0.38, false, true, 1.0);
        out = Color4::new(metal.x, metal.y, metal.z, cov);

        // 左圆钮与阶梯亚克力投在铝底座上的真实定向深阴影！
        let d_ksh = sd_circle(x - 3.5, y - 4.0, knob_cx, cy, knob_r + 1.0);
        let d_ash = sdf_ac(x - 2.5, y - 3.5);
        let sh_k = (1.0 - smoothstep(-1.0, 6.0, d_ksh)) * 0.36;
        let sh_a = (1.0 - smoothstep(-1.0, 5.0, d_ash)) * 0.32;
        let sh = sh_k.max(sh_a);
        out.r *= 1.0 - sh;
        out.g *= 1.0 - sh;
        out.b *= 1.0 - sh;

        // 四颗极精巧铝座一字微螺钉
        out = apply_3d_screw(out, x, y, r - 76.0, t + 4.5, 1.8, false);
        out = apply_3d_screw(out, x, y, r - 76.0, b - 4.5, 1.8, false);
        out = apply_3d_screw(out, x, y, r - 24.0, t + 4.5, 1.8, false);
        out = apply_3d_screw(out, x, y, r - 24.0, b - 4.5, 1.8, false);
    }

    // 浮扣 3D 厚透明阶梯亚克力盖板（自带物理 3D 倒角法线 + 玻璃折光厚边 + 右侧深陷方形声波凹盒！）
    if d_ac < 1.5 {
        let cov = 1.0 - smoothstep(-0.7, 0.8, d_ac);
        let eq_cx = r - 48.0;
        let eq_cy = cy + 0.5;
        let h_a = |px: f32, py: f32| -> f32 {
            let outer = bevel_height(sdf_ac(px, py), 5.5, 6.5);
            // 右端内凹方形声波盒真实 3D 下陷高度场！
            let d_eq = sd_round_box(px, py, eq_cx, eq_cy, 28.0, h * 0.28, 5.5);
            let cavity = if d_eq < 0.0 { -bevel_height(d_eq, 4.5, 3.8) } else { 0.0 };
            outer + cavity
        };
        let eps = 0.85;
        let n = Vec3::new(-(h_a(x + eps, y) - h_a(x - eps, y)) / (2.0 * eps), -(h_a(x, y + eps) - h_a(x, y - eps)) / (2.0 * eps), 1.0).norm();
        let mut ac = shade_blown_glass(n, 0.65, Vec3::new(0.95, 0.95, 0.94), Vec3::new(0.68, 0.69, 0.68), true, 0.74);
        ac.a = (ac.a * cov).clamp(0.0, 1.0);
        out = ac.over(out);
    }
    out
}

/// 11. 白瓷机甲 · 冰晶分体（真 3D 四体分离斜切冰晶装甲 + 珊瑚红/通知变色核圆盾 + 底部悬浮展开耳！）
pub fn eval_mecha_frost(x: f32, y: f32, body: D2D_RECT_F, mode: ShellVisualMode) -> Color4 {
    let l = body.left;
    let r = body.right;
    let t = body.top;
    let b = body.bottom;
    let h = b - t;
    let cy = (t + b) * 0.5;
    let mx = (l + r) * 0.5;

    let pod_r = (h * 0.38).clamp(18.0, 24.0);
    let pod_cx = l + pod_r + 2.0;

    let ml = l + pod_r * 2.0 + 18.0;
    let mr = r - 64.0;
    let main_pts = [
        (ml + 16.0, t),
        (mx - 40.0, t),
        (mx - 31.0, t + 5.0),
        (mx + 31.0, t + 5.0),
        (mx + 40.0, t),
        (mr + 8.0, t),
        (mr - 2.0, t + 14.0),
        (mr - 2.0, b - 15.0),
        (mr - 16.0, b),
        (mx + 38.0, b),
        (mx + 29.0, b - 5.0),
        (mx - 29.0, b - 5.0),
        (mx - 38.0, b),
        (ml - 4.0, b),
        (ml + 6.0, b - 12.0),
        (ml + 6.0, t + 13.0),
    ];
    let wl = r - 52.0;
    let wr = r - 2.0;
    let wing_pts = [
        (wl + 14.0, t),
        (wr - 2.0, t),
        (wr, b - 14.0),
        (wr - 14.0, b),
        (wl, b),
        (wl, t + 14.0),
    ];
    let tab_pts = [
        (mx - 19.0, b + 3.0),
        (mx + 19.0, b + 3.0),
        (mx + 14.0, b + 15.0),
        (mx - 14.0, b + 15.0),
    ];

    let sdf_all = |px: f32, py: f32| -> f32 {
        let d1 = sd_circle(px, py, pod_cx, cy, pod_r);
        let d2 = sd_polygon(px, py, &main_pts) - 2.0;
        let d3 = sd_polygon(px, py, &wing_pts) - 2.0;
        let d4 = sd_polygon(px, py, &tab_pts) - 1.5;
        d1.min(d2).min(d3).min(d4)
    };

    let d = sdf_all(x, y);
    if d >= 1.5 {
        return Color4::transparent();
    }
    let cov = 1.0 - smoothstep(-0.7, 0.8, d);
    let h_fn = |px: f32, py: f32| -> f32 { bevel_height(sdf_all(px, py), 6.5, 7.5) };
    let eps = 0.85;
    let n = Vec3::new(-(h_fn(x + eps, y) - h_fn(x - eps, y)) / (2.0 * eps), -(h_fn(x, y + eps) - h_fn(x, y - eps)) / (2.0 * eps), 1.0).norm();
    let mut g = shade_blown_glass(n, 0.65, Vec3::new(0.95, 0.97, 1.00), Vec3::new(0.60, 0.68, 0.78), false, 0.82);

    // 左独立冰晶圆盾核心嵌入发光 3D 珊瑚红/通知变色球
    if sd_circle(x, y, pod_cx, cy, pod_r) < 0.0 {
        let (ghi, gmid, gdeep) = mode.override_gem_colors().unwrap_or((
            Vec3::new(1.0, 0.56, 0.44),
            Vec3::new(0.96, 0.28, 0.20),
            Vec3::new(0.56, 0.10, 0.08),
        ));
        let gem = shade_3d_gem_sphere(x, y, pod_cx, cy, pod_r * 0.40, ghi, gmid, gdeep);
        g = gem.over(g);
    }
    Color4::new(g.r, g.g, g.b, g.a * cov)
}

/// 1. 黑钛机甲 · 琥珀仪表（真 CNC 八角斜切喷砂黑钛装甲 + 内凹深黑玻璃仪表屏 + 四颗黄铜六角螺钉 + 左光学宝石眼！）
pub fn eval_mecha_amber(x: f32, y: f32, body: D2D_RECT_F, mode: ShellVisualMode) -> Color4 {
    let l = body.left;
    let r = body.right;
    let t = body.top;
    let b = body.bottom;
    let h = b - t;
    let cy = (t + b) * 0.5;
    let bev = 22.0;

    let armor_pts = [
        (l + bev, t),
        (r - bev, t),
        (r, t + h * 0.34),
        (r, b - h * 0.34),
        (r - bev, b),
        (l + bev, b),
        (l, b - h * 0.34),
        (l, t + h * 0.34),
    ];
    let sdf_armor = |px: f32, py: f32| -> f32 { sd_polygon(px, py, &armor_pts) - 1.5 };
    let d = sdf_armor(x, y);
    if d >= 1.5 {
        return Color4::transparent();
    }
    let cov = 1.0 - smoothstep(-0.7, 0.8, d);

    let scr_l = l + 68.0;
    let scr_r = r - 92.0;
    let scr_cx = (scr_l + scr_r) * 0.5;
    let scr_hx = (scr_r - scr_l) * 0.5;
    let scr_hy = h * 0.38;
    let d_scr = sd_round_box(x, y, scr_cx, cy, scr_hx, scr_hy, 6.0);

    let h_fn = |px: f32, py: f32| -> f32 {
        let base = bevel_height(sdf_armor(px, py), 6.5, 7.2);
        let ds = sd_round_box(px, py, scr_cx, cy, scr_hx, scr_hy, 6.0);
        let well = if ds < 0.0 { -bevel_height(ds, 3.5, 3.2) } else { 0.0 };
        base + well
    };
    let eps = 0.85;
    let n = Vec3::new(-(h_fn(x + eps, y) - h_fn(x - eps, y)) / (2.0 * eps), -(h_fn(x, y + eps) - h_fn(x, y - eps)) / (2.0 * eps), 1.0).norm();

    let mut out = if d_scr < -1.2 {
        // 深黑防眩光学玻璃仪表屏 + 微弱琥珀顶部反射辉光
        let gloss = shade_metal(n, x, y, Vec3::new(0.06, 0.065, 0.075), 0.14, false, true, 0.92);
        Color4::new(gloss.x, gloss.y, gloss.z, cov)
    } else {
        // 枪灰喷砂黑钛合金装甲
        let ti = shade_metal(n, x, y, Vec3::new(0.24, 0.25, 0.28), 0.34, true, true, 1.0);
        // 上下边缘受温暖琥珀背光映照的细腻暖金反射（修正右端衰减对称平滑过渡！）
        let edge_glow = (1.0 - smoothstep(0.0, 5.5, (y - t).min(b - y)))
            * smoothstep(l + 60.0, l + 130.0, x)
            * (1.0 - smoothstep(r - 130.0, r - 60.0, x));
        Color4::new((ti.x + edge_glow * 0.52).min(1.0), (ti.y + edge_glow * 0.32).min(1.0), (ti.z + edge_glow * 0.12).min(1.0), cov)
    };

    // 左端深凹红宝石/通知绿宝石光学仪眼
    let (ghi, gmid, gdeep) = mode.override_gem_colors().unwrap_or((
        Vec3::new(1.0, 0.42, 0.36),
        Vec3::new(0.82, 0.12, 0.10),
        Vec3::new(0.24, 0.02, 0.02),
    ));
    let gem = shade_3d_gem_sphere(x, y, l + 36.0, cy, (h * 0.25).clamp(11.0, 15.0), ghi, gmid, gdeep);
    out = gem.over(out);

    // 四颗黄铜精密微螺钉
    out = apply_3d_screw(out, x, y, l + 58.0, t + 10.0, 2.2, true);
    out = apply_3d_screw(out, x, y, l + 58.0, b - 10.0, 2.2, true);
    out = apply_3d_screw(out, x, y, r - 82.0, t + 10.0, 2.2, true);
    out = apply_3d_screw(out, x, y, r - 82.0, b - 10.0, 2.2, true);
    out
}

/// 3. 赛博玻璃 · 真空灯管（真 3D 圆柱高透黑曜玻璃管 + 左右 3D 滚花旋钮金属端盖 + 橘紫霓虹管壁折射！）
pub fn eval_vacuum_tube(x: f32, y: f32, body: D2D_RECT_F, _mode: ShellVisualMode) -> Color4 {
    let l = body.left;
    let r = body.right;
    let t = body.top;
    let b = body.bottom;
    let h = b - t;
    let cy = (t + b) * 0.5;
    let cap_w = 24.0;

    // 1. 左右 3D 圆柱滚花金属旋钮端盖
    let d_lc = sd_round_box(x, y, l + cap_w * 0.5, cy, cap_w * 0.5, h * 0.5, 5.0);
    let d_rc = sd_round_box(x, y, r - cap_w * 0.5, cy, cap_w * 0.5, h * 0.5, 5.0);
    let d_cap = d_lc.min(d_rc);
    if d_cap < 1.0 {
        let cov = 1.0 - smoothstep(-0.7, 0.7, d_cap);
        let ny = ((y - cy) / (h * 0.5)).clamp(-0.98, 0.98);
        let nz = (1.0 - ny * ny).sqrt();
        // 真实圆柱滚花横向锯齿法线扰动！
        let knurl = ((y * 1.8).sin()) * 0.34;
        let n = Vec3::new(0.0, ny + knurl, nz).norm();
        let m = shade_metal(n, x, y, Vec3::new(0.32, 0.34, 0.38), 0.24, false, false, 1.0);
        return Color4::new(m.x, m.y, m.z, cov);
    }

    // 2. 中央 3D 圆柱透明玻璃真空管（真实圆柱面法线 + 橘左紫右内壁折射辉光 + 顶部极锐镜面亮管带！）
    let tube_cx = (l + r) * 0.5;
    let tube_hx = (r - l) * 0.5 - cap_w + 4.0;
    let tube_hy = h * 0.45;
    let d_tube = sd_round_box(x, y, tube_cx, cy, tube_hx, tube_hy, 6.0);
    if d_tube >= 1.5 {
        return Color4::transparent();
    }
    let cov = 1.0 - smoothstep(-0.7, 0.8, d_tube);
    let ny = ((y - cy) / tube_hy).clamp(-0.99, 0.99);
    let nz = (1.0 - ny * ny).sqrt();
    let n = Vec3::new(0.0, ny, nz).norm();

    let u_x = ((x - (l + cap_w)) / (r - l - cap_w * 2.0)).clamp(0.0, 1.0);
    let neon = Vec3::new(0.95, 0.38, 0.14).lerp(Vec3::new(0.68, 0.24, 0.96), u_x);
    let mut g = shade_blown_glass(n, nz, Vec3::new(0.06, 0.07, 0.10), neon.mul(0.85), false, 0.90);
    // 圆柱玻璃顶面锐利水平高光条（像真实电子真空管！）
    let cyl_sheen = (-(((ny + 0.66) / 0.12).powi(2))).exp() * 0.62;
    g.r = (g.r + cyl_sheen).min(1.0);
    g.g = (g.g + cyl_sheen).min(1.0);
    g.b = (g.b + cyl_sheen).min(1.0);
    Color4::new(g.r, g.g, g.b, g.a * cov)
}

/// 4. 翡翠棱镜 · 黑曜水晶（真 3D 钻石切割多面体法线 + 翡翠晶棱高光 + 内部墨绿透明吸收！）
pub fn eval_emerald_crystal(x: f32, y: f32, body: D2D_RECT_F, _mode: ShellVisualMode) -> Color4 {
    let l = body.left;
    let r = body.right;
    let t = body.top;
    let b = body.bottom;
    let w = r - l;
    let h = b - t;
    let cut = 26.0;

    let pts = [
        (l + cut, t),
        (l + w * 0.50, t + 3.0),
        (r - cut, t),
        (r, t + h * 0.32),
        (r - cut * 0.5, b),
        (l + cut * 0.5, b),
        (l, b - h * 0.32),
    ];
    let d = sd_polygon(x, y, &pts);
    if d >= 1.5 {
        return Color4::transparent();
    }
    let cov = 1.0 - smoothstep(-0.7, 0.8, d);

    // 用分段平面法线制造真实的钻石切割多面晶体折光面！
    let u = ((x - l) / w).clamp(0.0, 1.0);
    let v = ((y - t) / h).clamp(0.0, 1.0);
    let facet_n = if d > -10.0 {
        // 切割斜棱面（根据上下左右分出锐利晶体切面！）
        let fx = if u < 0.16 { -0.58 } else if u > 0.84 { 0.58 } else { (u - 0.5) * 0.22 };
        let fy = if v < 0.30 { -0.62 } else if v > 0.70 { 0.62 } else { 0.0 };
        Vec3::new(fx, fy, 0.68).norm()
    } else {
        // 中央主抛光平面微微多面折射
        let ridge = ((u * 5.0 * PI).sin() * 0.08).clamp(-0.1, 0.1);
        Vec3::new(ridge, (v - 0.5) * 0.12, 0.98).norm()
    };

    let mut g = shade_blown_glass(
        facet_n,
        0.75,
        Vec3::new(0.05, 0.12, 0.10),
        Vec3::new(0.28, 0.92, 0.70),
        false,
        0.92,
    );
    // 棱面折角闪耀冷翠冰光
    let edge_spark = (1.0 - smoothstep(0.0, 2.2, (d + 10.0).abs())) * 0.42;
    g.r = (g.r + edge_spark * 0.45).min(1.0);
    g.g = (g.g + edge_spark * 0.98).min(1.0);
    g.b = (g.b + edge_spark * 0.82).min(1.0);

    Color4::new(g.r, g.g, g.b, g.a * cov)
}
