// 单窗体渲染调度、自适应 60fps 停帧控制、专辑封面解码取色与显卡设备丢失自愈

use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{ID2D1RenderTarget, D2D1_BITMAP_PROPERTIES};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use super::messages::{TIMER_ANIM_ID, TIMER_NOTIFY_EXPIRE_ID};
use super::state::AppState;
use crate::core::wic_decode;
use crate::notify::NotifyKind;
use crate::render::baked::{draw_baked_island, is_baked_theme};
use crate::render::gpu_shadow::ShadowSpec;
use crate::render::layouts::{draw_unified_island, IslandRenderParams};
use crate::render::pbr::shading::ShellVisualMode;
use crate::render::primitives::color_extract::extract_accent_color;
use crate::theme::metrics::{body_rect_in_canvas, PILL_EXPANDED_H, PILL_EXPANDED_W};
use crate::theme::palette::{Rgba, ThemePalette};
use crate::theme::ThemePreset;

impl AppState {
    /// 计算灵动岛当前应达成的目标本体 DIP 尺寸（通知态始终保持当前皮肤专属黄金比例，彻底告别僵硬卡壳！）
    pub fn desired_body_size(&self) -> (f32, f32) {
        if self.expanded {
            (PILL_EXPANDED_W, PILL_EXPANDED_H)
        } else {
            let (bw, bh) = self.cfg.theme.compact_body_size();
            if self.active_notification.is_some() || is_baked_theme(self.cfg.theme) {
                // 通知态与 7 款高精烘焙皮肤均保持固定黄金比例（避免播歌切换引起冗余 SwapChain 重建）
                (bw, bh)
            } else if self.cfg.enable_audio_wave
                && (self.latest_audio.is_audible
                    || self.latest_audio.title_len > 0
                    || self.album_cover.is_some())
            {
                (bw + 16.0, bh)
            } else {
                (bw, bh)
            }
        }
    }

    /// 同步自适应 60fps 计时器（仅在弹簧形变或实时音乐声波活跃时启帧，静止时立刻归 0% CPU）
    pub fn sync_anim_timer(&mut self) {
        if self.session_suspended {
            if self.scheduler.sync_demand(false).is_some() {
                unsafe { let _ = KillTimer(self.island_win.hwnd, TIMER_ANIM_ID); }
            }
            return;
        }
        let (tw, th) = self.desired_body_size();
        self.body_w.set_target(tw);
        self.body_h.set_target(th);

        let morphing = self.body_w.is_active() || self.body_h.is_active();
        let audio_live = self.cfg.enable_audio_wave && self.latest_audio.is_audible;
        let need_high_fps = morphing || audio_live;

        if let Some(enable) = self.scheduler.sync_demand(need_high_fps) {
            unsafe {
                if enable {
                    // 形变动画保持 60fps(16ms) 丝滑，纯声波律动采用 30fps(33ms) 功耗减半
                    let interval_ms = if morphing { 16 } else { 33 };
                    let _ = SetTimer(self.island_win.hwnd, TIMER_ANIM_ID, interval_ms, None);
                } else {
                    let _ = KillTimer(self.island_win.hwnd, TIMER_ANIM_ID);
                }
            }
        }
    }

    /// 切歌时用 WIC 零依赖解码 SMTC 专辑封面，同步提取高饱和氛围主色并生成 D2D 位图
    pub fn poll_new_album_cover(&mut self) {
        let Some(bytes) = self.audio_worker.take_new_cover() else {
            return;
        };
        let Some(img) = wic_decode::decode_from_memory(&bytes) else {
            return;
        };
        self.album_accent = extract_accent_color(&img);
        let props = D2D1_BITMAP_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
        };
        let size = D2D_SIZE_U { width: img.width, height: img.height };
        let bmp = unsafe {
            ID2D1RenderTarget::CreateBitmap(
                self.island_win.surface.d2d_context(),
                size,
                Some(img.bgra.as_ptr() as *const _),
                img.width * 4,
                &props,
            )
            .ok()
        };
        if bmp.is_some() {
            self.album_cover = bmp;
        }
    }

    /// 清理已到期的通知横幅并销毁按需通知计时器
    pub fn check_notification_expiry(&mut self) {
        if self.active_notification.as_ref().is_some_and(|n| n.is_expired()) {
            self.active_notification = None;
            unsafe { let _ = KillTimer(self.island_win.hwnd, TIMER_NOTIFY_EXPIRE_ID); }
            self.sync_anim_timer();
            self.tick_animation_frame();
        }
    }

    /// 推进一帧 60fps 弹簧形变与实时音频声波渲染
    pub fn tick_animation_frame(&mut self) {
        if self.session_suspended {
            return;
        }
        let dt = self.scheduler.step_dt();
        self.latest_audio = self.audio_worker.read_snapshot();
        self.poll_new_album_cover();

        let (tw, th) = self.desired_body_size();
        self.body_w.set_target(tw);
        self.body_h.set_target(th);

        let w_moved = self.body_w.update(dt);
        let h_moved = self.body_h.update(dt);
        if w_moved || h_moved {
            self.apply_anchor_bounds(self.body_w.value, self.body_h.value);
        }

        if w_moved || h_moved || (self.cfg.enable_audio_wave && self.latest_audio.is_audible) {
            self.render_island();
        }
        self.sync_anim_timer();
    }

    /// 执行单帧一体化高奢灵动岛 3D PBR + GPU 真实高斯阴影渲染并处理设备重置恢复
    pub fn render_island(&mut self) {
        let pal = ThemePalette::for_preset(self.cfg.theme);
        let mut next_hits = self.hits;
        let preset = self.cfg.theme;
        // 胡桃木纹理严格按需懒加载：仅切到欧式胡桃木时解码，切走立刻释放显存
        if preset == ThemePreset::EuropeanWalnut {
            if self.walnut_wood.is_none() {
                self.walnut_wood = crate::render::primitives::walnut_craft::decode_walnut_bitmap(
                    self.island_win.surface.d2d_context(),
                );
            }
        } else if self.walnut_wood.is_some() {
            self.walnut_wood = None;
        }
        let cover_ref = self.album_cover.as_ref();
        let wood_ref = self.walnut_wood.as_ref();
        let note_ref = self.active_notification.as_ref();
        let proc_snap = self.proc_net.snapshot();
        let expanded = self.expanded;
        let baked_cache = &mut self.baked_cache;
        let pbr_cache = &mut self.pbr_cache;
        let gpu_shadow = &mut self.gpu_shadow;

        let shell_mode = match note_ref {
            None => ShellVisualMode::Compact,
            Some(_) if self.cfg.notify_privacy_mode => ShellVisualMode::NotifyPrivacy,
            Some(n) if n.kind == NotifyKind::WeChat => ShellVisualMode::NotifyWeChat,
            Some(_) => ShellVisualMode::NotifySystem,
        };
        let shadow_spec = shadow_spec_for(preset, &pal, shell_mode);
        let need_recreate = self.island_win.surface.draw_frame(&self.shared, |ctx, cw, ch| {
            // 极速通道：7 款高精烘焙皮肤自带真实物理投影与焦散，直通主缓冲零离屏、零每帧 3-Pass 高斯模糊！
            if !expanded && is_baked_theme(preset) {
                pbr_cache.invalidate();
                gpu_shadow.release_offscreen();
                if let Some(shell_bmp) = baked_cache.get_or_load(ctx, preset) {
                    let params = IslandRenderParams {
                        canvas_w: cw,
                        canvas_h: ch,
                        expanded: false,
                        active_tab: self.active_tab,
                        notify_privacy_mode: self.cfg.notify_privacy_mode,
                        preset,
                        palette: &pal,
                        warn_c: self.cfg.warn_temp_c,
                        crit_c: self.cfg.crit_temp_c,
                        metrics: &self.latest_metrics,
                        audio: &self.latest_audio,
                        album_cover: cover_ref,
                        walnut_wood: wood_ref,
                        pbr_shell: None,
                        album_accent: self.album_accent,
                        notification: note_ref,
                        proc_net: proc_snap,
                    };
                    next_hits = draw_baked_island(ctx, &self.fonts, &self.strokes, shell_bmp, &params);
                    return;
                }
            }

            if !is_baked_theme(preset) {
                baked_cache.invalidate();
            }
            let body = body_rect_in_canvas(cw, ch);
            let pbr_bmp = if !expanded {
                pbr_cache.get_or_render(ctx, preset, cw, ch, body, shell_mode, false)
            } else {
                None
            };
            let params = IslandRenderParams {
                canvas_w: cw,
                canvas_h: ch,
                expanded,
                active_tab: self.active_tab,
                notify_privacy_mode: self.cfg.notify_privacy_mode,
                preset,
                palette: &pal,
                warn_c: self.cfg.warn_temp_c,
                crit_c: self.cfg.crit_temp_c,
                metrics: &self.latest_metrics,
                audio: &self.latest_audio,
                album_cover: cover_ref,
                walnut_wood: wood_ref,
                pbr_shell: pbr_bmp,
                album_accent: self.album_accent,
                notification: note_ref,
                proc_net: proc_snap,
            };
            gpu_shadow.render_with_gpu_shadow(ctx, shadow_spec, |off_ctx| {
                next_hits = draw_unified_island(
                    off_ctx,
                    &self.shared.d2d_factory,
                    &self.fonts,
                    &self.strokes,
                    &params,
                );
            });
        });

        self.hits = next_hits;
        if matches!(need_recreate, Ok(true)) {
            self.recover_graphics_device();
        }
    }

    fn recover_graphics_device(&mut self) {
        if self.shared.recreate_device().is_ok() {
            let _ = self.island_win.recreate_surface(&self.shared);
            self.album_cover = None;
            self.baked_cache.invalidate();
            self.pbr_cache.invalidate();
            self.gpu_shadow = crate::render::gpu_shadow::GpuShadowLayer::new();
            self.walnut_wood = None;
            self.render_island();
        }
    }
}

fn shadow_spec_for(preset: ThemePreset, pal: &ThemePalette, mode: ShellVisualMode) -> ShadowSpec {
    // 遵循克制工业美学：通知态彻底取消整机廉价外发光晕，仅由左侧光学宝石核心响应状态
    let ambient_glow = match mode {
        ShellVisualMode::NotifyWeChat
        | ShellVisualMode::NotifySystem
        | ShellVisualMode::NotifyPrivacy => None,
        ShellVisualMode::Compact => match preset {
            ThemePreset::MechaAmber => Some((Rgba::from_rgb(252, 174, 72, 0.38), 10.0)),
            ThemePreset::LiquidSplit => Some((Rgba::from_rgb(86, 176, 255, 0.32), 10.0)),
            ThemePreset::VacuumTube => Some((Rgba::from_rgb(232, 92, 186, 0.32), 11.0)),
            ThemePreset::EmeraldCrystal => Some((Rgba::from_rgb(56, 224, 168, 0.30), 10.0)),
            _ => None,
        },
    };
    ShadowSpec {
        color: pal.shadow_color,
        contact_alpha: if preset.prefers_dark_chrome() { 0.62 } else { 0.46 },
        cast_alpha: if preset.prefers_dark_chrome() { 0.48 } else { 0.36 },
        spread_scale: 1.0,
        ambient_glow,
    }
}
