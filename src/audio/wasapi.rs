// Windows 原生 WASAPI Loopback 桌面系统声音环回捕获线程
// 免管理员权限、零驱动，默认输出设备切换或断开时自动静默重连。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows::Win32::Media::Audio::{
    eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator, MMDeviceEnumerator,
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK,
    WAVEFORMATEX,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_MULTITHREADED,
};

use super::smtc;
use super::spectrum::SpectrumAnalyzer;
use super::AudioSnapshot;

pub struct AudioCaptureWorker {
    stop: Arc<AtomicBool>,
    enabled: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    snapshot: Arc<RwLock<AudioSnapshot>>,
    pending_cover: Arc<RwLock<Option<Vec<u8>>>>,
    handle: Option<JoinHandle<()>>,
}

impl AudioCaptureWorker {
    pub fn start(enabled_initial: bool, snapshot: Arc<RwLock<AudioSnapshot>>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let enabled = Arc::new(AtomicBool::new(enabled_initial));
        let paused = Arc::new(AtomicBool::new(false));
        let pending_cover = Arc::new(RwLock::new(None));

        let stop_bg = Arc::clone(&stop);
        let en_bg = Arc::clone(&enabled);
        let pause_bg = Arc::clone(&paused);
        let snap_bg = Arc::clone(&snapshot);
        let cover_bg = Arc::clone(&pending_cover);

        let handle = thread::Builder::new()
            .name("dock-pulse-audio".into())
            .spawn(move || unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                run_capture_loop(stop_bg, en_bg, pause_bg, snap_bg, cover_bg);
                CoUninitialize();
            })
            .ok();

        Self { stop, enabled, paused, snapshot, pending_cover, handle }
    }

    /// 取出新切歌时拉取到的真实专辑封面字节（无新封面返回 None）
    pub fn take_new_cover(&self) -> Option<Vec<u8>> {
        self.pending_cover.write().ok()?.take()
    }

    pub fn set_enabled(&self, en: bool) {
        self.enabled.store(en, Ordering::Relaxed);
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Relaxed);
    }

    pub fn read_snapshot(&self) -> AudioSnapshot {
        self.snapshot.read().map(|g| *g).unwrap_or_default()
    }
}

impl Drop for AudioCaptureWorker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

unsafe fn run_capture_loop(
    stop: Arc<AtomicBool>,
    enabled: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    snapshot: Arc<RwLock<AudioSnapshot>>,
    pending_cover: Arc<RwLock<Option<Vec<u8>>>>,
) {
    let mut analyzer = SpectrumAnalyzer::new(48_000);
    let mut mono_buf = Vec::<f32>::with_capacity(2048);
    let mut last_smtc = Instant::now() - Duration::from_secs(5);
    let mut cached_title = String::new();
    let mut cached_playing = false;

    while !stop.load(Ordering::Relaxed) {
        if !enabled.load(Ordering::Relaxed) || paused.load(Ordering::Relaxed) {
            if let Ok(mut w) = snapshot.write() {
                w.is_audible = false;
            }
            thread::sleep(Duration::from_millis(250));
            continue;
        }

        let Some((client, capture, channels, sample_rate, is_float)) = init_loopback_client() else {
            thread::sleep(Duration::from_secs(2));
            continue;
        };
        analyzer.set_sample_rate(sample_rate);
        let mut last_tick = Instant::now();

        while !stop.load(Ordering::Relaxed)
            && enabled.load(Ordering::Relaxed)
            && !paused.load(Ordering::Relaxed)
        {
            thread::sleep(Duration::from_millis(20));
            let now = Instant::now();
            let dt = now.duration_since(last_tick).as_secs_f32().clamp(0.005, 0.1);
            last_tick = now;

            mono_buf.clear();
            let mut failed = false;
            loop {
                let Ok(packet_frames) = capture.GetNextPacketSize() else {
                    failed = true;
                    break;
                };
                if packet_frames == 0 {
                    break;
                }
                let mut data_ptr = std::ptr::null_mut();
                let mut frames = 0u32;
                let mut flags = 0u32;
                if capture
                    .GetBuffer(&mut data_ptr, &mut frames, &mut flags, None, None)
                    .is_err()
                {
                    failed = true;
                    break;
                }
                let silent = (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0;
                if !silent && !data_ptr.is_null() && frames > 0 && channels > 0 {
                    downmix_to_mono(data_ptr, frames as usize, channels, is_float, &mut mono_buf);
                }
                let _ = capture.ReleaseBuffer(frames);
            }
            if failed {
                break; // 音频设备切换或拔出，外层循环将自动重连新默认设备
            }

            analyzer.process_mono(&mono_buf, dt);

            // 每 1.5 秒轻量同步一次 SMTC 媒体曲名与新专辑封面
            if now.duration_since(last_smtc) >= Duration::from_millis(1500) {
                last_smtc = now;
                if let Some(info) = smtc::query_current_media(&cached_title) {
                    if let Some(bytes) = info.cover_bytes {
                        if let Ok(mut slot) = pending_cover.write() {
                            *slot = Some(bytes);
                        }
                    }
                    cached_title = info.title;
                    cached_playing = info.is_playing;
                } else {
                    cached_title.clear();
                    cached_playing = false;
                }
            }

            if let Ok(mut w) = snapshot.write() {
                w.bands = analyzer.bands;
                w.peaks = analyzer.peaks;
                w.bass_energy = analyzer.bass_energy;
                w.is_audible = analyzer.is_audible;
                w.media_playing = cached_playing || analyzer.is_audible;
                w.set_title(&cached_title);
                if analyzer.is_audible {
                    w.phase = (w.phase + dt * 2.8) % 628.3185;
                }
            }
        }

        let _ = client.Stop();
    }
}

unsafe fn init_loopback_client() -> Option<(IAudioClient, IAudioCaptureClient, usize, u32, bool)> {
    let enumerator: IMMDeviceEnumerator =
        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
    let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
    let client: IAudioClient = device.Activate(CLSCTX_ALL, None).ok()?;
    let fmt_ptr = client.GetMixFormat().ok()?;
    let fmt: WAVEFORMATEX = *fmt_ptr;
    let channels = fmt.nChannels as usize;
    let sample_rate = fmt.nSamplesPerSec;
    // WAVE_FORMAT_IEEE_FLOAT = 3, WAVE_FORMAT_EXTENSIBLE = 0xFFFE（通常 32-bit float）
    let is_float = fmt.wFormatTag == 3 || (fmt.wFormatTag == 0xFFFE && fmt.wBitsPerSample == 32);

    let init_res = client.Initialize(
        AUDCLNT_SHAREMODE_SHARED,
        AUDCLNT_STREAMFLAGS_LOOPBACK,
        1_000_000, // 100ms 缓冲
        0,
        fmt_ptr,
        None,
    );
    CoTaskMemFree(Some(fmt_ptr as *const _));
    init_res.ok()?;

    let capture: IAudioCaptureClient = client.GetService().ok()?;
    client.Start().ok()?;
    Some((client, capture, channels, sample_rate, is_float))
}

unsafe fn downmix_to_mono(
    ptr: *const u8,
    frames: usize,
    channels: usize,
    is_float: bool,
    out: &mut Vec<f32>,
) {
    let inv_ch = 1.0 / channels as f32;
    if is_float {
        let samples = std::slice::from_raw_parts(ptr as *const f32, frames * channels);
        for f in 0..frames {
            let mut sum = 0.0f32;
            for c in 0..channels {
                sum += samples[f * channels + c];
            }
            out.push(sum * inv_ch);
        }
    } else {
        let samples = std::slice::from_raw_parts(ptr as *const i16, frames * channels);
        for f in 0..frames {
            let mut sum = 0.0f32;
            for c in 0..channels {
                sum += samples[f * channels + c] as f32 / 32768.0;
            }
            out.push(sum * inv_ch);
        }
    }
}
