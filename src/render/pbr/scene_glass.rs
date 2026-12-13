// 4 款 3D 光学与流体雕塑皮肤实时物理光追着色器（真实 Metaball 融合玻璃 / 菲涅耳折光 / 液态软箱高光）
// 包含：琥珀液滴吹制玻璃 (AmberDrop)、光学液玻钛白镜圈 (OpticalGlass)、液态水银悬浮分体 (LiquidSplit)、新月冰弧 (CrescentGlass)

use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;

use super::math3d::{
    bevel_height, sd_capsule, sd_circle, sd_ellipse, sd_round_box, smin, smoothstep, Vec3,
};
use super::shading::{shade_3d_gem_sphere, shade_blown_glass, shade_metal, Color4, ShellVisualMode};

/// 13. 琥珀液滴 · 吹制玻璃（真实 3D Metaball 吹制玻璃双棱 TIR 折光 + 洁净清澈微穹玻璃腹 + 通知态凝珠物理变色！）
pub fn eval_amber_drop(x: f32, y: f32, body: D2D_RECT_F, mode: ShellVisualMode) -> Color4 {
    let l = body.left;
    let r = body.right;
    let t = body.top;
    let b = body.bottom;
    let h = b - t;
    let cy = (t + b) * 0.5;

    // 1. 左侧独立晶莹吹制玻璃球（内悬实心凝珠：常驻琥珀珊瑚 / 微信祖母绿 / 系统蓝宝 / 隐私冷白珍珠）
    let orb_r = (h * 0.215).clamp(16.0, 22.0);
    let orb_cx = l + orb_r + 4.0;
    let d_orb = sd_circle(x, y, orb_cx, cy, orb_r);
    if d_orb < 1.5 {
        let cov = 1.0 - smoothstep(-0.7, 0.8, d_orb);
        if cov > 0.001 {
            let (ghi, gmid, gdeep) = mode.override_gem_colors().unwrap_or((
                Vec3::new(0.96, 0.46, 0.28),
                Vec3::new(0.76, 0.26, 0.14),
                Vec3::new(0.42, 0.12, 0.06),
            ));
            let core = shade_3d_gem_sphere(x, y, orb_cx, cy + 0.4, orb_r * 0.48, ghi, gmid, gdeep);
            let dx = (x - orb_cx) / orb_r;
            let dy = (y - cy) / orb_r;
            let z = (1.0 - (dx * dx + dy * dy).min(0.999)).sqrt();
            let n = Vec3::new(dx, dy, z).norm();
            let glass = shade_blown_glass(
                n,
                z,
                Vec3::new(0.97, 0.92, 0.84),
                Vec3::new(0.42, 0.21, 0.08),
                true,
                0.30,
            );
            let mut merged = glass.over(Color4::new(core.r, core.g, core.b, core.a * 0.94));
            merged.a = (merged.a * cov).clamp(0.0, 1.0);
            return merged;
        }
    }

    // 2. 右侧一体 3D Metaball 吹制玻璃葫芦（左饱满圆腹 + 优雅收腰 + 右饱满圆腹 + 晶莹拉丝瓶颈 + 圆润尾泡！）
    let main_l = orb_cx + orb_r + 16.0;
    let main_w = (r - main_l).max(260.0);
    let r_big = h * 0.48;
    let r_tail = h * 0.335;

    let c1x = main_l + r_big * 1.02;
    let c2x = main_l + main_w * 0.57;
    let tail_x = r - r_tail - 3.0;
    let neck_x = (c2x + tail_x) * 0.5 + 8.0;

    let sdf_blob = |px: f32, py: f32| -> f32 {
        let d1 = sd_ellipse(px, py, c1x, cy, r_big * 1.18, r_big);
        let d2 = sd_ellipse(px, py, c2x, cy, r_big * 1.24, r_big);
        let bridge = sd_capsule(px, py, c1x, cy, c2x, cy, h * 0.255);
        let body_d = smin(smin(d1, d2, 26.0), bridge, 22.0);

        let d_tail = sd_circle(px, py, tail_x, cy, r_tail);
        let d_neck = sd_capsule(px, py, c2x + r_big * 0.45, cy, tail_x - r_tail * 0.35, cy, h * 0.105);
        let with_neck = smin(body_d, d_neck, 18.0);
        smin(with_neck, d_tail, 16.0)
    };

    let d = sdf_blob(x, y);
    if d >= 1.5 {
        return Color4::transparent();
    }
    let cov = 1.0 - smoothstep(-0.7, 0.8, d);
    if cov <= 0.001 {
        return Color4::transparent();
    }

    // 关键物理修正：边缘 14px 陡峭起弧拉出锋利深焦糖 TIR 折光双棱与丝滑长灯带，腹中平润微穹绝不鼓成廉价气球！
    let rim_depth = (h * 0.20).clamp(12.0, 20.0);
    let max_z = rim_depth * 0.92;
    let height_at = |px: f32, py: f32| -> f32 {
        let sd = sdf_blob(px, py);
        if sd >= 0.0 {
            return 0.0;
        }
        let inside = -sd;
        if inside < rim_depth {
            let u = 1.0 - inside / rim_depth;
            max_z * (1.0 - u * u).max(0.0).sqrt()
        } else {
            // 中腹极其优雅平滑的浅弧，不发白不起雾、高光丝带顺着双峰轮廓自然流动！
            max_z + ((inside - rim_depth) * 0.055).min(2.2)
        }
    };

    let eps = 1.0;
    let zc = height_at(x, y);
    let dzdx = (height_at(x + eps, y) - height_at(x - eps, y)) / (2.0 * eps);
    let dzdy = (height_at(x, y + eps) - height_at(x, y - eps)) / (2.0 * eps);
    let n = Vec3::new(-dzdx, -dzdy, 1.0).norm();

    let mut glass = shade_blown_glass(
        n,
        (zc / max_z).clamp(0.0, 1.0),
        Vec3::new(0.95, 0.88, 0.78),
        Vec3::new(0.36, 0.17, 0.05),
        true,
        0.72,
    );

    // 细颈折射高光
    let neck_focus = (-((x - neck_x) / 12.0).powi(2)).exp() * smoothstep(0.15, 0.95, 1.0 - (y - cy).abs() / (h * 0.25));
    glass.r = (glass.r + neck_focus * 0.12).clamp(0.0, 1.0);
    glass.g = (glass.g + neck_focus * 0.10).clamp(0.0, 1.0);
    glass.b = (glass.b + neck_focus * 0.07).clamp(0.0, 1.0);

    glass.a = (glass.a * cov).clamp(0.0, 1.0);
    glass
}

/// 10. 光学液玻 · 钛白镜圈（CNC 香槟钛圆润金属外环 + 凹陷 3D 光学白玻璃腔体 + 左端徕卡红宝石/通知绿宝石镜筒！）
pub fn eval_optical_glass(x: f32, y: f32, body: D2D_RECT_F, mode: ShellVisualMode) -> Color4 {
    let cx = (body.left + body.right) * 0.5;
    let cy = (body.top + body.bottom) * 0.5;
    let hx = (body.right - body.left) * 0.5;
    let hy = (body.bottom - body.top) * 0.5;

    let d_outer = sd_round_box(x, y, cx, cy, hx, hy, hy);
    if d_outer >= 1.5 {
        return Color4::transparent();
    }
    let cov = 1.0 - smoothstep(-0.7, 0.8, d_outer);
    if cov <= 0.001 {
        return Color4::transparent();
    }

    let rim_w = 4.5;
    let d_inner = d_outer + rim_w;

    // 1. 外圈香槟银钛抛光金属环（真实半圆管柱 3D 法线 + HDRI 拉丝钛金属着色！）
    if d_inner > -0.6 {
        let eps = 0.8;
        let h_ring = |px: f32, py: f32| -> f32 {
            let d = sd_round_box(px, py, cx, cy, hx, hy, hy);
            let u = ((-d) / rim_w).clamp(0.0, 1.0);
            // 半圆管金属外环剖面：中间最高，外沿与内沿平滑卷入！
            let s = (u * 2.0 - 1.0).clamp(-1.0, 1.0);
            3.8 * (1.0 - s * s).max(0.0).sqrt()
        };
        let dzdx = (h_ring(x + eps, y) - h_ring(x - eps, y)) / (2.0 * eps);
        let dzdy = (h_ring(x, y + eps) - h_ring(x, y - eps)) / (2.0 * eps);
        let n = Vec3::new(-dzdx, -dzdy, 1.0).norm();
        let metal = shade_metal(n, x, y, Vec3::new(0.84, 0.81, 0.76), 0.22, true, true, 1.0);
        return Color4::new(metal.x, metal.y, metal.z, cov);
    }

    // 2. 内部高透厚光学白玻璃圆穹（边缘微凹折射 + 清透雪白高光折射带）
    let h_glass = |px: f32, py: f32| -> f32 {
        let d = sd_round_box(px, py, cx, cy, hx - rim_w, hy - rim_w, (hy - rim_w).max(4.0));
        bevel_height(d, 10.0, 6.2)
    };
    let eps = 1.0;
    let dzdx = (h_glass(x + eps, y) - h_glass(x - eps, y)) / (2.0 * eps);
    let dzdy = (h_glass(x, y + eps) - h_glass(x, y - eps)) / (2.0 * eps);
    let n = Vec3::new(-dzdx, -dzdy, 1.0).norm();

    // 金属环紧贴内壁处压出一圈细微真实凹陷 AO
    let inner_ao = smoothstep(0.0, 4.5, -d_inner) * 0.14 + 0.86;
    let mut g = shade_blown_glass(
        n,
        0.55,
        Vec3::new(0.96, 0.97, 0.98),
        Vec3::new(0.68, 0.70, 0.74),
        true,
        0.84,
    );
    g.r *= inner_ao;
    g.g *= inner_ao;
    g.b *= inner_ao;

    // 3. 左端徕卡香槟钛深凹镜圈 + 真实 3D 石榴红宝石镜头！
    let lens_cx = body.left + hy + 1.5;
    let lens_r = (hy * 0.56).clamp(15.0, 21.0);
    let d_lens = sd_circle(x, y, lens_cx, cy, lens_r);
    // 镜圈向白玻璃投下的真实柔和右下阴影
    let d_sh = sd_circle(x - 2.2, y - 3.0, lens_cx, cy, lens_r + 1.0);
    if d_sh < 5.0 && d_lens >= 0.0 {
        let sh = (1.0 - smoothstep(-1.0, 5.0, d_sh)) * 0.26;
        g.r *= 1.0 - sh;
        g.g *= 1.0 - sh;
        g.b *= 1.0 - sh;
    }
    if d_lens < 1.0 {
        let lcov = 1.0 - smoothstep(-0.7, 0.7, d_lens);
        let r_rel = ((x - lens_cx).hypot(y - cy) / lens_r).clamp(0.0, 1.0);
        let lens_col = if r_rel > 0.56 {
            // 香槟钛金属车削外环与内斜面
            let ang_x = (x - lens_cx) / lens_r;
            let ang_y = (y - cy) / lens_r;
            let slope = if r_rel > 0.78 { 0.85 } else { -0.95 };
            let nl = Vec3::new(ang_x * slope, ang_y * slope, 0.65).norm();
            let m = shade_metal(nl, x, y, Vec3::new(0.84, 0.80, 0.74), 0.20, true, true, 0.96);
            Color4::new(m.x, m.y, m.z, 1.0)
        } else {
            let (ghi, gmid, gdeep) = mode.override_gem_colors().unwrap_or((
                Vec3::new(0.95, 0.34, 0.38),
                Vec3::new(0.68, 0.10, 0.16),
                Vec3::new(0.24, 0.02, 0.05),
            ));
            shade_3d_gem_sphere(x, y, lens_cx, cy, lens_r * 0.56, ghi, gmid, gdeep)
        };
        g = Color4::new(lens_col.r, lens_col.g, lens_col.b, lens_col.a * lcov).over(g);
    }

    g.a = (g.a * cov).clamp(0.0, 1.0);
    g
}

/// 2. 液态水银 · 悬浮分体（三体真 3D 烟熏黑曜流体玻璃舱 + 冰蓝折射连桥 + 珊瑚红/通知变色核球！）
pub fn eval_liquid_split(x: f32, y: f32, body: D2D_RECT_F, mode: ShellVisualMode) -> Color4 {
    let l = body.left;
    let r = body.right;
    let cy = (body.top + body.bottom) * 0.5;
    let h = body.bottom - body.top;

    let left_r = h * 0.44;
    let left_cx = l + left_r + 2.0;
    let right_w = 82.0;
    let right_cx = r - right_w * 0.5 - 2.0;
    let mid_l = left_cx + left_r + 14.0;
    let mid_r = r - right_w - 16.0;
    let mid_cx = (mid_l + mid_r) * 0.5;

    let sdf_mid = |px: f32, py: f32| -> f32 {
        let a = sd_circle(px, py, mid_l + h * 0.48, cy, h * 0.48);
        let b = sd_circle(px, py, mid_r - h * 0.48, cy, h * 0.48);
        let bar = sd_capsule(px, py, mid_l + h * 0.48, cy, mid_r - h * 0.48, cy, h * 0.35);
        smin(smin(a, b, 24.0), bar, 20.0)
    };
    let d_left = sd_circle(x, y, left_cx, cy, left_r);
    let d_mid = sdf_mid(x, y);
    let d_right = sd_round_box(x, y, right_cx, cy, right_w * 0.5, h * 0.44, h * 0.44);
    let d = d_left.min(d_mid).min(d_right);

    // 两条极细冰蓝能量连接光桥
    let mut bg = Color4::transparent();
    let in_b1 = x > left_cx + left_r - 2.0 && x < mid_l + 4.0;
    let in_b2 = x > mid_r - 4.0 && x < right_cx - right_w * 0.5 + 2.0;
    if in_b1 || in_b2 {
        let dy = (y - cy).abs();
        let beam = (-((dy / 2.2).powi(2))).exp();
        if beam > 0.02 {
            bg = Color4::new(0.45, 0.80, 1.0, beam * 0.82);
        }
    }

    if d >= 1.5 {
        return bg;
    }
    let cov = 1.0 - smoothstep(-0.7, 0.8, d);
    let h_fn = |px: f32, py: f32| -> f32 {
        let dl = sd_circle(px, py, left_cx, cy, left_r);
        let dm = sdf_mid(px, py);
        let dr = sd_round_box(px, py, right_cx, cy, right_w * 0.5, h * 0.44, h * 0.44);
        let dd = dl.min(dm).min(dr);
        bevel_height(dd, h * 0.34, h * 0.38)
    };
    let eps = 1.0;
    let dzdx = (h_fn(x + eps, y) - h_fn(x - eps, y)) / (2.0 * eps);
    let dzdy = (h_fn(x, y + eps) - h_fn(x, y - eps)) / (2.0 * eps);
    let n = Vec3::new(-dzdx, -dzdy, 1.0).norm();

    // 烟熏深邃液态黑曜水银玻璃（中段压低顶部白光确保白色硬件读数高对比锐利！）
    let mut glass = shade_blown_glass(
        n,
        0.55,
        Vec3::new(0.05, 0.08, 0.13),
        Vec3::new(0.24, 0.48, 0.76),
        false,
        0.95,
    );
    // 适度收敛高光过曝（保留边缘液态水银冷光与金属质感，同时不冲白中段文字）
    let mid_damp = if d_mid < -5.0 { 0.56 } else { 0.85 };
    glass.r *= mid_damp;
    glass.g *= mid_damp;
    glass.b = (glass.b * (mid_damp + 0.08)).min(1.0);
    // 左独立圆舱中心嵌入发光珊瑚红核球 + 外红晕圈
    if d_left < 0.0 {
        let rd = (x - left_cx).hypot(y - cy);
        let ring = (-(((rd - left_r * 0.62) / 1.1).powi(2))).exp() * 0.45;
        glass.r = (glass.r + ring * 0.95).clamp(0.0, 1.0);
        glass.g = (glass.g + ring * 0.25).clamp(0.0, 1.0);
        glass.b = (glass.b + ring * 0.22).clamp(0.0, 1.0);

        let (ghi, gmid, gdeep) = mode.override_gem_colors().unwrap_or((
            Vec3::new(1.0, 0.56, 0.46),
            Vec3::new(0.96, 0.26, 0.22),
            Vec3::new(0.54, 0.08, 0.08),
        ));
        let gem = shade_3d_gem_sphere(x, y, left_cx, cy, left_r * 0.34, ghi, gmid, gdeep);
        glass = gem.over(glass);
    }
    let _ = mid_cx;
    Color4::new(glass.r, glass.g, glass.b, glass.a * cov).over(bg)
}

/// 15. 新月冰弧 · 悬浮玻璃（精准可控 3D 上扬微笑弯月冰透玻璃弯弓 + 底部悬浮水滴玻璃展开坠！）
pub fn eval_crescent_glass(x: f32, y: f32, body: D2D_RECT_F, mode: ShellVisualMode) -> Color4 {
    let cx = (body.left + body.right) * 0.5;
    let w = body.right - body.left;
    let h = body.bottom - body.top;
    let half_w = w * 0.475;

    // 精确可控的微笑抛物新月弧带：两翼轻盈优雅上翘（绝不冲出顶边），中央饱满通透、两端圆润收尖！
    let arch = h * 0.34;
    let mid_y_center = body.bottom - h * 0.36;
    let half_thick_mid = h * 0.30;

    let sdf_crescent = |px: f32, py: f32| -> f32 {
        let u_raw = (px - cx) / half_w.max(1.0);
        let u = u_raw.clamp(-1.0, 1.0);
        let y_curve = mid_y_center - arch * u * u;
        let thick = half_thick_mid * (1.0 - 0.66 * u * u) + 5.0;
        let dx_out = ((px - cx).abs() - half_w).max(0.0);
        let dy_curve = py - y_curve;
        // 与两端翼梢平滑圆弧闭合
        let dist_band = dx_out.hypot(dy_curve) - thick;
        dist_band
    };

    // 底部正中央独立悬浮玻璃水滴展开坠
    let drop_cy = body.bottom + 11.0;
    let sdf_drop = |px: f32, py: f32| -> f32 {
        let dx = px - cx;
        let dy = py - drop_cy;
        let rx = (11.5 - (dy * 0.38).max(0.0)).max(3.5);
        sd_ellipse(dx, dy, 0.0, 0.0, rx, 7.2)
    };

    let d1 = sdf_crescent(x, y);
    let d2 = sdf_drop(x, y);
    let d = d1.min(d2);
    if d >= 1.5 {
        return Color4::transparent();
    }
    let cov = 1.0 - smoothstep(-0.7, 0.8, d);
    if cov <= 0.001 {
        return Color4::transparent();
    }

    let h_fn = |px: f32, py: f32| -> f32 {
        let dd = sdf_crescent(px, py).min(sdf_drop(px, py));
        bevel_height(dd, 11.0, 9.2)
    };
    let eps = 1.0;
    let dzdx = (h_fn(x + eps, y) - h_fn(x - eps, y)) / (2.0 * eps);
    let dzdy = (h_fn(x, y + eps) - h_fn(x, y - eps)) / (2.0 * eps);
    let n = Vec3::new(-dzdx, -dzdy, 1.0).norm();

    let mut glass = shade_blown_glass(
        n,
        0.65,
        Vec3::new(0.95, 0.97, 1.00),
        Vec3::new(0.54, 0.65, 0.84),
        false,
        0.74,
    );

    // 左翼内嵌 3D 玻璃微球 + 珊瑚红/通知变色核
    if d1 < 0.0 {
        let lx = cx - half_w * 0.82;
        let u_l = (lx - cx) / half_w;
        let ly = mid_y_center - arch * u_l * u_l;
        let (ghi, gmid, gdeep) = mode.override_gem_colors().unwrap_or((
            Vec3::new(1.0, 0.58, 0.48),
            Vec3::new(0.96, 0.30, 0.22),
            Vec3::new(0.58, 0.12, 0.10),
        ));
        let gem = shade_3d_gem_sphere(x, y, lx, ly, 7.2, ghi, gmid, gdeep);
        glass = gem.over(glass);
    }

    Color4::new(glass.r, glass.g, glass.b, glass.a * cov)
}
