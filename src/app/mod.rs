// 应用消息循环入口与单窗体精简 WndProc 路由分发器

pub mod dispatch;
pub mod handlers;
pub mod messages;
pub mod power_guard;
pub mod state;

use std::cell::RefCell;
use windows::core::Result;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, DispatchMessageW, GetMessageW, PostQuitMessage, SendMessageW,
    TranslateMessage, HTCAPTION, HTCLIENT, HTTRANSPARENT, MSG, SC_MOVE, WA_INACTIVE, WINDOWPOS,
    WM_ACTIVATE, WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_DPICHANGED, WM_ENDSESSION, WM_EXITSIZEMOVE, WM_HOTKEY,
    WM_KEYDOWN, WM_LBUTTONDOWN, WM_NCHITTEST, WM_POWERBROADCAST, WM_RBUTTONUP, WM_SYSCOMMAND,
    WM_TIMER, WM_WINDOWPOSCHANGING, WM_WTSSESSION_CHANGE,
};

use messages::{
    HOTKEY_TOGGLE_EXPAND, HOTKEY_TOGGLE_LOCK, HOTKEY_TOGGLE_PRIVACY, TIMER_ANIM_ID,
    TIMER_EXPANDED_NET_ID, TIMER_NOTIFY_EXPIRE_ID, WM_APP_DATA_READY, WM_APP_NOTIFY, WM_APP_TRAY,
};
use power_guard::{PowerAndShellGuard, WTS_SESSION_LOCK_CODE, WTS_SESSION_UNLOCK_CODE};
use state::AppState;
use crate::config::autostart;
use crate::render::layouts::IslandTab;
use crate::window::dpi::{phys_to_dip, window_dpi};
use crate::window::interaction::{apply_snap_to_windowpos, ensure_topmost, hit_rect};
use crate::window::tray::menu::show_context_menu;

thread_local! {
    static APP: RefCell<Option<AppState>> = const { RefCell::new(None) };
}

/// 启动 Dock Pulse 单窗体灵动岛主事件循环（阻塞直至退出）
pub fn run() -> Result<()> {
    let mut app = AppState::initialize(wndproc)?;
    app.render_island();
    app.sync_anim_timer();
    app.shared.trim_memory();
    APP.with(|cell| *cell.borrow_mut() = Some(app));

    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    APP.with(|cell| {
        let _ = cell.borrow_mut().take();
    });
    Ok(())
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let handled = APP.with(|cell| {
        let Ok(mut borrow) = cell.try_borrow_mut() else {
            return None;
        };
        let app = borrow.as_mut()?;
        route_message(app, hwnd, msg, wparam, lparam)
    });

    if let Some(res) = handled {
        return res;
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn route_message(
    app: &mut AppState,
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> Option<LRESULT> {
    if app.power_guard.taskbar_created_msg != 0 && msg == app.power_guard.taskbar_created_msg {
        app.tray.register();
        ensure_topmost(app.island_win.hwnd);
        return Some(LRESULT(0));
    }

    // 通知通道 1：Win32 SHELLHOOK 任务栏闪烁 (HSHELL_FLASH) 与后台微信/QQ 角标重绘，零延迟直达灵动岛
    if app.shell_hook.shellhook_msg != 0 && msg == app.shell_hook.shellhook_msg {
        if let Some(note) = app.shell_hook.handle_message(wparam, lparam, app.cfg.notify_privacy_mode) {
            app.push_notification(note);
        }
        return Some(LRESULT(0));
    }

    match msg {
        WM_APP_DATA_READY => {
            app.latest_metrics = app.sensor_worker.read_snapshot();
            app.latest_audio = app.audio_worker.read_snapshot();
            app.poll_new_album_cover();
            app.render_island();
            app.sync_anim_timer();
            Some(LRESULT(0))
        }

        WM_APP_NOTIFY => {
            if let Some(note) = app.notify_listener.pop_latest() {
                app.push_notification(note);
            }
            Some(LRESULT(0))
        }

        WM_TIMER => {
            if wparam.0 == TIMER_ANIM_ID {
                app.tick_animation_frame();
            } else if wparam.0 == TIMER_EXPANDED_NET_ID && app.expanded {
                if app.proc_net_pending_init {
                    app.proc_net_pending_init = false;
                    app.proc_net.activate();
                    unsafe {
                        let _ = windows::Win32::UI::WindowsAndMessaging::SetTimer(
                            hwnd,
                            TIMER_EXPANDED_NET_ID,
                            1000,
                            None,
                        );
                    }
                } else {
                    app.proc_net.refresh();
                }
                app.render_island();
            } else if wparam.0 == TIMER_NOTIFY_EXPIRE_ID {
                app.check_notification_expiry();
            }
            Some(LRESULT(0))
        }

        WM_APP_TRAY => {
            let evt = (lparam.0 & 0xFFFF) as u32;
            if evt == WM_RBUTTONUP || evt == WM_LBUTTONDOWN {
                open_menu(app);
            }
            Some(LRESULT(0))
        }

        WM_RBUTTONUP => {
            open_menu(app);
            Some(LRESULT(0))
        }

        WM_COMMAND => {
            let cmd_id = (wparam.0 & 0xFFFF) as u32;
            if let Some(cmd) = crate::window::tray::menu::TrayCommand::from_id(cmd_id) {
                app.handle_tray_command(cmd);
                return Some(LRESULT(0));
            }
            None
        }

        WM_HOTKEY => {
            let id = wparam.0 as i32;
            if id == HOTKEY_TOGGLE_LOCK {
                app.toggle_click_through();
            } else if id == HOTKEY_TOGGLE_EXPAND {
                app.open_console_tab(IslandTab::Network);
            } else if id == HOTKEY_TOGGLE_PRIVACY {
                app.toggle_privacy_mode();
            }
            Some(LRESULT(0))
        }

        WM_NCHITTEST => {
            let (dx, dy) = screen_lparam_to_dip(hwnd, lparam);
            if app.is_interactive_hit(dx, dy) {
                Some(LRESULT(HTCLIENT as isize))
            } else if !hit_rect(dx, dy, app.hits.body_rect) {
                Some(LRESULT(HTTRANSPARENT as isize))
            } else {
                Some(LRESULT(HTCAPTION as isize))
            }
        }

        WM_LBUTTONDOWN => {
            let (dx, dy) = client_lparam_to_dip(hwnd, lparam);
            if !app.on_island_click(dx, dy) && hit_rect(dx, dy, app.hits.body_rect) {
                unsafe { let _ = SendMessageW(hwnd, WM_SYSCOMMAND, WPARAM(SC_MOVE as usize + 2), LPARAM(0)); }
            }
            Some(LRESULT(0))
        }

        WM_ACTIVATE => {
            let state = (wparam.0 & 0xFFFF) as u32;
            if state == WA_INACTIVE && app.expanded && !app.menu_open {
                app.set_expanded(false, None);
            }
            Some(LRESULT(0))
        }

        WM_KEYDOWN => {
            if wparam.0 as u16 == VK_ESCAPE.0 && app.expanded {
                app.set_expanded(false, None);
            }
            Some(LRESULT(0))
        }

        WM_WINDOWPOSCHANGING => {
            if lparam.0 != 0 {
                let pos = unsafe { &mut *(lparam.0 as *mut WINDOWPOS) };
                apply_snap_to_windowpos(hwnd, pos, app.cfg.edge_snap);
            }
            Some(LRESULT(0))
        }

        WM_EXITSIZEMOVE => {
            app.save_current_anchor();
            Some(LRESULT(0))
        }

        WM_DPICHANGED => {
            app.apply_anchor_bounds(app.window_bound_w, app.window_bound_h);
            app.render_island();
            Some(LRESULT(0))
        }

        WM_WTSSESSION_CHANGE => {
            if wparam.0 == WTS_SESSION_LOCK_CODE {
                app.set_suspended(true);
            } else if wparam.0 == WTS_SESSION_UNLOCK_CODE {
                app.set_suspended(false);
            }
            Some(LRESULT(0))
        }

        WM_POWERBROADCAST => {
            if let Some(off) = PowerAndShellGuard::parse_display_off(wparam.0, lparam.0) {
                app.set_suspended(off);
            }
            Some(LRESULT(0))
        }

        WM_CLOSE | WM_ENDSESSION | WM_DESTROY => {
            unsafe { PostQuitMessage(0); }
            Some(LRESULT(0))
        }

        _ => None,
    }
}

fn open_menu(app: &mut AppState) {
    app.menu_open = true;
    let src = app.latest_metrics.sources.summary_zh();
    let auto = autostart::is_enabled();
    let cmd = show_context_menu(app.island_win.hwnd, &app.cfg, &src, auto);
    app.menu_open = false;
    if let Some(c) = cmd {
        app.handle_tray_command(c);
    }
}

fn client_lparam_to_dip(hwnd: HWND, lparam: LPARAM) -> (f32, f32) {
    let x = (lparam.0 & 0xFFFF) as i16 as i32;
    let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
    let dpi = window_dpi(hwnd);
    (phys_to_dip(x, dpi), phys_to_dip(y, dpi))
}

fn screen_lparam_to_dip(hwnd: HWND, lparam: LPARAM) -> (f32, f32) {
    let mut pt = POINT {
        x: (lparam.0 & 0xFFFF) as i16 as i32,
        y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
    };
    unsafe { let _ = ScreenToClient(hwnd, &mut pt); }
    let dpi = window_dpi(hwnd);
    (phys_to_dip(pt.x, dpi), phys_to_dip(pt.y, dpi))
}
