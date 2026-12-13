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
use crate::render::layouts::{draw_unified_island, IslandRenderParams};
use crate::render::primitives::color_extract::extract_accent_color;
use crate::theme::metrics::{
    PILL_COMPACT_H, PILL_COMPACT_W, PILL_EXPANDED_H, PILL_EXPANDED_W, PILL_MUSIC_H, PILL_MUSIC_W,
    PILL_NOTIFY_H, PILL_NOTIFY_W,
};
use crate::theme::palette::ThemePalette;

impl AppState {
    /// 计算灵动岛当前应达成的目标本体 DIP 尺寸
    pub fn desired_body_size(&self) -> (f32, f32) {
        if self.active_notification.is_some() {
            (PILL_NOTIFY_W, PILL_NOTIFY_H)
        } else if self.expanded {
            (PILL_EXPANDED_W, PILL_EXPANDED_H)
        } else if self.cfg.enable_audio_wave
            && (self.latest_audio.is_audible
                || self.latest_audio.title_len > 0
                || self.album_cover.is_some())
        {
            (PILL_MUSIC_W, PILL_MUSIC_H)
        } else {
            (PILL_COMPACT_W, PILL_COMPACT_H)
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
        let marquee_live = self.cfg.theme.has_droplet_marquee();
        let ripple_live = self.ripples.iter().any(|r| r.active);
        let need_high_fps = morphing || audio_live || marquee_live || ripple_live;

        if let Some(enable) = self.scheduler.sync_demand(need_high_fps) {
            unsafe {
                if enable {
                    // 约 42fps（24ms）兼顾丝绸般顺滑跑马灯与超低稳态 CPU 占用
                    let interval = if morphing || audio_live { 16 } else { 24 };
                    let _ = SetTimer(self.island_win.hwnd, TIMER_ANIM_ID, interval, None);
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

        let marquee_live = self.cfg.theme.has_droplet_marquee();
        if marquee_live {
            // 约 4.1 秒丝滑环绕整圈一周，沉稳流畅
            self.marquee_phase = (self.marquee_phase + dt * 0.24) % 1.0;
        }
        let mut ripple_dirty = false;
        for r in &mut self.ripples {
            if r.active {
                r.advance(dt);
                ripple_dirty = true;
            }
        }

        if w_moved
            || h_moved
            || marquee_live
            || ripple_dirty
            || (self.cfg.enable_audio_wave && self.latest_audio.is_audible)
        {
            self.render_island();
        }
        self.sync_anim_timer();
    }

    /// 执行单帧一体化高奢灵动岛 Direct2D 绘制并处理设备重置恢复
    pub fn render_island(&mut self) {
        let pal = ThemePalette::for_preset(self.cfg.theme);
        let mut next_hits = self.hits;
        let cover_ref = self.album_cover.as_ref();
        let wood_ref = self.walnut_wood.as_ref();
        let note_ref = self.active_notification.as_ref();
        let proc_snap = self.proc_net.snapshot();

        let need_recreate = self.island_win.surface.draw_frame(&self.shared, |ctx, cw, ch| {
            let params = IslandRenderParams {
                canvas_w: cw,
                canvas_h: ch,
                expanded: self.expanded,
                active_tab: self.active_tab,
                notify_privacy_mode: self.cfg.notify_privacy_mode,
                marquee_phase: self.marquee_phase,
                ripples: &self.ripples,
                preset: self.cfg.theme,
                palette: &pal,
                warn_c: self.cfg.warn_temp_c,
                crit_c: self.cfg.crit_temp_c,
                metrics: &self.latest_metrics,
                audio: &self.latest_audio,
                album_cover: cover_ref,
                walnut_wood: wood_ref,
                album_accent: self.album_accent,
                notification: note_ref,
                proc_net: proc_snap,
            };
            next_hits = draw_unified_island(
                ctx,
                &self.shared.d2d_factory,
                &self.fonts,
                &self.strokes,
                &params,
            );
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
            self.walnut_wood = crate::render::primitives::walnut_craft::decode_walnut_bitmap(
                self.island_win.surface.d2d_context(),
            );
            self.render_island();
        }
    }
}
