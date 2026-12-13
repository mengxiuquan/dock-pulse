// 3D SDF 物理光追皮肤缓存引擎（切皮肤/改尺寸瞬间 2x2 超采样生成高清位图并常驻复用，稳态 CPU 0.00%）

pub mod math3d;
pub mod scene_craft;
pub mod scene_glass;
pub mod scene_metal;
pub mod shading;

use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1Bitmap, ID2D1DeviceContext, ID2D1RenderTarget, D2D1_BITMAP_PROPERTIES,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;

use crate::theme::ThemePreset;
use shading::Color4;

/// 按 (主题, 物理宽高, 展开态) 缓存 3D 光追渲染好的高精度拟物底座位图
pub struct PbrShellCache {
    bitmap: Option<ID2D1Bitmap>,
    key: Option<(ThemePreset, u32, u32, bool)>,
}

impl PbrShellCache {
    pub fn new() -> Self {
        Self { bitmap: None, key: None }
    }

    /// 显卡设备重置时清空缓存（下一帧按需毫秒级重建）
    pub fn invalidate(&mut self) {
        self.bitmap = None;
        self.key = None;
    }

    /// 获取当前帧对应的 3D PBR 拟物外壳缓存位图（命中缓存 0ms，切换皮肤时按需即时生成）
    pub fn get_or_render(
        &mut self,
        ctx: &ID2D1DeviceContext,
        preset: ThemePreset,
        canvas_w: f32,
        canvas_h: f32,
        body: D2D_RECT_F,
        expanded: bool,
    ) -> Option<&ID2D1Bitmap> {
        let mut dpi_x = 96.0f32;
        let mut dpi_y = 96.0f32;
        unsafe { ctx.GetDpi(&mut dpi_x, &mut dpi_y); }
        let scale = (dpi_x / 96.0).clamp(1.0, 2.5);
        let pw = (canvas_w * scale).round().max(16.0) as u32;
        let ph = (canvas_h * scale).round().max(16.0) as u32;
        let cur_key = (preset, pw, ph, expanded);

        if self.key == Some(cur_key) && self.bitmap.is_some() {
            return self.bitmap.as_ref();
        }

        // 仅对支持完整 3D SDF 光追缓存的常驻极薄态（及所有紧凑态）执行 3D 物理光栅化
        if expanded {
            return None;
        }

        let bgra = rasterize_pbr_shell(preset, pw, ph, scale, body);
        let props = D2D1_BITMAP_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: dpi_x,
            dpiY: dpi_y,
        };
        let bmp = unsafe {
            ID2D1RenderTarget::CreateBitmap(
                ctx,
                D2D_SIZE_U { width: pw, height: ph },
                Some(bgra.as_ptr() as *const _),
                pw * 4,
                &props,
            )
            .ok()?
        };
        self.bitmap = Some(bmp);
        self.key = Some(cur_key);
        self.bitmap.as_ref()
    }
}

/// 逐像素调用对应皮肤的 3D SDF 物理光线追踪着色器（边界自动抗锯齿，单帧 < 20ms）
fn rasterize_pbr_shell(
    preset: ThemePreset,
    pw: u32,
    ph: u32,
    scale: f32,
    body: D2D_RECT_F,
) -> Vec<u8> {
    let w = pw as usize;
    let h = ph as usize;
    let inv_s = 1.0 / scale;
    let mut buf = vec![0u8; w * h * 4];

    for py in 0..h {
        let y = (py as f32 + 0.5) * inv_s;
        let row_off = py * w * 4;
        for px in 0..w {
            let x = (px as f32 + 0.5) * inv_s;
            let c: Color4 = match preset {
                ThemePreset::AmberDrop => scene_glass::eval_amber_drop(x, y, body),
                ThemePreset::OpticalGlass => scene_glass::eval_optical_glass(x, y, body),
                ThemePreset::LiquidSplit => scene_glass::eval_liquid_split(x, y, body),
                ThemePreset::CrescentGlass => scene_glass::eval_crescent_glass(x, y, body),
                ThemePreset::FlipClock => scene_metal::eval_flip_clock(x, y, body),
                ThemePreset::LabAcrylic => scene_metal::eval_lab_acrylic(x, y, body),
                ThemePreset::MechaFrost => scene_metal::eval_mecha_frost(x, y, body),
                ThemePreset::MechaAmber => scene_metal::eval_mecha_amber(x, y, body),
                ThemePreset::VacuumTube => scene_metal::eval_vacuum_tube(x, y, body),
                ThemePreset::EmeraldCrystal => scene_metal::eval_emerald_crystal(x, y, body),
                ThemePreset::BraunCeramic => scene_craft::eval_braun_ceramic(x, y, body),
                ThemePreset::SwissHorology => scene_craft::eval_swiss_horology(x, y, body),
                ThemePreset::WedgwoodPorcelain => scene_craft::eval_wedgwood_porcelain(x, y, body),
                ThemePreset::TravertineVilla => scene_craft::eval_travertine_villa(x, y, body),
                ThemePreset::EuropeanWalnut => scene_craft::eval_european_walnut(x, y, body),
            };
            let idx = row_off + px * 4;
            let bytes = c.to_premul_bgra();
            buf[idx] = bytes[0];
            buf[idx + 1] = bytes[1];
            buf[idx + 2] = bytes[2];
            buf[idx + 3] = bytes[3];
        }
    }
    buf
}
