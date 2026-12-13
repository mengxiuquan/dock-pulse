// 高精烘焙物理外壳 + Direct2D 实时动态混合渲染引擎
// 性能优化核心：
// 1. 静态物理外壳（焦散、倒角、60齿表冠、微螺丝、阴影）离线 1.5x 烘焙为真透明 PNG，每帧仅 1 次 GPU DrawBitmap
// 2. 显存仅保留当前活跃 1 张皮肤位图（~0.8 MB），切皮肤时旧位图自动释放，绝不常驻多张
// 3. 常驻/通知/隐私态共享同一张底壳，切换通知 0ms、0 重新解码、0 堆分配，并彻底跳过每帧 3-Pass GPU 模糊

pub mod gem_lens;
pub mod overlay_glass;
pub mod overlay_metal;

use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1Bitmap, ID2D1DeviceContext, ID2D1RenderTarget, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
    D2D1_BITMAP_PROPERTIES,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;

use crate::core::wic_decode;
use crate::render::layouts::{IslandHitZones, IslandRenderParams};
use crate::render::resources::SharedStrokes;
use crate::render::text::FontKit;
use crate::theme::ThemePreset;

const PNG_AMBER_DROP: &[u8] = include_bytes!("../../../assets/shells/amber_drop.png");
const PNG_FLIP_CLOCK: &[u8] = include_bytes!("../../../assets/shells/flip_clock.png");
const PNG_LAB_ACRYLIC: &[u8] = include_bytes!("../../../assets/shells/lab_acrylic.png");
const PNG_OPTICAL_GLASS: &[u8] = include_bytes!("../../../assets/shells/optical_glass.png");
const PNG_MECHA_FROST: &[u8] = include_bytes!("../../../assets/shells/mecha_frost.png");
const PNG_MECHA_AMBER: &[u8] = include_bytes!("../../../assets/shells/mecha_amber.png");
const PNG_CRESCENT_GLASS: &[u8] = include_bytes!("../../../assets/shells/crescent_glass.png");

/// 判断指定主题是否采用 2x/1.5x 高精烘焙混合管线
#[inline]
pub fn is_baked_theme(preset: ThemePreset) -> bool {
    baked_spec(preset).is_some()
}

/// 返回烘焙主题的权威 SVG 设计画布尺寸 (design_w, design_h) 与内嵌透明 PNG 字节
pub fn baked_spec(preset: ThemePreset) -> Option<(f32, f32, &'static [u8])> {
    match preset {
        ThemePreset::AmberDrop => Some((564.0, 162.0, PNG_AMBER_DROP)),
        ThemePreset::FlipClock => Some((568.0, 154.0, PNG_FLIP_CLOCK)),
        ThemePreset::LabAcrylic => Some((560.0, 154.0, PNG_LAB_ACRYLIC)),
        ThemePreset::OpticalGlass => Some((560.0, 156.0, PNG_OPTICAL_GLASS)),
        ThemePreset::MechaFrost => Some((580.0, 156.0, PNG_MECHA_FROST)),
        ThemePreset::MechaAmber => Some((580.0, 142.0, PNG_MECHA_AMBER)),
        ThemePreset::CrescentGlass => Some((560.0, 170.0, PNG_CRESCENT_GLASS)),
        _ => None,
    }
}

/// 设计画布坐标系到实际窗口画布坐标系的等比居中映射参数
#[derive(Clone, Copy)]
pub struct DesignViewport {
    pub scale: f32,
    pub offset_x: f32,
    pub offset_y: f32,
}

impl DesignViewport {
    pub fn fit(design_w: f32, design_h: f32, canvas_w: f32, canvas_h: f32) -> Self {
        let scale = (canvas_w / design_w).min(canvas_h / design_h).max(0.1);
        let offset_x = (canvas_w - design_w * scale) * 0.5;
        let offset_y = (canvas_h - design_h * scale) * 0.5;
        Self { scale, offset_x, offset_y }
    }

    #[inline]
    pub fn to_matrix(self) -> Matrix3x2 {
        Matrix3x2 {
            M11: self.scale,
            M12: 0.0,
            M21: 0.0,
            M22: self.scale,
            M31: self.offset_x,
            M32: self.offset_y,
        }
    }

    /// 将设计空间点击热区精准映射回实际窗口 DIP 坐标（保证鼠标命中与穿透 0 偏差）
    #[inline]
    pub fn map_rect(self, r: D2D_RECT_F) -> D2D_RECT_F {
        D2D_RECT_F {
            left: r.left * self.scale + self.offset_x,
            top: r.top * self.scale + self.offset_y,
            right: r.right * self.scale + self.offset_x,
            bottom: r.bottom * self.scale + self.offset_y,
        }
    }
}

/// 单活跃纹理缓存（仅驻留当前 1 款皮肤的 GPU 位图，切皮肤立刻释放旧图，内存与显存极低）
pub struct BakedShellCache {
    active_preset: Option<ThemePreset>,
    bitmap: Option<ID2D1Bitmap>,
}

impl BakedShellCache {
    pub fn new() -> Self {
        Self { active_preset: None, bitmap: None }
    }

    pub fn invalidate(&mut self) {
        self.active_preset = None;
        self.bitmap = None;
    }

    /// 获取或按需 WIC 解码当前活跃皮肤的透明物理外壳 GPU 位图
    pub fn get_or_load(
        &mut self,
        ctx: &ID2D1DeviceContext,
        preset: ThemePreset,
    ) -> Option<&ID2D1Bitmap> {
        let (_, _, png_bytes) = baked_spec(preset)?;
        if self.active_preset == Some(preset) && self.bitmap.is_some() {
            return self.bitmap.as_ref();
        }
        // 切换皮肤时先释放旧显存，确保峰值显存不翻倍
        self.bitmap = None;
        self.active_preset = None;

        let img = wic_decode::decode_from_memory(png_bytes)?;
        let props = D2D1_BITMAP_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
        };
        let bmp = unsafe {
            ID2D1RenderTarget::CreateBitmap(
                ctx,
                D2D_SIZE_U { width: img.width, height: img.height },
                Some(img.bgra.as_ptr() as *const _),
                img.width * 4,
                &props,
            )
            .ok()?
        };
        self.active_preset = Some(preset);
        self.bitmap = Some(bmp);
        self.bitmap.as_ref()
    }
}

/// 统一执行高精烘焙物理外壳 + Direct2D 实时硬件数据/通知层绘制（单帧零离屏、零高斯重算）
pub fn draw_baked_island(
    ctx: &ID2D1DeviceContext,
    fonts: &FontKit,
    strokes: &SharedStrokes,
    shell_bmp: &ID2D1Bitmap,
    p: &IslandRenderParams<'_>,
) -> IslandHitZones {
    let Some((dw, dh, _)) = baked_spec(p.preset) else {
        return IslandHitZones::default();
    };
    let vp = DesignViewport::fit(dw, dh, p.canvas_w, p.canvas_h);

    let mut prev_tx = Matrix3x2::default();
    unsafe {
        ctx.GetTransform(&mut prev_tx);
        ctx.SetTransform(&vp.to_matrix());
    }

    // 1. 一次 GPU 纹理贴图输出 100% 照片级物理外壳（自带真实双层阴影、焦散、倒角与微螺丝）
    let dst = D2D_RECT_F { left: 0.0, top: 0.0, right: dw, bottom: dh };
    unsafe {
        ID2D1RenderTarget::DrawBitmap(
            ctx,
            shell_bmp,
            Some(&dst),
            1.0,
            D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
            None,
        );
    }

    // 2. 按流派在精确 SVG 逻辑坐标系下叠加实时等宽数字、微仪表、声波或原生融合通知
    let design_hits = match p.preset {
        ThemePreset::AmberDrop => overlay_glass::draw_amber_drop(ctx, fonts, strokes, p),
        ThemePreset::OpticalGlass => overlay_glass::draw_optical_glass(ctx, fonts, strokes, p),
        ThemePreset::MechaFrost => overlay_glass::draw_mecha_frost(ctx, fonts, strokes, p),
        ThemePreset::CrescentGlass => overlay_glass::draw_crescent_glass(ctx, fonts, strokes, p),
        ThemePreset::FlipClock => overlay_metal::draw_flip_clock(ctx, fonts, strokes, p),
        ThemePreset::LabAcrylic => overlay_metal::draw_lab_acrylic(ctx, fonts, strokes, p),
        ThemePreset::MechaAmber => overlay_metal::draw_mecha_amber(ctx, fonts, strokes, p),
        _ => IslandHitZones::default(),
    };

    unsafe {
        ctx.SetTransform(&prev_tx);
    }

    // 3. 将设计空间点击热区精准映射回实际窗口 DIP 坐标
    IslandHitZones {
        body_rect: vp.map_rect(design_hits.body_rect),
        ssd_rect: vp.map_rect(design_hits.ssd_rect),
        net_rect: vp.map_rect(design_hits.net_rect),
        expand_toggle_rect: vp.map_rect(design_hits.expand_toggle_rect),
        play_pause_rect: vp.map_rect(design_hits.play_pause_rect),
        privacy_btn_rect: vp.map_rect(design_hits.privacy_btn_rect),
        theme_btn_rect: vp.map_rect(design_hits.theme_btn_rect),
        tab_net_rect: vp.map_rect(design_hits.tab_net_rect),
        tab_disk_rect: vp.map_rect(design_hits.tab_disk_rect),
        elevate_btn_rect: design_hits.elevate_btn_rect.map(|r| vp.map_rect(r)),
        notify_action_rect: design_hits.notify_action_rect.map(|r| vp.map_rect(r)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_baked_specs_and_png_headers() {
        let presets = [
            ThemePreset::AmberDrop,
            ThemePreset::FlipClock,
            ThemePreset::LabAcrylic,
            ThemePreset::OpticalGlass,
            ThemePreset::MechaFrost,
            ThemePreset::MechaAmber,
            ThemePreset::CrescentGlass,
        ];
        for p in presets {
            let (w, h, bytes) = baked_spec(p).expect("baked spec missing");
            assert!(w >= 560.0 && h >= 140.0);
            assert!(bytes.starts_with(&[0x89, b'P', b'N', b'G']), "invalid png header for {:?}", p);
        }
    }

    #[test]
    fn test_viewport_mapping_preserves_aspect() {
        let vp = DesignViewport::fit(560.0, 154.0, 504.0, 138.6);
        assert!((vp.scale - 0.9).abs() < 0.01);
        let mapped = vp.map_rect(D2D_RECT_F { left: 100.0, top: 20.0, right: 200.0, bottom: 100.0 });
        assert!((mapped.right - mapped.left - 90.0).abs() < 0.5);
    }
}
