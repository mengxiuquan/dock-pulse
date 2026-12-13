// Windows 原生 WIC (Windows Imaging Component) 零依赖高清图片解码器
// 支持将内存中的 JPEG / PNG / WebP（如内置高定壁纸或 SMTC 专辑封面）及本地文件直接解码为 BGRA8 像素。

use std::ffi::c_void;
use windows::core::{Interface, PCWSTR};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnLoad,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};

/// 解码后的 32-bit 预乘 BGRA 位图数据
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

/// 从内存字节流解码 JPEG / PNG / WebP 为 PBGRA8（适用于内置壁纸与 SMTC 专辑封套）
pub fn decode_from_memory(bytes: &[u8]) -> Option<DecodedImage> {
    if bytes.is_empty() {
        return None;
    }
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let stream = factory.CreateStream().ok()?;
        stream.InitializeFromMemory(bytes).ok()?;
        let decoder = factory
            .CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnLoad)
            .ok()?;
        decode_first_frame(&factory, &decoder)
    }
}

/// 从本地文件路径解码自定义壁纸
#[allow(dead_code)]
pub fn decode_from_file(path: &str) -> Option<DecodedImage> {
    if path.is_empty() {
        return None;
    }
    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let decoder = factory
            .CreateDecoderFromFilename(
                PCWSTR(wide.as_ptr()),
                None,
                windows::Win32::Foundation::GENERIC_READ,
                WICDecodeMetadataCacheOnLoad,
            )
            .ok()?;
        decode_first_frame(&factory, &decoder)
    }
}

unsafe fn decode_first_frame(
    factory: &IWICImagingFactory,
    decoder: &windows::Win32::Graphics::Imaging::IWICBitmapDecoder,
) -> Option<DecodedImage> {
    let frame = decoder.GetFrame(0).ok()?;
    let mut w = 0u32;
    let mut h = 0u32;
    frame.GetSize(&mut w, &mut h).ok()?;
    if w == 0 || h == 0 || w > 8192 || h > 8192 {
        return None;
    }
    let conv = factory.CreateFormatConverter().ok()?;
    let src: windows::Win32::Graphics::Imaging::IWICBitmapSource = frame.cast().ok()?;
    conv.Initialize(
        &src,
        &GUID_WICPixelFormat32bppPBGRA,
        WICBitmapDitherTypeNone,
        None,
        0.0,
        WICBitmapPaletteTypeCustom,
    )
    .ok()?;
    let stride = w * 4;
    let mut bgra = vec![0u8; (stride * h) as usize];
    conv.CopyPixels(std::ptr::null(), stride, &mut bgra).ok()?;
    let _ = std::ptr::null::<c_void>();
    Some(DecodedImage { width: w, height: h, bgra })
}

