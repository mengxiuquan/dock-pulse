// 专辑封面主色调提取器（零重依赖纯像素抽样）
// 从 WIC 解码后的 PBGRA8 图像中提取高饱和度、亮度适中的氛围主色，用于灵动岛光学氛围渗透。

use crate::core::wic_decode::DecodedImage;
use crate::theme::palette::Rgba;

/// 从解码后的专辑封面提取适合做氛围光渗透的主色；若封面偏灰黑/纯白则返回 None 走主题默认色
pub fn extract_accent_color(img: &DecodedImage) -> Option<Rgba> {
    if img.width == 0 || img.height == 0 || img.bgra.len() < 4 {
        return None;
    }

    // 均匀抽样最多 ~16x16 个点，单次切歌耗时仅微秒级
    let step_x = (img.width / 16).max(1);
    let step_y = (img.height / 16).max(1);
    let mut sum_r = 0.0f32;
    let mut sum_g = 0.0f32;
    let mut sum_b = 0.0f32;
    let mut sum_w = 0.0f32;

    let mut y = step_y / 2;
    while y < img.height {
        let mut x = step_x / 2;
        while x < img.width {
            let idx = ((y * img.width + x) * 4) as usize;
            if idx + 3 < img.bgra.len() {
                let a = img.bgra[idx + 3] as f32 / 255.0;
                if a > 0.3 {
                    let b = (img.bgra[idx] as f32 / 255.0 / a).clamp(0.0, 1.0);
                    let g = (img.bgra[idx + 1] as f32 / 255.0 / a).clamp(0.0, 1.0);
                    let r = (img.bgra[idx + 2] as f32 / 255.0 / a).clamp(0.0, 1.0);

                    let max_c = r.max(g).max(b);
                    let min_c = r.min(g).min(b);
                    let sat = if max_c > 0.01 { (max_c - min_c) / max_c } else { 0.0 };
                    let lum = 0.299 * r + 0.587 * g + 0.114 * b;

                    // 优先加权中高饱和度、避免死黑与惨白的颜色
                    if sat > 0.16 && lum > 0.14 && lum < 0.90 {
                        let weight = sat * sat * (1.0 - (lum - 0.52).abs());
                        sum_r += r * weight;
                        sum_g += g * weight;
                        sum_b += b * weight;
                        sum_w += weight;
                    }
                }
            }
            x += step_x;
        }
        y += step_y;
    }

    if sum_w < 0.05 {
        return None;
    }

    // 提亮并克制调和，保证在深色或浅色玻璃上都清晰高级不发灰
    let mut r = (sum_r / sum_w).clamp(0.0, 1.0);
    let mut g = (sum_g / sum_w).clamp(0.0, 1.0);
    let mut b = (sum_b / sum_w).clamp(0.0, 1.0);
    let peak = r.max(g).max(b).max(0.01);
    if peak < 0.72 {
        let boost = 0.78 / peak;
        r = (r * boost).min(1.0);
        g = (g * boost).min(1.0);
        b = (b * boost).min(1.0);
    }

    Some(Rgba { r, g, b, a: 1.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_warm_accent_from_solid_cover() {
        // 构造 8x8 珊瑚橘红封面 (PBGRA: B=50, G=90, R=230, A=255)
        let mut bgra = Vec::with_capacity(8 * 8 * 4);
        for _ in 0..64 {
            bgra.extend_from_slice(&[50, 90, 230, 255]);
        }
        let img = DecodedImage { width: 8, height: 8, bgra };
        let col = extract_accent_color(&img).expect("应成功提取高饱和主色");
        assert!(col.r > col.g && col.g > col.b);
    }

    #[test]
    fn test_gray_cover_returns_none() {
        let mut bgra = Vec::with_capacity(8 * 8 * 4);
        for _ in 0..64 {
            bgra.extend_from_slice(&[120, 120, 120, 255]);
        }
        let img = DecodedImage { width: 8, height: 8, bgra };
        assert!(extract_accent_color(&img).is_none());
    }
}
