// 3D 有向距离场 (SDF) 几何数学库与程序化微距物理表面法线肌理

use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    #[inline]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub const fn splat(v: f32) -> Self {
        Self { x: v, y: v, z: v }
    }

    #[inline]
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    #[inline]
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    #[inline]
    pub fn mul(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    #[inline]
    pub fn mul_v(self, o: Self) -> Self {
        Self::new(self.x * o.x, self.y * o.y, self.z * o.z)
    }

    #[inline]
    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    #[inline]
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }

    #[inline]
    pub fn norm(self) -> Self {
        let l = self.len();
        if l > 1e-6 { self.mul(1.0 / l) } else { Self::new(0.0, 0.0, 1.0) }
    }

    #[inline]
    pub fn lerp(self, o: Self, t: f32) -> Self {
        let k = t.clamp(0.0, 1.0);
        Self::new(
            self.x + (o.x - self.x) * k,
            self.y + (o.y - self.y) * k,
            self.z + (o.z - self.z) * k,
        )
    }

    #[inline]
    pub fn reflect(inc: Self, n: Self) -> Self {
        inc.sub(n.mul(2.0 * inc.dot(n)))
    }

    #[inline]
    pub fn clamp01(self) -> Self {
        Self::new(self.x.clamp(0.0, 1.0), self.y.clamp(0.0, 1.0), self.z.clamp(0.0, 1.0))
    }
}

/// 平滑阶跃（用于自然光学过渡与抗锯齿边缘）
#[inline]
pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0).max(1e-6)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 多项式光滑液态融合 smin（Metaball 吹制玻璃 / 液态水银 / 有机圆角核心！）
#[inline]
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k.max(1e-5);
    a.min(b) - h * h * k * 0.25
}

/// 平滑最大 smax（平滑交集 / 倒角切割）
#[allow(dead_code)]
#[inline]
pub fn smax(a: f32, b: f32, k: f32) -> f32 {
    -smin(-a, -b, k)
}

/// 2D 圆盘 SDF
#[inline]
pub fn sd_circle(px: f32, py: f32, cx: f32, cy: f32, r: f32) -> f32 {
    ((px - cx).hypot(py - cy)) - r
}

/// 2D 椭圆 SDF（近似高精度）
#[inline]
pub fn sd_ellipse(px: f32, py: f32, cx: f32, cy: f32, rx: f32, ry: f32) -> f32 {
    let nx = (px - cx) / rx.max(1.0);
    let ny = (py - cy) / ry.max(1.0);
    let k0 = nx.hypot(ny);
    if k0 < 1e-5 {
        return -rx.min(ry);
    }
    let k1 = (nx / rx).hypot(ny / ry);
    k0 * (k0 - 1.0) / k1.max(1e-5)
}

/// 2D 圆角矩形 SDF（中心 cx, cy，半宽高 hx, hy，圆角 r）
#[inline]
pub fn sd_round_box(px: f32, py: f32, cx: f32, cy: f32, hx: f32, hy: f32, r: f32) -> f32 {
    let rr = r.min(hx).min(hy);
    let qx = (px - cx).abs() - (hx - rr);
    let qy = (py - cy).abs() - (hy - rr);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rr
}

/// 2D 线段胶囊 SDF
#[inline]
pub fn sd_capsule(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32, r: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let denom = (bax * bax + bay * bay).max(1e-5);
    let h = ((pax * bax + pay * bay) / denom).clamp(0.0, 1.0);
    (pax - bax * h).hypot(pay - bay * h) - r
}

/// 2D 凸/任意闭合多边形精确有向距离场（顺时针或逆时针均支持）
pub fn sd_polygon(px: f32, py: f32, pts: &[(f32, f32)]) -> f32 {
    let n = pts.len();
    if n < 3 {
        return 1e5;
    }
    let mut d = (px - pts[0].0).powi(2) + (py - pts[0].1).powi(2);
    let mut s = 1.0f32;
    let mut j = n - 1;
    for i in 0..n {
        let (ix, iy) = pts[i];
        let (jx, jy) = pts[j];
        let ex = jx - ix;
        let ey = jy - iy;
        let wx = px - ix;
        let wy = py - iy;
        let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-6)).clamp(0.0, 1.0);
        let bx = wx - ex * t;
        let by = wy - ey * t;
        d = d.min(bx * bx + by * by);

        let c0 = py >= iy;
        let c1 = py < jy;
        let c2 = ex * wy > ey * wx;
        if (c0 && c1 && c2) || (!c0 && !c1 && !c2) {
            s = -s;
        }
        j = i;
    }
    s * d.sqrt()
}

/// 由 2D 有向距离 d 生成真实的 3D 圆角凸起高度剖面 z(d)（含物理圆弧倒角与顶部微拱）
#[inline]
pub fn bevel_height(d: f32, bevel_w: f32, max_h: f32) -> f32 {
    if d >= 0.0 {
        return 0.0;
    }
    let inside = -d;
    if inside >= bevel_w {
        // 顶部柔和微穹拱（赋予工业机身真实的立体饱满感而非死平板）
        let plateau = ((inside - bevel_w) * 0.04).min(1.5);
        max_h + plateau
    } else {
        let u = (bevel_w - inside) / bevel_w.max(0.1);
        max_h * (1.0 - u * u).max(0.0).sqrt()
    }
}

/// 快速连续 2D 价值噪声（用于程序化金属拉丝、哑光陶瓷颗粒与洞石层理）
#[inline]
pub fn hash2(ix: i32, iy: i32) -> f32 {
    let mut n = (ix.wrapping_mul(374_761_393))
        .wrapping_add(iy.wrapping_mul(668_265_263));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) as u32 & 0x00FF_FFFF) as f32 / 16_777_215.0
}

#[inline]
pub fn value_noise(x: f32, y: f32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    let a = hash2(ix, iy);
    let b = hash2(ix + 1, iy);
    let c = hash2(ix, iy + 1);
    let d = hash2(ix + 1, iy + 1);
    let ab = a + (b - a) * ux;
    let cd = c + (d - c) * ux;
    ab + (cd - ab) * uy
}

/// CNC 横向微拉丝金属肌理（返回 -1.0 ~ 1.0）
#[inline]
pub fn brushed_metal_grain(x: f32, y: f32) -> f32 {
    let n1 = value_noise(x * 0.045, y * 1.45);
    let n2 = value_noise(x * 0.14 + 17.0, y * 2.8 + 9.0);
    (n1 * 0.65 + n2 * 0.35) * 2.0 - 1.0
}

/// 细密哑光陶瓷 / 氧化钛 / 意大利洞石肌理
#[inline]
pub fn matte_surface_grain(x: f32, y: f32) -> f32 {
    let n1 = value_noise(x * 0.85, y * 0.85);
    let n2 = value_noise(x * 0.22 + 5.0, y * 0.22 + 13.0);
    (n1 * 0.70 + n2 * 0.30) * 2.0 - 1.0
}

/// 瑞士钟表机雕 Guilloché 太阳纹高度扰动
#[inline]
pub fn guilloche_wave(x: f32, y: f32, cx: f32, cy: f32) -> f32 {
    let dx = x - cx;
    let dy = y - cy;
    let r = dx.hypot(dy);
    let ang = dy.atan2(dx);
    (r * 1.15 + (ang * 12.0).sin() * 1.6).sin() * 0.5
        + (r * 0.45 * PI).cos() * 0.25
}
