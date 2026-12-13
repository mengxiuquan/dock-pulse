// 3D SDF 物理光追皮肤缓存引擎（同时支持常驻态与各皮肤原生通知变色态，切换瞬间毫秒级缓存，稳态 CPU 0.00%）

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
use shading::{Color4, ShellVisualMode};

/// 按 (主题, 物理宽高, 视觉模式) 缓存 3D 光追渲染好的高精度拟物底座位图
pub struct PbrShellCache {
    bitmap: Option<ID2D1Bitmap>,
    key: Option<(ThemePreset, u32, u32, ShellVisualMode)>,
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

    /// 获取当前帧对应的 3D PBR 拟物外壳缓存位图（涵盖常驻态与全部通知变色态！）
    pub fn get_or_render(
        &mut self,
        ctx: &ID2D1DeviceContext,
        preset: ThemePreset,
        canvas_w: f32,
        canvas_h: f32,
        body: D2D_RECT_F,
        mode: ShellVisualMode,
        expanded: bool,
    ) -> Option<&ID2D1Bitmap> {
        if expanded {
            return None;
        }
        let mut dpi_x = 96.0f32;
        let mut dpi_y = 96.0f32;
        unsafe { ctx.GetDpi(&mut dpi_x, &mut dpi_y); }
        let scale = (dpi_x / 96.0).clamp(1.0, 2.5);
        let pw = (canvas_w * scale).round().max(16.0) as u32;
        let ph = (canvas_h * scale).round().max(16.0) as u32;
        let cur_key = (preset, pw, ph, mode);

        if self.key == Some(cur_key) && self.bitmap.is_some() {
            return self.bitmap.as_ref();
        }

        let bgra = rasterize_pbr_shell(preset, pw, ph, scale, body, mode);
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

fn rasterize_pbr_shell(
    preset: ThemePreset,
    pw: u32,
    ph: u32,
    scale: f32,
    body: D2D_RECT_F,
    mode: ShellVisualMode,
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
                ThemePreset::AmberDrop => scene_glass::eval_amber_drop(x, y, body, mode),
                ThemePreset::OpticalGlass => scene_glass::eval_optical_glass(x, y, body, mode),
                ThemePreset::LiquidSplit => scene_glass::eval_liquid_split(x, y, body, mode),
                ThemePreset::CrescentGlass => scene_glass::eval_crescent_glass(x, y, body, mode),
                ThemePreset::FlipClock => scene_metal::eval_flip_clock(x, y, body, mode),
                ThemePreset::LabAcrylic => scene_metal::eval_lab_acrylic(x, y, body, mode),
                ThemePreset::MechaFrost => scene_metal::eval_mecha_frost(x, y, body, mode),
                ThemePreset::MechaAmber => scene_metal::eval_mecha_amber(x, y, body, mode),
                ThemePreset::VacuumTube => scene_metal::eval_vacuum_tube(x, y, body, mode),
                ThemePreset::EmeraldCrystal => scene_metal::eval_emerald_crystal(x, y, body, mode),
                ThemePreset::BraunCeramic => scene_craft::eval_braun_ceramic(x, y, body, mode),
                ThemePreset::SwissHorology => scene_craft::eval_swiss_horology(x, y, body, mode),
                ThemePreset::WedgwoodPorcelain => scene_craft::eval_wedgwood_porcelain(x, y, body, mode),
                ThemePreset::TravertineVilla => scene_craft::eval_travertine_villa(x, y, body, mode),
                ThemePreset::EuropeanWalnut => scene_craft::eval_european_walnut(x, y, body, mode),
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
