// 后台单线程传感器采集调度器
// 使用 Condvar::wait_timeout 实现 1Hz 精确节拍、锁屏/息屏立即挂起以及进程退出瞬间唤醒终止。

use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

use super::snapshot::MetricsSnapshot;
use super::SensorHub;

struct WorkerControl {
    paused: bool,
    stop: bool,
    interval_ms: u64,
}

pub struct SensorWorker {
    ctrl: Arc<(Mutex<WorkerControl>, Condvar)>,
    snapshot: Arc<RwLock<MetricsSnapshot>>,
    handle: Option<JoinHandle<()>>,
}

impl SensorWorker {
    /// 启动后台采集线程（完成后向主窗口发送 notify_msg）
    pub fn start(
        hwnd: HWND,
        notify_msg: u32,
        interval_ms: u64,
        snapshot: Arc<RwLock<MetricsSnapshot>>,
    ) -> Self {
        let ctrl = Arc::new((
            Mutex::new(WorkerControl {
                paused: false,
                stop: false,
                interval_ms: interval_ms.clamp(500, 10_000),
            }),
            Condvar::new(),
        ));
        let ctrl_bg = Arc::clone(&ctrl);
        let snap_bg = Arc::clone(&snapshot);
        let hwnd_raw = hwnd.0 as isize;

        let handle = thread::Builder::new()
            .name("dock-pulse-sensors".into())
            .spawn(move || {
                let mut hub = SensorHub::new();
                let mut local = MetricsSnapshot::default();
                let target_hwnd = HWND(hwnd_raw as *mut _);

                loop {
                    let (paused, stop, wait_ms) = {
                        let guard = ctrl_bg.0.lock().unwrap();
                        (guard.paused, guard.stop, guard.interval_ms)
                    };
                    if stop {
                        break;
                    }
                    if !paused {
                        hub.poll_all(&mut local);
                        if let Ok(mut w) = snap_bg.write() {
                            *w = local;
                        }
                        unsafe {
                            let _ = PostMessageW(target_hwnd, notify_msg, WPARAM(0), LPARAM(0));
                        }
                    }

                    let (lock, cv) = &*ctrl_bg;
                    let guard = lock.lock().unwrap();
                    if guard.stop {
                        break;
                    }
                    if guard.paused {
                        drop(cv.wait(guard).unwrap());
                    } else {
                        drop(cv.wait_timeout(guard, Duration::from_millis(wait_ms)).unwrap());
                    }
                }
            })
            .ok();

        Self { ctrl, snapshot, handle }
    }

    /// 锁屏或息屏时暂停采集，解锁或亮屏后立即恢复并触发一帧即时采样
    pub fn set_paused(&self, paused: bool) {
        let (lock, cv) = &*self.ctrl;
        if let Ok(mut g) = lock.lock() {
            if g.paused != paused {
                g.paused = paused;
                cv.notify_all();
            }
        }
    }

    /// 动态调整采集周期
    pub fn set_interval_ms(&self, ms: u64) {
        let (lock, cv) = &*self.ctrl;
        if let Ok(mut g) = lock.lock() {
            g.interval_ms = ms.clamp(500, 10_000);
            cv.notify_all();
        }
    }

    /// 获取最新只读快照副本
    pub fn read_snapshot(&self) -> MetricsSnapshot {
        self.snapshot.read().map(|g| *g).unwrap_or_default()
    }
}

impl Drop for SensorWorker {
    fn drop(&mut self) {
        let (lock, cv) = &*self.ctrl;
        if let Ok(mut g) = lock.lock() {
            g.stop = true;
            g.paused = false;
            cv.notify_all();
        }
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}
