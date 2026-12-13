// Direct2D 1.1 硬件 GPU 真实高斯阴影与环境柔光合成管线
// 将任意复杂异形实体（含镂空、斜切、弯月、葫芦玻璃、悬浮展开耳）离屏光栅化后，
// 调用显卡内置 CLSID_D2D1Shadow Shader 一次性生成摄影棚级「接触闭塞影 + 定向柔和长落影」。

use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_COMPOSITE_MODE_SOURCE_OVER,
    D2D1_PIXEL_FORMAT, D2D_POINT_2F, D2D_SIZE_U, D2D_VECTOR_4F,
};
use windows::Win32::Graphics::Direct2D::{
    CLSID_D2D1Shadow, ID2D1Bitmap1, ID2D1DeviceContext, ID2D1Effect, D2D1_BITMAP_OPTIONS_TARGET,
    D2D1_BITMAP_PROPERTIES1, D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC, D2D1_PROPERTY_TYPE_UNKNOWN,
    D2D1_SHADOW_PROP_BLUR_STANDARD_DEVIATION, D2D1_SHADOW_PROP_COLOR,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;

use crate::theme::palette::Rgba;

/// GPU 离屏阴影合成配置
#[derive(Clone, Copy)]
pub struct ShadowSpec {
    pub color: Rgba,
    /// 近处紧实接触闭塞影强度（0.0 ~ 1.0）
    pub contact_alpha: f32,
    /// 远处定向柔焦长落影强度（0.0 ~ 1.0）
    pub cast_alpha: f32,
    /// 右下偏移倍乘（默认 1.0，左上 130° 主光源）
    pub spread_scale: f32,
    /// 可选暗黑主题环境背光辉光（如黑钛机甲琥珀辉 / 翡翠水晶绿辉 / 液态冰蓝辉）
    pub ambient_glow: Option<(Rgba, f32)>,
}

/// 进程级可复用 GPU 离屏缓冲与阴影着色器（稳态零分配，窗口尺寸变更时才按需重建）
pub struct GpuShadowLayer {
    offscreen: Option<ID2D1Bitmap1>,
    shadow_fx: Option<ID2D1Effect>,
    cached_w: u32,
    cached_h: u32,
    cached_dpi: f32,
}

impl GpuShadowLayer {
    /// 真正零开销构造：不在冷启动创建 CLSID_D2D1Shadow，防止无谓触发 GPU 着色器编译器加载占内存
    pub fn new() -> Self {
        Self {
            offscreen: None,
            shadow_fx: None,
            cached_w: 0,
            cached_h: 0,
            cached_dpi: 96.0,
        }
    }

    /// 切回高精烘焙直通皮肤时主动释放离屏 GPU 位图，确保零多余显存驻留
    pub fn release_offscreen(&mut self) {
        self.offscreen = None;
        self.cached_w = 0;
        self.cached_h = 0;
    }

    /// 先将完整拟物实体绘制到离屏 GPU 位图，再由 GPU Shadow Shader 自动生成双层物理级高斯定向阴影并合成输出
    pub fn render_with_gpu_shadow<F>(&mut self, ctx: &ID2D1DeviceContext, spec: ShadowSpec, draw_entity: F)
    where
        F: FnOnce(&ID2D1DeviceContext),
    {
        let Ok(prev_target) = (unsafe { ctx.GetTarget() }) else {
            draw_entity(ctx);
            return;
        };

        let mut dpi_x = 96.0f32;
        let mut dpi_y = 96.0f32;
        unsafe { ctx.GetDpi(&mut dpi_x, &mut dpi_y); }
        let px_size = unsafe { ctx.GetPixelSize() };
        if px_size.width == 0 || px_size.height == 0 {
            draw_entity(ctx);
            return;
        }

        if !self.ensure_offscreen(ctx, px_size, dpi_x) {
            draw_entity(ctx);
            return;
        }
        let Some(ref off) = self.offscreen else {
            draw_entity(ctx);
            return;
        };

        unsafe {
            // 1. 切到离屏靶标绘制清晰锐利的实体本体（不含假阴影）
            ctx.SetTarget(off);
            ctx.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }));
            draw_entity(ctx);

            // 2. 切回主窗口后缓冲，按需懒创建 GPU 阴影着色器并合成输出
            ctx.SetTarget(&prev_target);

            if self.shadow_fx.is_none() {
                self.shadow_fx = ctx.CreateEffect(&CLSID_D2D1Shadow).ok();
            }
            if let Some(ref fx) = self.shadow_fx {
                fx.SetInput(0, off, true);

                // 2a. 可选暗黑器物环境背光柔辉（真 GPU 高斯漫反射，零硬边！）
                if let Some((glow_c, glow_std)) = spec.ambient_glow {
                    draw_shadow_pass(ctx, fx, glow_c, glow_std, 0.0, 0.0);
                }

                // 2b. 远处定向柔焦长落影（左上 130° 光源 -> 向右下柔和延展）
                let s = spec.spread_scale.clamp(0.5, 1.8);
                let cast_c = spec.color.with_alpha(spec.cast_alpha.clamp(0.0, 0.85));
                draw_shadow_pass(ctx, fx, cast_c, 7.8 * s, 3.6 * s, 7.5 * s);

                // 2c. 近处深实接触闭塞影（Ambient Occlusion：紧咬底面赋予真实重量感）
                let contact_c = spec.color.with_alpha(spec.contact_alpha.clamp(0.0, 0.90));
                draw_shadow_pass(ctx, fx, contact_c, 2.0 * s, 1.0 * s, 2.0 * s);
            }

            // 3. 将锐利清晰的拟物实体位图 1:1 像素对齐叠加到真实阴影正上方
            ctx.DrawImage(
                off,
                Some(&D2D_POINT_2F { x: 0.0, y: 0.0 }),
                None,
                D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC,
                D2D1_COMPOSITE_MODE_SOURCE_OVER,
            );
        }
    }

    fn ensure_offscreen(&mut self, ctx: &ID2D1DeviceContext, size: D2D_SIZE_U, dpi: f32) -> bool {
        if self.offscreen.is_some()
            && self.cached_w == size.width
            && self.cached_h == size.height
            && (self.cached_dpi - dpi).abs() < 0.1
        {
            return true;
        }
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: dpi,
            dpiY: dpi,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET,
            ..Default::default()
        };
        match unsafe { ctx.CreateBitmap(size, None, 0, &props) } {
            Ok(bmp) => {
                self.offscreen = Some(bmp);
                self.cached_w = size.width;
                self.cached_h = size.height;
                self.cached_dpi = dpi;
                true
            }
            Err(_) => false,
        }
    }
}

unsafe fn draw_shadow_pass(
    ctx: &ID2D1DeviceContext,
    fx: &ID2D1Effect,
    color: Rgba,
    blur_std: f32,
    ox: f32,
    oy: f32,
) {
    let std_bytes = blur_std.to_le_bytes();
    let _ = fx.SetValue(
        D2D1_SHADOW_PROP_BLUR_STANDARD_DEVIATION.0 as u32,
        D2D1_PROPERTY_TYPE_UNKNOWN,
        &std_bytes,
    );
    let vec = D2D_VECTOR_4F { x: color.r, y: color.g, z: color.b, w: color.a };
    let vec_bytes = std::slice::from_raw_parts(
        (&vec as *const D2D_VECTOR_4F) as *const u8,
        std::mem::size_of::<D2D_VECTOR_4F>(),
    );
    let _ = fx.SetValue(
        D2D1_SHADOW_PROP_COLOR.0 as u32,
        D2D1_PROPERTY_TYPE_UNKNOWN,
        vec_bytes,
    );
    if let Ok(out_img) = fx.GetOutput() {
        ctx.DrawImage(
            &out_img,
            Some(&D2D_POINT_2F { x: ox, y: oy }),
            None,
            D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC,
            D2D1_COMPOSITE_MODE_SOURCE_OVER,
        );
    }
}
