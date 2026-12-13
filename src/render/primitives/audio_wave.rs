// 高质感桌面音频动态声波原语（支持极薄胶囊 5 柱迷你声纹 + 展开态 16 柱/双层流体声浪）
// 支持绑定专辑封面主色调，使播歌时的声纹与封面光学氛围自然呼应。

use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN, D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{ID2D1DeviceContext, ID2D1Factory1};

use crate::audio::{AudioSnapshot, BAND_COUNT};
use crate::render::resources::{solid_brush, SharedStrokes};
use crate::theme::palette::{Rgba, ThemePalette};
use crate::theme::ThemePreset;

/// 极薄音乐融合态右侧 5 柱精致动态声纹（零喧宾夺主，苹果级律动细节）
pub fn draw_mini_wave(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    rect: D2D_RECT_F,
    audio: &AudioSnapshot,
    primary: Rgba,
    secondary: Rgba,
) {
    const BARS: usize = 5;
    const PICK: [usize; BARS] = [1, 4, 7, 10, 13];
    let w = (rect.right - rect.left).max(12.0);
    let half_h = (rect.bottom - rect.top) * 0.44;
    let mid_y = (rect.top + rect.bottom) * 0.5;
    let step = w / BARS as f32;

    for (i, &band_idx) in PICK.iter().enumerate() {
        let u = i as f32 / (BARS - 1) as f32;
        let env = 0.55 + 0.45 * (u * std::f32::consts::PI).sin();
        let len = if audio.is_audible {
            (audio.bands[band_idx] * env * half_h).clamp(1.8, half_h)
        } else {
            1.6
        };
        let col = if audio.is_audible {
            primary.lerp(secondary, u * 0.55)
        } else {
            secondary.with_alpha(0.42)
        };
        let x = rect.left + (i as f32 + 0.5) * step;
        if let Some(brush) = solid_brush(ctx, col) {
            unsafe {
                ctx.DrawLine(
                    D2D_POINT_2F { x, y: mid_y - len },
                    D2D_POINT_2F { x, y: mid_y + len },
                    &brush,
                    2.0,
                    &strokes.round,
                );
            }
        }
    }
}

/// 展开控制台宽幅动态声波（暗夜高定走双层流体丝带，曜石/瓷釉走 16 频段对称精雕柱）
pub fn draw_audio_wave(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    strokes: &SharedStrokes,
    rect: D2D_RECT_F,
    audio: &AudioSnapshot,
    preset: ThemePreset,
    palette: &ThemePalette,
    accent_override: Option<Rgba>,
) {
    let w = (rect.right - rect.left).max(8.0);
    let mid_y = (rect.top + rect.bottom) * 0.5;
    let primary = accent_override.unwrap_or(palette.wave_primary);
    let secondary = palette.wave_secondary;

    if !audio.is_audible {
        let step = w / BAND_COUNT as f32;
        if let Some(muted) = solid_brush(ctx, secondary.with_alpha(0.32)) {
            for i in 0..BAND_COUNT {
                let x = rect.left + (i as f32 + 0.5) * step;
                unsafe {
                    ctx.DrawLine(
                        D2D_POINT_2F { x, y: mid_y - 1.4 },
                        D2D_POINT_2F { x, y: mid_y + 1.4 },
                        &muted,
                        1.6,
                        &strokes.round,
                    );
                }
            }
        }
        return;
    }

    match preset {
        ThemePreset::CoutureNoir => {
            draw_dual_ribbon(ctx, factory, strokes, rect, audio, primary, secondary)
        }
        ThemePreset::EuropeanWalnut
        | ThemePreset::DropletBlue
        | ThemePreset::ObsidianPro
        | ThemePreset::EditorialAlabaster => {
            draw_symmetrical_bars(ctx, strokes, rect, audio, primary, secondary)
        }
    }
}

fn draw_symmetrical_bars(
    ctx: &ID2D1DeviceContext,
    strokes: &SharedStrokes,
    rect: D2D_RECT_F,
    audio: &AudioSnapshot,
    primary: Rgba,
    secondary: Rgba,
) {
    let w = rect.right - rect.left;
    let half_h = (rect.bottom - rect.top) * 0.46;
    let mid_y = (rect.top + rect.bottom) * 0.5;
    let step = w / BAND_COUNT as f32;
    let bar_w = (step * 0.42).clamp(1.6, 2.4);

    for i in 0..BAND_COUNT {
        let u = i as f32 / (BAND_COUNT - 1) as f32;
        let env = 0.35 + 0.65 * (u * std::f32::consts::PI).sin();
        let amp = (audio.bands[i] * env).clamp(0.06, 1.0);
        let len = (amp * half_h).max(1.5);
        let x = rect.left + (i as f32 + 0.5) * step;

        let col = primary.lerp(secondary, u * 0.65);
        if let Some(brush) = solid_brush(ctx, col) {
            unsafe {
                ctx.DrawLine(
                    D2D_POINT_2F { x, y: mid_y - len },
                    D2D_POINT_2F { x, y: mid_y + len },
                    &brush,
                    bar_w,
                    &strokes.round,
                );
            }
        }
    }
}

fn draw_dual_ribbon(
    ctx: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    strokes: &SharedStrokes,
    rect: D2D_RECT_F,
    audio: &AudioSnapshot,
    primary: Rgba,
    secondary: Rgba,
) {
    let w = rect.right - rect.left;
    let half_h = (rect.bottom - rect.top) * 0.44;
    let mid_y = (rect.top + rect.bottom) * 0.5;
    let energy = (0.28 + audio.bass_energy * 0.72).clamp(0.2, 1.0);

    let configs = [(primary, 1.6f32, 1.0f32, 0.0f32), (secondary, 1.2f32, -0.78f32, 1.25f32)];
    for (col, stroke_w, dir, phase_off) in configs {
        let Ok(geo) = (unsafe { factory.CreatePathGeometry() }) else {
            continue;
        };
        let Ok(sink) = (unsafe { geo.Open() }) else {
            continue;
        };
        let steps = 28usize;
        for s in 0..=steps {
            let u = s as f32 / steps as f32;
            let env = (u * std::f32::consts::PI).sin().max(0.0).powf(1.6);
            let band_idx = ((u * (BAND_COUNT - 1) as f32) as usize).min(BAND_COUNT - 1);
            let local = 0.35 + 0.65 * audio.bands[band_idx];
            let wave = (u * 9.5 + audio.phase + phase_off).sin() * env * local * energy;
            let pt = D2D_POINT_2F { x: rect.left + u * w, y: mid_y + wave * half_h * dir };
            unsafe {
                if s == 0 {
                    sink.BeginFigure(pt, D2D1_FIGURE_BEGIN_HOLLOW);
                } else {
                    sink.AddLine(pt);
                }
            }
        }
        unsafe {
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
            if sink.Close().is_ok() {
                if let Some(brush) = solid_brush(ctx, col) {
                    ctx.DrawGeometry(&geo, &brush, stroke_w, &strokes.round);
                }
            }
        }
    }
}
