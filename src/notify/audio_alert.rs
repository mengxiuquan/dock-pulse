// 通知通道 2：WASAPI Per-Process 音频会话提示音上升沿侦测（纯公开 COM 接口，零注入免提权）
// 缓存 PID -> IM 进程名，零重复 OpenProcess 调用，稳态 CPU 占用极低。

use std::collections::HashMap;
use std::time::{Duration, Instant};
use windows::core::Interface;
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{
    eConsole, eRender, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
    MMDeviceEnumerator,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

use super::toast_uia::{find_im_main_window, try_read_wechat_unread_summary};
use super::{match_im_process, read_proc_basename_lower, IslandNotification, NotifyKind};

struct SessionTrack {
    was_silent: bool,
    silent_since: Instant,
    last_alert: Instant,
}

pub struct ImAudioAlertDetector {
    mgr: Option<IAudioSessionManager2>,
    last_reinit: Instant,
    pid_cache: HashMap<u32, Option<String>>,
    tracks: HashMap<String, SessionTrack>,
}

impl ImAudioAlertDetector {
    pub fn new() -> Self {
        Self {
            mgr: create_session_manager(),
            last_reinit: Instant::now(),
            pid_cache: HashMap::new(),
            tracks: HashMap::new(),
        }
    }

    /// 扫描当前活跃音频会话；若 IM 进程出现提示音上升沿脉冲，返回 (NotifyKind, 应用名)
    pub fn poll(&mut self) -> Option<(NotifyKind, &'static str)> {
        if self.mgr.is_none() {
            if self.last_reinit.elapsed() >= Duration::from_secs(5) {
                self.mgr = create_session_manager();
                self.last_reinit = Instant::now();
            }
            return None;
        }

        let Some(ref mgr) = self.mgr else {
            return None;
        };

        let enumerator = match unsafe { mgr.GetSessionEnumerator() } {
            Ok(e) => e,
            Err(_) => {
                self.mgr = None;
                self.last_reinit = Instant::now();
                return None;
            }
        };

        if self.pid_cache.len() > 128 {
            self.pid_cache.clear();
        }

        let count = unsafe { enumerator.GetCount().unwrap_or(0) };
        let mut peaks_by_proc: HashMap<String, f32> = HashMap::new();

        for i in 0..count {
            let Ok(ctrl) = (unsafe { enumerator.GetSession(i) }) else {
                continue;
            };
            let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let Ok(pid) = (unsafe { ctrl2.GetProcessId() }) else {
                continue;
            };
            if pid == 0 {
                continue;
            }
            let cached = self.pid_cache.entry(pid).or_insert_with(|| {
                let name = read_proc_basename_lower(pid);
                if match_im_process(&name).is_some() { Some(name) } else { None }
            });
            let Some(proc_name) = cached.clone() else {
                continue;
            };
            let Ok(meter) = ctrl.cast::<IAudioMeterInformation>() else {
                continue;
            };
            let peak = unsafe { meter.GetPeakValue().unwrap_or(0.0) };
            let entry = peaks_by_proc.entry(proc_name).or_insert(0.0);
            if peak > *entry {
                *entry = peak;
            }
        }

        let now = Instant::now();
        let mut fired: Option<(NotifyKind, &'static str)> = None;

        for (proc_name, peak) in peaks_by_proc {
            let track = self.tracks.entry(proc_name.clone()).or_insert_with(|| SessionTrack {
                was_silent: true,
                silent_since: now - Duration::from_secs(2),
                last_alert: now - Duration::from_secs(10),
            });

            if peak < 0.002 {
                if !track.was_silent {
                    track.was_silent = true;
                    track.silent_since = now;
                }
            } else if peak > 0.012 {
                let was_quiet_enough = track.was_silent && now.duration_since(track.silent_since) >= Duration::from_millis(350);
                if was_quiet_enough && now.duration_since(track.last_alert) >= Duration::from_secs(3) {
                    track.last_alert = now;
                    if fired.is_none() {
                        fired = match_im_process(&proc_name);
                    }
                }
                track.was_silent = false;
            }
        }

        fired
    }
}

/// 包装提示音触发事件为通知（若支持只读 UIA 摘要则自动附带发件人与内容）
pub fn build_audio_notification(kind: NotifyKind, app_name: &'static str) -> IslandNotification {
    let target = find_im_main_window(kind);
    if kind == NotifyKind::WeChat {
        if let Some(hwnd) = target {
            if let Some((sender, content)) = unsafe { try_read_wechat_unread_summary(hwnd) } {
                return IslandNotification::detailed(kind, app_name, Some(sender), content, Some(hwnd));
            }
        }
    }
    IslandNotification::generic(kind, app_name, target)
}

fn create_session_manager() -> Option<IAudioSessionManager2> {
    unsafe {
        let en: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let dev = en.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
        dev.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None).ok()
    }
}
