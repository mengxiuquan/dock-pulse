// 摄影棚级物理材质着色器 v2（彻底戒除塑料圆斑与脏灰拉丝！）
// 核心法则：
// 1. 金属 = 洁净高明度阳极氧化细砂微粒 + 锐利 CNC 钻石倒角切边高光（Apple 级质感）
// 2. 玻璃 = 清晰深邃 TIR 折光双棱 + 刀锋弯曲灯箱高光丝带 + 清澈洁净玻璃腹（零浑浊肥皂泡）
// 3. 宝石镜头 = 深邃通透内折射 + 底部聚焦亮月牙 + 纤细弯曲玻璃弧膜反光（零卡通大白圆点）

use super::math3d::{brushed_metal_grain, matte_surface_grain, smoothstep, Vec3};

/// 4 通道线性浮点 RGBA
#[derive(Clone, Copy, Debug, Default)]
pub struct Color4 {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color4 {
    #[inline]
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    #[inline]
    pub const fn transparent() -> Self {
        Self { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }
    }

    #[inline]
    pub fn over(self, dst: Self) -> Self {
        let sa = self.a.clamp(0.0, 1.0);
        let da = dst.a.clamp(0.0, 1.0);
        let out_a = sa + da * (1.0 - sa);
        if out_a < 1e-5 {
            return Self::transparent();
        }
        let inv = 1.0 / out_a;
        Self {
            r: (self.r * sa + dst.r * da * (1.0 - sa)) * inv,
            g: (self.g * sa + dst.g * da * (1.0 - sa)) * inv,
            b: (self.b * sa + dst.b * da * (1.0 - sa)) * inv,
            a: out_a,
        }
    }

    #[inline]
    pub fn to_premul_bgra(self) -> [u8; 4] {
        let a = self.a.clamp(0.0, 1.0);
        let r = (self.r.clamp(0.0, 1.0) * a * 255.0 + 0.5) as u8;
        let g = (self.g.clamp(0.0, 1.0) * a * 255.0 + 0.5) as u8;
        let b = (self.b.clamp(0.0, 1.0) * a * 255.0 + 0.5) as u8;
        let ab = (a * 255.0 + 0.5) as u8;
        [b, g, r, ab]
    }
}

/// 通知状态驱动的左端 3D 光学宝石配色方案（用于常驻态与微信/系统/隐私通知态无缝物理变色）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellVisualMode {
    /// 日常硬件遥测常驻态
    Compact,
    /// 微信消息通知态（宝石镜筒点亮通透祖母绿宝石光）
    NotifyWeChat,
    /// QQ / 系统通知态（宝石镜筒点亮深邃蓝宝石光）
    NotifySystem,
    /// 强隐私防窥通知态（宝石镜筒点亮温润冷银珍珠光）
    NotifyPrivacy,
}

impl ShellVisualMode {
    #[allow(dead_code)]
    pub fn is_notify(self) -> bool {
        self != Self::Compact
    }

    /// 若当前处于通知态，返回替代默认红宝石的 3D 光学宝石色组 (hi, mid, deep)
    pub fn override_gem_colors(self) -> Option<(Vec3, Vec3, Vec3)> {
        match self {
            Self::Compact => None,
            Self::NotifyWeChat => Some((
                Vec3::new(0.42, 0.96, 0.62),
                Vec3::new(0.06, 0.64, 0.34),
                Vec3::new(0.02, 0.24, 0.12),
            )),
            Self::NotifySystem => Some((
                Vec3::new(0.52, 0.80, 1.00),
                Vec3::new(0.14, 0.44, 0.84),
                Vec3::new(0.04, 0.16, 0.38),
            )),
            Self::NotifyPrivacy => Some((
                Vec3::new(0.96, 0.97, 0.99),
                Vec3::new(0.68, 0.72, 0.78),
                Vec3::new(0.32, 0.35, 0.40),
            )),
        }
    }
}

#[inline]
pub fn key_light_dir() -> Vec3 {
    Vec3::new(-0.48, -0.68, 0.55).norm()
}

#[inline]
pub fn rim_light_dir() -> Vec3 {
    Vec3::new(0.38, 0.74, 0.55).norm()
}

/// 洁净高明度苹果摄影棚 HDRI 环境贴图（明亮柔光天幕 + 克制细长暗吸收带 + 顶部锐利灯条 + 洁净暖白桌面反光）
pub fn sample_studio_hdri(refl: Vec3, warm: bool) -> Vec3 {
    let r = refl.norm();
    let sky_t = (-r.y * 0.5 + 0.5).clamp(0.0, 1.0);
    // 高明度洁净摄影棚棚顶（绝不发脏发灰！）
    let mut env = if warm {
        Vec3::new(0.54, 0.50, 0.45).lerp(Vec3::new(0.95, 0.93, 0.89), sky_t)
    } else {
        Vec3::new(0.50, 0.54, 0.60).lerp(Vec3::new(0.95, 0.97, 1.00), sky_t)
    };

    // 仅在极窄地平线有一道干净精致的摄影棚暗遮光板反射（形成高奢金属切边反差，绝不弄脏大平面！）
    let dark_card = (-((r.y - 0.12) * 8.5).powi(2)).exp();
    env = env.mul(1.0 - 0.34 * dark_card);

    // 顶部细长柔和条形主灯箱（产生丝滑连贯的高光反射带，而非圆斑）
    let strip = smoothstep(0.45, 0.88, -r.y) * smoothstep(0.10, 0.75, r.z);
    let strip_col = if warm { Vec3::new(0.52, 0.49, 0.44) } else { Vec3::new(0.50, 0.53, 0.58) };
    env = env.add(strip_col.mul(strip));

    // 左上辅灯微提亮
    let key_box = smoothstep(0.76, 0.98, r.dot(Vec3::new(-0.42, -0.72, 0.55).norm()));
    env = env.add(Vec3::splat(0.58 * key_box));

    // 柔和桌面反弹光
    let bounce = smoothstep(0.35, 0.88, r.y) * smoothstep(0.12, 0.72, r.z);
    let b_col = if warm { Vec3::new(0.32, 0.28, 0.24) } else { Vec3::new(0.28, 0.31, 0.36) };
    env = env.add(b_col.mul(bounce));

    env
}

#[inline]
pub fn fresnel_schlick(cos_theta: f32, f0: f32) -> f32 {
    let x = (1.0 - cos_theta.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    f0 + (1.0 - f0) * (x * x * x * x * x)
}

/// 洁净高奢 CNC 阳极氧化铝 / 黑钛 / 鎏金金属着色器（极其克制细腻的微砂与拉丝，突出锐利 CNC 倒角反光！）
pub fn shade_metal(
    n_in: Vec3,
    x: f32,
    y: f32,
    base_rgb: Vec3,
    roughness: f32,
    brushed: bool,
    warm_env: bool,
    ao: f32,
) -> Vec3 {
    // 极大克制微肌理幅度（仅做真实触感提示，彻底杜绝脏灰铁皮纹！）
    let grain = if brushed {
        brushed_metal_grain(x * 1.3, y * 1.6) * 0.28
    } else {
        matte_surface_grain(x * 1.4, y * 1.4) * 0.22
    };
    let n = Vec3::new(n_in.x + grain * 0.015, n_in.y + grain * 0.032, n_in.z).norm();

    let v = Vec3::new(0.0, 0.0, 1.0);
    let l = key_light_dir();
    let h = l.add(v).norm();
    let ndl = n.dot(l).max(0.0);
    let ndv = n.dot(v).max(0.001);
    let ndh = n.dot(h).max(0.0);

    let refl = Vec3::reflect(v.mul(-1.0), n);
    let env = sample_studio_hdri(refl, warm_env);
    // 阳极氧化金属具有柔和宽广的漫射光泽 + 边缘锐利钻石切边镜面高光！
    let diffuse_term = Vec3::splat(0.62 + 0.34 * ndl);
    let env_mix = env.lerp(diffuse_term, (roughness * 0.78).clamp(0.12, 0.86));

    // CNC 切边斜坡（ndv 偏小处）自然泛起一抹锋利冷白钻石倒角反光
    let bevel_mask = smoothstep(0.12, 0.65, 1.0 - ndv);
    let spec_pow = (2.2 / (roughness * roughness + 0.018)).clamp(14.0, 160.0);
    let spec = ndh.powf(spec_pow) * (0.28 + 0.55 * bevel_mask);

    let rim_ndl = n.dot(rim_light_dir()).max(0.0);
    let rim_col = base_rgb.mul(0.14 * rim_ndl);

    let metal_body = base_rgb.mul_v(env_mix).mul(1.0 + grain * 0.035);
    let spec_col = base_rgb.lerp(Vec3::splat(1.0), 0.72).mul(spec);

    metal_body.add(spec_col).add(rim_col).mul(ao).clamp01()
}

/// 真实哑光陶瓷 / 骨瓷 / 洞石着色器（高明度洁净温润，带柔和薄釉边缘高光）
pub fn shade_ceramic(
    n_in: Vec3,
    x: f32,
    y: f32,
    albedo: Vec3,
    coat_strength: f32,
    warm_env: bool,
    ao: f32,
) -> Vec3 {
    let grain = matte_surface_grain(x * 1.4, y * 1.4) * 0.30;
    let n = Vec3::new(n_in.x + grain * 0.012, n_in.y + grain * 0.012, n_in.z).norm();
    let v = Vec3::new(0.0, 0.0, 1.0);
    let l = key_light_dir();
    let h = l.add(v).norm();

    let ndl_wrap = ((n.dot(l) + 0.48) / 1.48).clamp(0.0, 1.0);
    let ndv = n.dot(v).max(0.001);
    let ndh = n.dot(h).max(0.0);
    let fres = fresnel_schlick(ndv, 0.04);

    let refl = Vec3::reflect(v.mul(-1.0), n);
    let env = sample_studio_hdri(refl, warm_env);
    let spec = ndh.powf(72.0) * 0.28 * coat_strength;

    let diff = albedo.mul(0.70 + 0.34 * ndl_wrap + grain * 0.014);
    let clearcoat = env.mul(fres * 0.36 * coat_strength).add(Vec3::splat(spec));
    diff.add(clearcoat).mul(ao).clamp01()
}

/// 摄影级真实光学玻璃 / 吹制水晶着色器 v2（彻底消灭浑浊肥皂泡与大白圆斑！）
/// 物理特征：
/// - 腹中极度洁净清透微柔光（不发脏、不乳白糊脸）
/// - 外壁 6px 呈现真实全内反射 TIR 深焦糖/冷钢暗棱 + 紧贴内侧的刀锋冷白双折射亮丝！
/// - 曲面顶部呈现细长连贯的摄影棚长条柔光反光弧（Curved Window Strip Reflection），绝非圆球白点！
pub fn shade_blown_glass(
    n: Vec3,
    _thickness_01: f32,
    tint_body: Vec3,
    tint_rim_absorb: Vec3,
    warm_env: bool,
    base_opacity: f32,
) -> Color4 {
    let v = Vec3::new(0.0, 0.0, 1.0);
    let ndv = n.dot(v).clamp(0.0, 1.0);
    let edge = (1.0 - ndv).clamp(0.0, 1.0);
    let fres = fresnel_schlick(ndv, 0.06);

    // 1. 清澈洁净玻璃腹体 -> 近边渐浓折射色 -> 最外缘锐利全内反射深暗折光棱（TIR Dark Edge）
    let rim_absorb = smoothstep(0.24, 0.80, edge);
    let tir_dark = smoothstep(0.68, 0.94, edge);
    let mut col = tint_body.lerp(tint_rim_absorb, rim_absorb * 0.72);
    col = col.mul(1.0 - 0.56 * tir_dark);

    // 2. 紧贴暗棱内侧的「刀锋级双折射高光亮丝」（真实吹制厚玻璃内壁的镜面全反射线！）
    let razor_inner_ring = smoothstep(0.46, 0.64, edge) * (1.0 - smoothstep(0.68, 0.84, edge));
    let upper_lit = smoothstep(-0.35, 0.75, -n.y * 0.82 - n.x * 0.35 + 0.25);
    let lower_bounce = smoothstep(0.15, 0.88, n.y * 0.85 + 0.15);

    // 3. 顶部纤长弯曲液态镜面灯带（依靠 n.y 在 -0.68 ~ -0.34 区间沿曲面拉出丝带，绝不是圆形白坨！）
    let top_ribbon = (-(((n.y + 0.52) / 0.14).powi(2))).exp() * smoothstep(0.28, 0.86, n.z);
    // 底部极细温暖桌面回光弧丝
    let bot_ribbon = (-(((n.y - 0.64) / 0.12).powi(2))).exp() * smoothstep(0.20, 0.78, n.z);

    let refl = Vec3::reflect(v.mul(-1.0), n);
    let env = sample_studio_hdri(refl, warm_env);
    let warm_white = if warm_env { Vec3::new(1.0, 0.985, 0.955) } else { Vec3::new(0.98, 0.99, 1.0) };

    col = col
        .lerp(env, (0.14 + 0.42 * fres).clamp(0.0, 0.65))
        .add(warm_white.mul(razor_inner_ring * (0.28 + 0.66 * upper_lit + 0.26 * lower_bounce)))
        .add(warm_white.mul(top_ribbon * 0.52))
        .add(warm_white.mul(bot_ribbon * 0.22));

    // 中腹克制高雅、边缘与折射亮棱厚实清晰
    let alpha = (base_opacity + rim_absorb * 0.18 + tir_dark * 0.22 + razor_inner_ring * 0.22 + top_ribbon * 0.18)
        .clamp(0.0, 0.98);

    Color4::new(col.x.clamp(0.0, 1.0), col.y.clamp(0.0, 1.0), col.z.clamp(0.0, 1.0), alpha)
}

/// 珠宝级 3D 光学宝石球透镜 v2（彻底废除廉价卡通大白圆点！改用深邃宝石折射 + 底部通透亮月牙 + 极纤细弯曲镜膜弧光！）
pub fn shade_3d_gem_sphere(
    px: f32,
    py: f32,
    cx: f32,
    cy: f32,
    r: f32,
    hi_col: Vec3,
    mid_col: Vec3,
    deep_col: Vec3,
) -> Color4 {
    let dx = (px - cx) / r.max(1.0);
    let dy = (py - cy) / r.max(1.0);
    let r2 = dx * dx + dy * dy;
    let dist = r2.sqrt();
    let cov = 1.0 - smoothstep(0.94, 1.04, dist);
    if cov <= 0.001 {
        return Color4::transparent();
    }
    let z = (1.0 - r2.min(0.999)).sqrt();
    let n = Vec3::new(dx, dy, z).norm();

    // 1. 深邃清透宝石本体：边缘自然吸光变深，底部 5~7 点钟方向汇聚柔和内部透射亮月牙（真实凸透镜折射物理！）
    let edge_abs = smoothstep(0.55, 0.98, dist);
    let bottom_caustic = smoothstep(0.18, 0.82, dy * 0.78 + dx * 0.25 + 0.10) * (1.0 - smoothstep(0.76, 0.96, dist));
    let mut col = mid_col.lerp(deep_col, edge_abs * 0.88);
    col = col.lerp(hi_col, bottom_caustic * 0.72);

    // 2. 顶部极纤细弯曲玻璃镜膜反光月牙（克制、高贵、绝不糊成惨白大圆斑！）
    let arc_band = (-(((dist - 0.64) / 0.11).powi(2))).exp();
    let top_left_dir = smoothstep(0.42, 0.92, -dx * 0.58 - dy * 0.82);
    let crisp_arc = arc_band * top_left_dir * 0.78;

    // 极微小针尖镜面镀膜反光（面积仅占球面 2%，模拟真实徕卡光学镀膜！）
    let pin_spec = smoothstep(0.955, 0.995, n.dot(Vec3::new(-0.34, -0.44, 0.83).norm())) * 0.88;

    // 边缘极细深黑镜筒贴合暗影
    let barrel_ao = 1.0 - 0.42 * smoothstep(0.84, 1.0, dist);
    col = col.mul(barrel_ao).add(Vec3::new(1.0, 0.97, 0.96).mul(crisp_arc + pin_spec));

    Color4::new(col.x.clamp(0.0, 1.0), col.y.clamp(0.0, 1.0), col.z.clamp(0.0, 1.0), cov)
}
