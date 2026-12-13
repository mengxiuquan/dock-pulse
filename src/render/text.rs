// DirectWrite 字体资源池与 OpenType 等宽齐平数字（tnum + lnum）零堆排版助手
// 兼顾极薄胶囊精雕读数、展开态轻盈大字仪表与高清晰简体中文排版。

use windows::core::{PCWSTR, Result};
use windows::Win32::Graphics::Direct2D::Common::{D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, D2D1_DRAW_TEXT_OPTIONS_CLIP,
};
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, IDWriteTextFormat, IDWriteTypography, DWRITE_FONT_FEATURE,
    DWRITE_FONT_FEATURE_TAG_LINING_FIGURES, DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT,
    DWRITE_FONT_WEIGHT_LIGHT, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
    DWRITE_TEXT_RANGE, DWRITE_WORD_WRAPPING_NO_WRAP,
};

use super::resources::solid_brush;
use crate::theme::palette::Rgba;

#[derive(Clone, Copy)]
pub enum AlignH {
    Left,
    Center,
    Right,
}

/// 进程级设备无关字体格式包（创建一次永久复用）
pub struct FontKit {
    pub dwrite: IDWriteFactory,
    pub tnum_typo: IDWriteTypography,
    pub label_xs: IDWriteTextFormat,       // 9.5 DIP 极薄胶囊微标 (CPU / GPU / SSD / NET)
    pub value_pill: IDWriteTextFormat,     // 13.5 DIP 极薄胶囊等宽读数 (44° / 12% / 1.4M)
    pub value_flip: IDWriteTextFormat,     // 16.0 DIP 机械翻页窗大号精雕等宽数字
    pub rate_dual: IDWriteTextFormat,      // 10.5 DIP 双行上下行并发网速 (↑12K / ↓1.8M)
    pub value_lg: IDWriteTextFormat,       // 26.0 DIP 展开控制台轻盈无衬线大读数
    pub value_serif_lg: IDWriteTextFormat, // 26.0 DIP 欧式胡桃木主题古典衬线表盘大读数
    pub title_zh: IDWriteTextFormat,       // 12.5 DIP SemiBold 中文标题（歌名 / 通知应用名）
    pub body_zh: IDWriteTextFormat,        // 11.8 DIP 中文正文（进程名 / 磁盘名 / 通知正文）
    pub meta_xs: IDWriteTextFormat,        // 10.2 DIP 副标注与辅助按钮文字
}

impl FontKit {
    pub fn new(dwrite: &IDWriteFactory) -> Result<Self> {
        let tnum_typo = unsafe {
            let t = dwrite.CreateTypography()?;
            t.AddFontFeature(DWRITE_FONT_FEATURE {
                nameTag: DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES,
                parameter: 1,
            })?;
            t.AddFontFeature(DWRITE_FONT_FEATURE {
                nameTag: DWRITE_FONT_FEATURE_TAG_LINING_FIGURES,
                parameter: 1,
            })?;
            t
        };

        let ui_font = "Segoe UI Variable Display";
        let serif_font = "Georgia";
        let zh_font = "Microsoft YaHei UI";

        Ok(Self {
            dwrite: dwrite.clone(),
            tnum_typo,
            label_xs: make_format(dwrite, ui_font, 10.0, DWRITE_FONT_WEIGHT_MEDIUM)?,
            value_pill: make_format(dwrite, ui_font, 14.5, DWRITE_FONT_WEIGHT_SEMI_BOLD)?,
            value_flip: make_format(dwrite, ui_font, 21.5, DWRITE_FONT_WEIGHT_MEDIUM)?,
            rate_dual: make_format(dwrite, ui_font, 12.2, DWRITE_FONT_WEIGHT_SEMI_BOLD)?,
            value_lg: make_format(dwrite, ui_font, 26.0, DWRITE_FONT_WEIGHT_LIGHT)?,
            value_serif_lg: make_format(dwrite, serif_font, 25.0, DWRITE_FONT_WEIGHT_NORMAL)?,
            title_zh: make_format(dwrite, zh_font, 12.5, DWRITE_FONT_WEIGHT_SEMI_BOLD)?,
            body_zh: make_format(dwrite, zh_font, 11.8, DWRITE_FONT_WEIGHT_NORMAL)?,
            meta_xs: make_format(dwrite, zh_font, 10.2, DWRITE_FONT_WEIGHT_NORMAL)?,
        })
    }

    /// 零堆分配绘制等宽齐平数字 UTF-16 切片（自动开启 tnum + lnum 防像素抖动）
    pub fn draw_utf16_tnum(
        &self,
        ctx: &ID2D1DeviceContext,
        format: &IDWriteTextFormat,
        text: &[u16],
        rect: D2D_RECT_F,
        color: Rgba,
        align: AlignH,
    ) {
        if text.is_empty() {
            return;
        }
        let Some(brush) = solid_brush(ctx, color) else {
            return;
        };
        let w = (rect.right - rect.left).max(1.0);
        let h = (rect.bottom - rect.top).max(1.0);
        unsafe {
            let Ok(layout) = self.dwrite.CreateTextLayout(text, format, w, h) else {
                return;
            };
            let _ = layout.SetTextAlignment(to_dwrite_align(align));
            let _ = layout.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = layout.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            let _ = layout.SetTypography(
                &self.tnum_typo,
                DWRITE_TEXT_RANGE { startPosition: 0, length: text.len() as u32 },
            );
            ctx.DrawTextLayout(
                D2D_POINT_2F { x: rect.left, y: rect.top },
                &layout,
                &brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
            );
        }
    }

    /// 栈上转换并绘制短 UTF-8 文本（适用于标签、歌名、中文状态与进程名）
    pub fn draw_str(
        &self,
        ctx: &ID2D1DeviceContext,
        format: &IDWriteTextFormat,
        text: &str,
        rect: D2D_RECT_F,
        color: Rgba,
        align: AlignH,
    ) {
        let mut buf = [0u16; 96];
        let mut len = 0usize;
        for u in text.encode_utf16() {
            if len >= buf.len() {
                break;
            }
            buf[len] = u;
            len += 1;
        }
        self.draw_utf16_tnum(ctx, format, &buf[..len], rect, color, align);
    }
}

fn make_format(
    dwrite: &IDWriteFactory,
    family: &str,
    size: f32,
    weight: DWRITE_FONT_WEIGHT,
) -> Result<IDWriteTextFormat> {
    let fam: Vec<u16> = family.encode_utf16().chain(std::iter::once(0)).collect();
    let locale: Vec<u16> = "zh-CN\0".encode_utf16().collect();
    unsafe {
        let fmt = dwrite.CreateTextFormat(
            PCWSTR(fam.as_ptr()),
            None,
            weight,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            size,
            PCWSTR(locale.as_ptr()),
        )?;
        let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
        let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
        Ok(fmt)
    }
}

fn to_dwrite_align(a: AlignH) -> DWRITE_TEXT_ALIGNMENT {
    match a {
        AlignH::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
        AlignH::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
        AlignH::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
    }
}
