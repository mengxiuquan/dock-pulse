// 多通道统一后台通知监听线程
// 汇聚「Win10/11 Toast UIA + IM 弹窗」「WPN 数据库 WAL 实时正文解析」「WASAPI IM 提示音脉冲」，
// 与主线程的 ShellHook（HSHELL_FLASH 任务栏闪烁）协同形成全覆盖零侵入通知引擎。

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, PeekMessageW, PostMessageW, TranslateMessage, EVENT_OBJECT_SHOW,
    EVENT_SYSTEM_ALERT, MSG, PM_REMOVE, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
};

use super::audio_alert::{build_audio_notification, ImAudioAlertDetector};
use super::toast_uia::inspect_win_event;
use super::wpn_toast::WpnWalWatcher;
use super::IslandNotification;

struct HookShared {
    queue: Mutex<VecDeque<IslandNotification>>,
    notify_hwnd: isize,
    notify_msg: u32,
    last_dedup: Mutex<(String, Instant)>,
}

static HOOK_STATE: Mutex<Option<Arc<HookShared>>> = Mutex::new(None);

pub struct NotificationListener {
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    shared: Arc<HookShared>,
    handle: Option<JoinHandle<()>>,
}

impl NotificationListener {
    pub fn start(notify_hwnd: HWND, notify_msg: u32) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let paused = Arc::new(AtomicBool::new(false));
        let shared = Arc::new(HookShared {
            queue: Mutex::new(VecDeque::with_capacity(8)),
            notify_hwnd: notify_hwnd.0 as isize,
            notify_msg,
            last_dedup: Mutex::new((String::new(), Instant::now() - Duration::from_secs(10))),
        });

        if let Ok(mut slot) = HOOK_STATE.lock() {
            *slot = Some(Arc::clone(&shared));
        }

        let stop_bg = Arc::clone(&stop);
        let paused_bg = Arc::clone(&paused);
        let handle = thread::Builder::new()
            .name("dock-pulse-notify".into())
            .spawn(move || unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                let h_show = SetWinEventHook(
                    EVENT_OBJECT_SHOW,
                    EVENT_OBJECT_SHOW,
                    None,
                    Some(win_event_proc),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                );
                let h_alert = SetWinEventHook(
                    EVENT_SYSTEM_ALERT,
                    EVENT_SYSTEM_ALERT,
                    None,
                    Some(win_event_proc),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                );

                let mut audio_detector = ImAudioAlertDetector::new();
                let mut wpn_watcher = WpnWalWatcher::new();
                let mut tick_count = 0u32;
                let mut msg = MSG::default();

                while !stop_bg.load(Ordering::Relaxed) {
                    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }

                    if !paused_bg.load(Ordering::Relaxed) {
                        tick_count = tick_count.wrapping_add(1);
                        // ~150ms 扫描一次 IM 提示音上升沿
                        if tick_count % 3 == 0 {
                            if let Some((kind, app)) = audio_detector.poll() {
                                push_deduped(build_audio_notification(kind, app));
                            }
                        }
                        // ~400ms 检查一次 Windows 通知中心 WAL 增量（无变化仅一次 metadata stat）
                        if tick_count % 8 == 0 {
                            if let Some(wpn_note) = wpn_watcher.poll() {
                                push_deduped(wpn_note);
                            }
                        }
                    }

                    thread::sleep(Duration::from_millis(50));
                }

                if !h_show.is_invalid() { let _ = UnhookWinEvent(h_show); }
                if !h_alert.is_invalid() { let _ = UnhookWinEvent(h_alert); }
                CoUninitialize();
            })
            .ok();

        Self { stop, paused, shared, handle }
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Relaxed);
    }

    pub fn pop_latest(&self) -> Option<IslandNotification> {
        let mut q = self.shared.queue.lock().ok()?;
        let mut latest = None;
        while let Some(item) = q.pop_front() {
            latest = Some(item);
        }
        latest
    }
}

impl Drop for NotificationListener {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
        if let Ok(mut slot) = HOOK_STATE.lock() {
            *slot = None;
        }
    }
}

unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    if id_object != 0 || hwnd.0.is_null() {
        return;
    }
    if let Some(item) = inspect_win_event(event, hwnd) {
        push_deduped(item);
    }
}

fn push_deduped(item: IslandNotification) {
    let Ok(slot) = HOOK_STATE.lock() else { return };
    let Some(shared) = slot.as_ref() else { return };
    let dedup_key = format!(
        "{}:{}:{}",
        item.app_name,
        item.sender.as_deref().unwrap_or(""),
        item.content.as_deref().unwrap_or("")
    );
    if let Ok(mut last) = shared.last_dedup.lock() {
        if last.0 == dedup_key && last.1.elapsed() < Duration::from_millis(2500) {
            return;
        }
        *last = (dedup_key, Instant::now());
    }
    if let Ok(mut q) = shared.queue.lock() {
        if q.len() >= 8 {
            q.pop_front();
        }
        q.push_back(item);
    }
    unsafe {
        let _ = PostMessageW(
            HWND(shared.notify_hwnd as *mut _),
            shared.notify_msg,
            WPARAM(0),
            LPARAM(0),
        );
    }
}
