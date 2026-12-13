// 运行时纯内存生成 32×32 高清抗锯齿系统托盘图标（暖象牙瓷釉方标 + 徕卡朱红脉冲圆点）
// 无需外置 .ico 文件，保证单文件绿色分发整洁且 RAII 安全释放 GDI 句柄。

use std::ffi::c_void;
use windows::Win32::Graphics::Gdi::{
    CreateBitmap, CreateDIBSection, DeleteObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    DIB_RGB_COLORS, HBITMAP,
};
use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, DestroyIcon, HICON, ICONINFO};

/// RAII 封装的原生 HICON 句柄
pub struct OwnedIcon(pub HICON);

impl Drop for OwnedIcon {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe { let _ = DestroyIcon(self.0); }
        }
    }
}

/// 在内存中绘制 32×32 BGRA 预乘透明托盘图标：深瓷超椭圆底 + 暖象牙极简环 + 徕卡小红点
pub fn create_tray_icon() -> Option<OwnedIcon> {
    const SIZE: i32 = 32;
    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: SIZE,
        biHeight: -SIZE, // Top-down DIB
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        ..Default::default()
    };

    unsafe {
        let mut bits_ptr: *mut c_void = std::ptr::null_mut();
        let color_bmp: HBITMAP =
            CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0).ok()?;
        if bits_ptr.is_null() {
            let _ = DeleteObject(color_bmp);
            return None;
        }

        let pixels = std::slice::from_raw_parts_mut(bits_ptr as *mut u8, (SIZE * SIZE * 4) as usize);
        paint_leica_pulse_badge(pixels, SIZE as usize);

        let mask_bmp = CreateBitmap(SIZE, SIZE, 1, 1, None);
        let info = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask_bmp,
            hbmColor: color_bmp,
        };
        let icon = CreateIconIndirect(&info).ok();
        let _ = DeleteObject(color_bmp);
        let _ = DeleteObject(mask_bmp);
        icon.map(OwnedIcon)
    }
}

fn paint_leica_pulse_badge(buf: &mut [u8], size: usize) {
    let half = size as f32 * 0.5;
    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5 - half;
            let fy = y as f32 + 0.5 - half;
            // 超椭圆距离场（曲率近似连续圆角）
            let sx = (fx.abs() / 13.5).powf(4.0);
            let sy = (fy.abs() / 13.5).powf(4.0);
            let sq = (sx + sy).powf(0.25);

            let (mut r, mut g, mut b, mut a) = (0u8, 0u8, 0u8, 0u8);
            if sq <= 1.04 {
                let edge_alpha = ((1.04 - sq) / 0.08).clamp(0.0, 1.0);
                // 深瓷炭底 + 顶边细亮微光
                r = 34;
                g = 31;
                b = 29;
                a = (edge_alpha * 255.0) as u8;

                // 暖象牙极简外环描边
                if sq > 0.88 && sq <= 1.0 {
                    r = 236;
                    g = 230;
                    b = 220;
                }

                // 居中标志性徕卡朱红脉搏实心圆点（r = 5.0）
                let d_dot = (fx * fx + fy * fy).sqrt();
                if d_dot <= 5.4 {
                    let k = ((5.4 - d_dot) / 0.9).clamp(0.0, 1.0);
                    r = (r as f32 * (1.0 - k) + 217.0 * k) as u8;
                    g = (g as f32 * (1.0 - k) + 66.0 * k) as u8;
                    b = (b as f32 * (1.0 - k) + 43.0 * k) as u8;
                }
            }

            let off = (y * size + x) * 4;
            buf[off] = b;
            buf[off + 1] = g;
            buf[off + 2] = r;
            buf[off + 3] = a;
        }
    }
}
