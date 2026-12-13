// 物理级摄影棚 HDRI 环境照明、GGX 金属 BRDF、吹制玻璃菲涅耳折射、焦散光与拟物光学镜头着色器

use super::math3d::{brushed_metal_grain, matte_surface_grain, smoothstep, Vec3};

/// 4 通道线性浮点 RGBA（最终经 sRGB / Premultiplied 写入 32 位 BGRA 位图）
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

    /// 标准 Porter-Duff Source-Over 叠合（非预乘输入）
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

    /// 转为 Direct2D Premultiplied BGRA 字节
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

/// 摄影棚主光源方向（左上 130°，俯角 42°，营造经典苹果/工业产品实拍光影）
#[inline]
pub fn key_light_dir() -> Vec3 {
    Vec3::new(-0.56, -0.62, 0.55).norm()
}

/// 摄影棚背光轮廓补光方向（右下方微弱桌面反光 + 右上发丝轮廓灯）
#[inline]
pub fn rim_light_dir() -> Vec3 {
    Vec3::new(0.42, 0.72, 0.55).norm()
}

/// 模拟真实工业摄影棚 HDRI 环境反射贴图（左上巨型柔光灯箱 + 顶部细长灯管 + 柔和天光 + 暖色桌面反弹光）
pub fn sample_studio_hdri(refl: Vec3, warm: bool) -> Vec3 {
    let r = refl.norm();
    // 1. 柔和摄影棚天幕渐变（顶部略亮、中段深沉形成强烈金属对比度、底部微暖桌面反光！）
    let sky_t = (-r.y * 0.5 + 0.5).clamp(0.0, 1.0);
    let mut env = if warm {
        Vec3::new(0.24, 0.20, 0.17).lerp(Vec3::new(0.76, 0.72, 0.66), sky_t)
    } else {
        Vec3::new(0.22, 0.25, 0.30).lerp(Vec3::new(0.78, 0.82, 0.88), sky_t)
    };

    // 2. 地平线深暗吸收带（真实金属之所以看起来像金属而非灰色塑料，全靠中段暗吸收带与亮灯箱的强烈反差！）
    let horizon_dark = (-((r.y + 0.08) * 4.2).powi(2)).exp();
    env = env.mul(1.0 - 0.55 * horizon_dark);

    // 3. 左上巨型摄影棚柔光灯箱（Key Softbox）
    let box_k = smoothstep(0.62, 0.96, r.dot(Vec3::new(-0.48, -0.68, 0.55).norm()));
    let box_col = if warm { Vec3::new(1.55, 1.48, 1.36) } else { Vec3::new(1.52, 1.56, 1.62) };
    env = env.add(box_col.mul(box_k));

    // 4. 顶部条形反光灯条（在圆柱/玻璃曲面顶部拉出丝滑液态高光反光带！）
    let strip = smoothstep(0.32, 0.78, -r.y) * smoothstep(0.25, 0.85, r.z);
    env = env.add(Vec3::new(0.62, 0.60, 0.58).mul(strip));

    // 5. 底部暖白桌面漫反射反光（Bounce Light：让下沿弧面有浑圆立体反光！）
    let bounce = smoothstep(0.28, 0.82, r.y) * smoothstep(0.10, 0.70, r.z);
    let b_col = if warm { Vec3::new(0.58, 0.48, 0.38) } else { Vec3::new(0.46, 0.50, 0.56) };
    env = env.add(b_col.mul(bounce));

    env
}

/// Schlick 物理菲涅耳反射系数
#[inline]
pub fn fresnel_schlick(cos_theta: f32, f0: f32) -> f32 {
    let x = (1.0 - cos_theta.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    f0 + (1.0 - f0) * (x * x * x * x * x)
}

/// 真实 CNC 拉丝/喷砂金属物理着色器（铝 / 钛 / 黄金 / 黄铜 / 黑钛通用）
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
    let grain = if brushed { brushed_metal_grain(x, y) } else { matte_surface_grain(x, y) };
    // 微肌理扰动表面法线（这才是物理拉丝/喷砂质感的关键！）
    let perturb = if brushed { 0.055 } else { 0.035 };
    let n = Vec3::new(
        n_in.x + if brushed { grain * 0.012 } else { grain * perturb },
        n_in.y + grain * perturb,
        n_in.z,
    )
    .norm();

    let v = Vec3::new(0.0, 0.0, 1.0);
    let l = key_light_dir();
    let h = l.add(v).norm();
    let ndl = n.dot(l).max(0.0);
    let ndv = n.dot(v).max(0.001);
    let ndh = n.dot(h).max(0.0);

    // HDRI 镜面环境反射（粗糙度越高越柔和）
    let refl = Vec3::reflect(v.mul(-1.0), n);
    let env = sample_studio_hdri(refl, warm_env);
    let diffuse_env = Vec3::splat(0.46 + 0.42 * ndl);
    let blended_env = env.lerp(diffuse_env, (roughness * 0.72).clamp(0.0, 0.85));

    // GGX 近似主光源高光
    let spec_pow = (2.0 / (roughness * roughness + 0.02)).clamp(8.0, 180.0);
    let spec = ndh.powf(spec_pow) * (0.45 + 0.55 * (1.0 - roughness));

    // 右下微弱桌面轮廓补光
    let rim_ndl = n.dot(rim_light_dir()).max(0.0);
    let rim_col = base_rgb.mul(0.22 * rim_ndl);

    let fres = fresnel_schlick(ndv, 0.72);
    let metal_body = base_rgb.mul_v(blended_env).mul(0.88 + 0.12 * grain * 0.35);
    let spec_col = base_rgb.lerp(Vec3::splat(1.0), 0.55).mul(spec * (0.75 + 0.35 * fres));

    metal_body.add(spec_col).add(rim_col).mul(ao).clamp01()
}

/// 真实哑光陶瓷 / 骨瓷 / 意大利洞石物理着色器（带清漆薄釉高光与柔和次表面感）
pub fn shade_ceramic(
    n_in: Vec3,
    x: f32,
    y: f32,
    albedo: Vec3,
    coat_strength: f32,
    warm_env: bool,
    ao: f32,
) -> Vec3 {
    let grain = matte_surface_grain(x, y);
    let n = Vec3::new(n_in.x + grain * 0.020, n_in.y + grain * 0.020, n_in.z).norm();
    let v = Vec3::new(0.0, 0.0, 1.0);
    let l = key_light_dir();
    let h = l.add(v).norm();

    // 柔和包裹漫反射（Wrap Diffuse 模拟陶瓷/大理石温润次表面散射）
    let ndl_wrap = ((n.dot(l) + 0.38) / 1.38).clamp(0.0, 1.0);
    let ndv = n.dot(v).max(0.001);
    let ndh = n.dot(h).max(0.0);
    let fres = fresnel_schlick(ndv, 0.045);

    let refl = Vec3::reflect(v.mul(-1.0), n);
    let env = sample_studio_hdri(refl, warm_env);
    let spec = ndh.powf(48.0) * 0.42 * coat_strength;

    let diff = albedo.mul(0.62 + 0.44 * ndl_wrap + grain * 0.018);
    let clearcoat = env.mul(fres * 0.48 * coat_strength).add(Vec3::splat(spec));
    diff.add(clearcoat).mul(ao).clamp01()
}

/// 真实 3D 吹制玻璃 / 光学厚水晶物理着色器（菲涅耳暗厚折光边 + 内壁焦糖/冰晶吸收 + 液态弯曲柔光带！）
pub fn shade_blown_glass(
    n: Vec3,
    thickness_01: f32,
    tint_body: Vec3,
    tint_rim_absorb: Vec3,
    warm_env: bool,
    base_opacity: f32,
) -> Color4 {
    let v = Vec3::new(0.0, 0.0, 1.0);
    let ndv = n.dot(v).clamp(0.0, 1.0);
    let edge = (1.0 - ndv).clamp(0.0, 1.0);
    let fres = fresnel_schlick(ndv, 0.06);

    let refl = Vec3::reflect(v.mul(-1.0), n);
    let env = sample_studio_hdri(refl, warm_env);

    // 1. 玻璃体 Beer-Lambert 光学吸收：中间清澈淡雅，边缘光线掠射穿行厚玻璃呈现深邃焦糖/冷银折光色！
    let rim_band = smoothstep(0.30, 0.88, edge);
    let deep_rim = smoothstep(0.68, 0.96, edge);
    let mut col = tint_body.lerp(tint_rim_absorb, rim_band * 0.82);

    // 2. 玻璃边缘全内反射暗棱（吹制琥珀玻璃最外缘那圈极其逼真的深焦糖暗折射！）
    col = col.mul(1.0 - 0.52 * deep_rim);

    // 3. 顶部与曲面弯曲液态镜面高光带（来自 HDRI 柔光灯箱经真实弯曲 3D 法线反射！）
    let l = key_light_dir();
    let h = l.add(v).norm();
    let sharp_spec = n.dot(h).max(0.0).powf(56.0);
    let broad_spec = n.dot(h).max(0.0).powf(11.0);

    // 紧贴暗棱内侧的璀璨折射亮环（双折射白环，物理真实而非生硬画圈）
    let inner_caustic_rim = smoothstep(0.46, 0.72, edge) * (1.0 - smoothstep(0.76, 0.94, edge));
    let rim_glow_dir = smoothstep(-0.2, 0.85, -n.y * 0.75 - n.x * 0.45 + 0.35);

    col = col
        .add(env.mul(0.28 + 0.56 * fres))
        .add(Vec3::splat(sharp_spec * 0.95 + broad_spec * 0.24))
        .add(Vec3::new(1.0, 0.98, 0.94).mul(inner_caustic_rim * (0.34 + 0.58 * rim_glow_dir)));

    // 中间适度通透、边缘与高光处高不透明（完美还原厚光学玻璃的真实物理透明度分布！）
    let alpha = (base_opacity
        + rim_band * 0.24
        + fres * 0.28
        + sharp_spec * 0.45
        + thickness_01 * 0.06)
        .clamp(0.0, 0.98);

    Color4::new(col.x.clamp(0.0, 1.0), col.y.clamp(0.0, 1.0), col.z.clamp(0.0, 1.0), alpha)
}

/// 真实 3D 光学宝石球透镜（用于左端红宝石镜头 / 炽橙红光学穹顶钮 / 悬浮珊瑚凝珠）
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
    let v = Vec3::new(0.0, 0.0, 1.0);
    let l = key_light_dir();
    let h = l.add(v).norm();

    // 真实宝石折射：顶部受光面深沉清澈，背光底部因光线穿透球透镜汇聚形成璀璨亮红/亮橙焦散月牙！！
    let ndl = n.dot(l);
    let internal_caustic = smoothstep(0.15, 0.85, -ndl * 0.65 + dy * 0.55 + 0.12) * (1.0 - smoothstep(0.86, 1.0, dist));
    let edge_dark = smoothstep(0.62, 0.98, dist);

    let mut col = mid_col.lerp(deep_col, edge_dark * 0.85);
    col = col.lerp(hi_col, internal_caustic * 0.85);

    // 顶部光学镜头弧面高光 + 极微弱次级冷白镀膜反光点
    let spec1 = n.dot(h).max(0.0).powf(64.0) * 1.15;
    let spec2 = smoothstep(0.82, 0.96, n.dot(Vec3::new(-0.32, -0.58, 0.75).norm())) * 0.65;
    col = col.add(Vec3::new(1.0, 0.97, 0.96).mul(spec1 + spec2));

    Color4::new(col.x.clamp(0.0, 1.0), col.y.clamp(0.0, 1.0), col.z.clamp(0.0, 1.0), cov)
}
