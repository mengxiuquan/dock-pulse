// 单窗体业务交互处理器：菜单指令、热区单击、展开/收起控制台、通知直达与配置热重载

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    KillTimer, PostQuitMessage, SetForegroundWindow, SetTimer,
};

use super::messages::{TIMER_EXPANDED_NET_ID, TIMER_NOTIFY_EXPIRE_ID};
use super::state::AppState;
use crate::audio::smtc;
use crate::config::autostart;
use crate::config::codec::{load_or_create, save_to_path};
use crate::notify::{IslandNotification, NotifyKind};
use crate::render::layouts::IslandTab;
use crate::theme::metrics::{SHADOW_PAD_TOP, SHADOW_PAD_X};
use crate::theme::ThemePreset;
use crate::window::backdrop::apply_backdrop;
use crate::window::dpi::{dip_to_phys, window_dpi};
use crate::window::interaction::{
    bring_window_to_front, ensure_topmost, focus_wechat_window, hit_rect, set_click_through,
};
use crate::window::tray::menu::TrayCommand;

impl AppState {
    /// 处理系统托盘或浮窗右键菜单命令
    pub fn handle_tray_command(&mut self, cmd: TrayCommand) {
        match cmd {
            TrayCommand::ToggleClickThrough => self.toggle_click_through(),
            TrayCommand::OpenConsoleNet => self.open_console_tab(IslandTab::Network),
            TrayCommand::OpenConsoleDisk => self.open_console_tab(IslandTab::Disk),
            TrayCommand::ResetCenterTop => self.reset_center_top(),
            TrayCommand::TestWeChatNotify => {
                let demo = IslandNotification::detailed(
                    NotifyKind::WeChat,
                    "微信",
                    Some("林清许".into()),
                    Some("发你一份新版界面评审图，有空看看效果".into()),
                    None,
                );
                self.push_notification(demo);
            }
            TrayCommand::TogglePrivacyMode => self.toggle_privacy_mode(),
            TrayCommand::ThemeMecha => self.set_theme(ThemePreset::MechaAmber),
            TrayCommand::ThemeLiquid => self.set_theme(ThemePreset::LiquidSplit),
            TrayCommand::ThemeTube => self.set_theme(ThemePreset::VacuumTube),
            TrayCommand::ThemeCrystal => self.set_theme(ThemePreset::EmeraldCrystal),
            TrayCommand::ThemeBraun => self.set_theme(ThemePreset::BraunCeramic),
            TrayCommand::ThemeSwiss => self.set_theme(ThemePreset::SwissHorology),
            TrayCommand::ThemeWedgwood => self.set_theme(ThemePreset::WedgwoodPorcelain),
            TrayCommand::ThemeTravertine => self.set_theme(ThemePreset::TravertineVilla),
            TrayCommand::ThemeWalnut => self.set_theme(ThemePreset::EuropeanWalnut),
            TrayCommand::ThemeOptical => self.set_theme(ThemePreset::OpticalGlass),
            TrayCommand::ThemeMechaFrost => self.set_theme(ThemePreset::MechaFrost),
            TrayCommand::ThemeLabAcrylic => self.set_theme(ThemePreset::LabAcrylic),
            TrayCommand::ThemeAmberDrop => self.set_theme(ThemePreset::AmberDrop),
            TrayCommand::ThemeFlipClock => self.set_theme(ThemePreset::FlipClock),
            TrayCommand::ThemeCrescentGlass => self.set_theme(ThemePreset::CrescentGlass),
            TrayCommand::ToggleAudioWave => {
                self.cfg.enable_audio_wave = !self.cfg.enable_audio_wave;
                self.audio_worker.set_enabled(self.cfg.enable_audio_wave);
                if !self.cfg.enable_audio_wave {
                    self.album_cover = None;
                    self.album_accent = None;
                }
                self.persist_and_redraw();
            }
            TrayCommand::ToggleAutoStart => {
                let next = !autostart::is_enabled();
                let _ = autostart::set_enabled(next);
            }
            TrayCommand::ReloadConfig => self.reload_config(),
            TrayCommand::ExitApp => unsafe { PostQuitMessage(0); },
        }
    }

    pub fn toggle_click_through(&mut self) {
        self.cfg.click_through = !self.cfg.click_through;
        if self.cfg.click_through && self.expanded {
            self.set_expanded(false, None);
        }
        set_click_through(self.island_win.hwnd, self.cfg.click_through);
        self.persist_and_redraw();
    }

    /// 一键切换「通知隐私模式」（隐藏/显示发件人与消息正文，正展示通知时实时刷新不打断）
    pub fn toggle_privacy_mode(&mut self) {
        self.cfg.notify_privacy_mode = !self.cfg.notify_privacy_mode;
        if let Some(ref mut cur) = self.active_notification {
            cur.created_at = std::time::Instant::now();
        }
        self.persist_and_redraw();
    }

    pub fn set_theme(&mut self, theme: ThemePreset) {
        self.cfg.theme = theme;
        apply_backdrop(self.island_win.hwnd, self.cfg.backdrop, theme.prefers_dark_chrome());
        if !self.expanded {
            let (bw, bh) = self.desired_compact_size();
            self.body_w.snap(bw);
            self.body_h.snap(bh);
            self.sync_window_bounds();
        }
        self.persist_and_redraw();
        self.shared.trim_memory();
    }

    pub fn reset_center_top(&mut self) {
        self.cfg.auto_center_top = true;
        self.cfg.center_x = -1;
        self.cfg.top_y = -1;
        self.apply_anchor_bounds(self.body_w.value, self.body_h.value);
        self.persist_and_redraw();
    }

    /// 打开指定 Tab 的展开控制台（若已在该 Tab 且展开则自动收起）
    pub fn open_console_tab(&mut self, tab: IslandTab) {
        if self.expanded && self.active_tab == tab {
            self.set_expanded(false, None);
        } else {
            self.set_expanded(true, Some(tab));
        }
    }

    /// 切换展开/收起控制台并按需启停 ETW 进程网速监控
    pub fn set_expanded(&mut self, expand: bool, tab: Option<IslandTab>) {
        if let Some(t) = tab {
            self.active_tab = t;
        }
        self.expanded = expand;
        if expand {
            self.active_notification = None;
            if self.cfg.click_through {
                self.cfg.click_through = false;
                set_click_through(self.island_win.hwnd, false);
            }
            ensure_topmost(self.island_win.hwnd);
            // 展开时激活焦点以支持点击桌面外部自动收起与按 ESC 收起
            unsafe { let _ = SetForegroundWindow(self.island_win.hwnd); }
        }

        let need_net = self.expanded && self.active_tab == IslandTab::Network;
        if need_net {
            // 绝不在点击展开瞬间同步阻塞主线程枚举系统套接字！延迟 180ms 待展开动画流畅滑出后再首刷
            self.proc_net_pending_init = true;
            unsafe { let _ = SetTimer(self.island_win.hwnd, TIMER_EXPANDED_NET_ID, 180, None); }
        } else {
            self.proc_net_pending_init = false;
            self.proc_net.deactivate();
            unsafe { let _ = KillTimer(self.island_win.hwnd, TIMER_EXPANDED_NET_ID); }
        }

        // 展开时一次性预先扩容大画布，整段展开与收缩动画期间 0 次 ResizeBuffers！
        self.sync_window_bounds();
        self.sync_anim_timer();
        self.render_island();
    }

    /// 推送一条微信/QQ/系统通知到灵动岛（带跨通道去重与苹果级 Q 弹阻尼脉冲动效，5 秒后优雅回弹）
    pub fn push_notification(&mut self, note: IslandNotification) {
        if let Some(ref mut cur) = self.active_notification {
            if cur.kind == note.kind && cur.created_at.elapsed() < std::time::Duration::from_secs(3) {
                cur.created_at = std::time::Instant::now();
                // 带具体发件人/正文的 Toast 到达时无缝升级当前提醒，通用提醒不覆盖已有详情
                if note.has_details() {
                    cur.app_name = note.app_name;
                    cur.sender = note.sender;
                    cur.content = note.content;
                    if note.target_hwnd.is_some() {
                        cur.target_hwnd = note.target_hwnd;
                    }
                    self.render_island();
                }
                return;
            }
        }

        let fresh_pop = self.active_notification.is_none();
        self.active_notification = Some(note);
        if fresh_pop && !crate::render::baked::is_baked_theme(self.cfg.theme) {
            // 非烘焙经典皮肤保留轻盈阻尼微弹，7 款高精烘焙皮肤保持稳重零 Resize 切换
            self.body_w.velocity += 240.0;
            self.body_h.velocity += 220.0;
        }
        ensure_topmost(self.island_win.hwnd);
        unsafe { let _ = SetTimer(self.island_win.hwnd, TIMER_NOTIFY_EXPIRE_ID, 500, None); }
        self.render_island();
        self.sync_anim_timer();
    }

    /// 判断光标 DIP 坐标是否命中按钮热区（命中返回 true 供 WM_NCHITTEST 返回 HTCLIENT）
    pub fn is_interactive_hit(&self, dx: f32, dy: f32) -> bool {
        if self.hits.notify_action_rect.is_some_and(|r| hit_rect(dx, dy, r)) {
            return true;
        }
        if hit_rect(dx, dy, self.hits.expand_toggle_rect)
            || hit_rect(dx, dy, self.hits.play_pause_rect)
            || hit_rect(dx, dy, self.hits.privacy_btn_rect)
        {
            return true;
        }
        if self.expanded {
            hit_rect(dx, dy, self.hits.theme_btn_rect)
                || hit_rect(dx, dy, self.hits.tab_net_rect)
                || hit_rect(dx, dy, self.hits.tab_disk_rect)
                || self.hits.elevate_btn_rect.is_some_and(|r| hit_rect(dx, dy, r))
        } else {
            hit_rect(dx, dy, self.hits.ssd_rect) || hit_rect(dx, dy, self.hits.net_rect)
        }
    }

    /// 响应浮窗左键单击，返回是否已被交互热区消费
    pub fn on_island_click(&mut self, dx: f32, dy: f32) -> bool {
        if hit_rect(dx, dy, self.hits.privacy_btn_rect) {
            self.toggle_privacy_mode();
            return true;
        }

        if self.active_notification.is_some() {
            let hit_banner = self.hits.notify_action_rect.is_some_and(|r| hit_rect(dx, dy, r))
                || hit_rect(dx, dy, self.hits.expand_toggle_rect);
            if hit_banner {
                if let Some(note) = self.active_notification.take() {
                    unsafe { let _ = KillTimer(self.island_win.hwnd, TIMER_NOTIFY_EXPIRE_ID); }
                    if let Some(raw) = note.target_hwnd {
                        bring_window_to_front(HWND(raw as *mut _));
                    } else if note.kind == NotifyKind::WeChat {
                        focus_wechat_window();
                    }
                    self.render_island();
                    self.sync_anim_timer();
                }
                return true;
            }
        }

        if hit_rect(dx, dy, self.hits.play_pause_rect) {
            smtc::toggle_play_pause();
            return true;
        }
        if hit_rect(dx, dy, self.hits.expand_toggle_rect) {
            self.set_expanded(!self.expanded, None);
            return true;
        }

        if self.expanded {
            if hit_rect(dx, dy, self.hits.theme_btn_rect) {
                self.set_theme(self.cfg.theme.next());
                return true;
            }
            if hit_rect(dx, dy, self.hits.tab_net_rect) {
                self.set_expanded(true, Some(IslandTab::Network));
                return true;
            }
            if hit_rect(dx, dy, self.hits.tab_disk_rect) {
                self.set_expanded(true, Some(IslandTab::Disk));
                return true;
            }
            if let Some(btn) = self.hits.elevate_btn_rect {
                if hit_rect(dx, dy, btn) && crate::sensors::proc_net::relaunch_as_admin() {
                    unsafe { PostQuitMessage(0); }
                }
                return true;
            }
            false
        } else if hit_rect(dx, dy, self.hits.net_rect) {
            self.set_expanded(true, Some(IslandTab::Network));
            true
        } else if hit_rect(dx, dy, self.hits.ssd_rect) {
            self.set_expanded(true, Some(IslandTab::Disk));
            true
        } else {
            false
        }
    }

    /// 拖拽结束后持久化胶囊本体的水平中心 X 与顶边 Y 锚点
    pub fn save_current_anchor(&mut self) {
        let r = self.island_win.window_rect();
        let dpi = window_dpi(self.island_win.hwnd);
        let pad_x = dip_to_phys(SHADOW_PAD_X, dpi);
        let pad_top = dip_to_phys(SHADOW_PAD_TOP, dpi);
        let body_l = r.left + pad_x;
        let body_r = r.right - pad_x;
        self.cfg.center_x = (body_l + body_r) / 2;
        self.cfg.top_y = r.top + pad_top;
        self.cfg.auto_center_top = false;
        let _ = save_to_path(&self.cfg, &self.cfg_path);
    }

    /// 热重载磁盘 config.toml 并即时应用全部设置
    pub fn reload_config(&mut self) {
        let (new_cfg, path) = load_or_create();
        self.cfg = new_cfg;
        self.cfg_path = path;
        self.sensor_worker.set_interval_ms(self.cfg.interval_ms);
        self.audio_worker.set_enabled(self.cfg.enable_audio_wave);
        set_click_through(self.island_win.hwnd, self.cfg.click_through);
        apply_backdrop(self.island_win.hwnd, self.cfg.backdrop, self.cfg.theme.prefers_dark_chrome());
        let (bw, bh) = self.desired_body_size();
        self.body_w.snap(bw);
        self.body_h.snap(bh);
        self.apply_anchor_bounds(bw, bh);
        self.render_island();
        self.sync_anim_timer();
    }

    /// 锁屏 / 息屏休眠状态切换（挂起全部后台采集、音频与通知轮询）
    pub fn set_suspended(&mut self, suspended: bool) {
        self.session_suspended = suspended;
        self.sensor_worker.set_paused(suspended);
        self.audio_worker.set_paused(suspended);
        self.notify_listener.set_paused(suspended);
        self.sync_anim_timer();
    }

    fn persist_and_redraw(&mut self) {
        let _ = save_to_path(&self.cfg, &self.cfg_path);
        self.render_island();
        self.sync_anim_timer();
    }
}
