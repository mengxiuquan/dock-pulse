// 零堆分配 16 频段对数音频频谱分析器（Goertzel 算法 + 阻尼平滑 + 静音自动休眠）
// 省去第三方 FFT 库，CPU 开销极低，专为桌面高质感声波律动调校。

use std::f32::consts::TAU;

use super::BAND_COUNT;

/// 16 个音乐听感对数中心频率（Hz）：覆盖深低音鼓点至清亮泛音
const BAND_FREQS_HZ: [f32; BAND_COUNT] = [
    65.0, 95.0, 140.0, 200.0, 290.0, 420.0, 600.0, 860.0,
    1220.0, 1750.0, 2500.0, 3500.0, 4900.0, 6800.0, 9200.0, 12200.0,
];

/// 连续静音判定时长（秒），超过此阈值自动进入休眠态释放 60fps 渲染
const SILENCE_SLEEP_SECS: f32 = 1.5;
const SILENCE_RMS_THRESHOLD: f32 = 0.0012;

pub struct SpectrumAnalyzer {
    sample_rate: f32,
    coeffs: [f32; BAND_COUNT],
    pub bands: [f32; BAND_COUNT],
    pub peaks: [f32; BAND_COUNT],
    pub bass_energy: f32,
    pub is_audible: bool,
    silence_elapsed: f32,
    auto_gain: f32,
}

impl SpectrumAnalyzer {
    pub fn new(sample_rate: u32) -> Self {
        let sr = (sample_rate.max(8000)) as f32;
        let mut coeffs = [0.0f32; BAND_COUNT];
        for i in 0..BAND_COUNT {
            let omega = TAU * BAND_FREQS_HZ[i].min(sr * 0.45) / sr;
            coeffs[i] = 2.0 * omega.cos();
        }
        Self {
            sample_rate: sr,
            coeffs,
            bands: [0.0; BAND_COUNT],
            peaks: [0.0; BAND_COUNT],
            bass_energy: 0.0,
            is_audible: false,
            silence_elapsed: SILENCE_SLEEP_SECS,
            auto_gain: 0.25,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: u32) {
        let sr = (sample_rate.max(8000)) as f32;
        if (sr - self.sample_rate).abs() > 1.0 {
            *self = Self::new(sample_rate);
        }
    }

    /// 喂入一段单声道 PCM 浮点样本并推进 dt 秒阻尼状态
    pub fn process_mono(&mut self, samples: &[f32], dt: f32) {
        // 计算当前帧 RMS 能量用于静音休眠状态机
        let rms = if samples.is_empty() {
            0.0
        } else {
            let sum_sq: f32 = samples.iter().map(|&x| x * x).sum();
            (sum_sq / samples.len() as f32).sqrt()
        };

        if rms > SILENCE_RMS_THRESHOLD {
            self.silence_elapsed = 0.0;
            self.is_audible = true;
        } else {
            self.silence_elapsed += dt;
            if self.silence_elapsed >= SILENCE_SLEEP_SECS {
                self.is_audible = false;
            }
        }

        // 无有效样本或已休眠时，令柱体柔滑归零
        let mut raw = [0.0f32; BAND_COUNT];
        if !samples.is_empty() && rms > SILENCE_RMS_THRESHOLD {
            let window_len = samples.len().min(256);
            let slice = &samples[samples.len() - window_len..];
            let inv_n = 1.0 / (window_len as f32);
            let mut frame_max = 0.001f32;

            for b in 0..BAND_COUNT {
                let c = self.coeffs[b];
                let mut s1 = 0.0f32;
                let mut s2 = 0.0f32;
                for (k, &x) in slice.iter().enumerate() {
                    // Hann 窗削减频谱泄漏
                    let win = 0.5 - 0.5 * (TAU * k as f32 / window_len as f32).cos();
                    let s0 = x * win + c * s1 - s2;
                    s2 = s1;
                    s1 = s0;
                }
                let power = (s1 * s1 + s2 * s2 - c * s1 * s2).max(0.0);
                // 适度高频补偿（音乐高频能量天然弱于低频）
                let tilt = 1.0 + (b as f32) * 0.14;
                let mag = power.sqrt() * inv_n * tilt;
                raw[b] = mag;
                if mag > frame_max {
                    frame_max = mag;
                }
            }

            // 温和自动增益（快升慢降），保证轻柔纯音乐和澎湃交响都美观饱满
            if frame_max > self.auto_gain {
                self.auto_gain = self.auto_gain * 0.8 + frame_max * 0.2;
            } else {
                self.auto_gain = (self.auto_gain * 0.992).max(0.06);
            }
            for v in &mut raw {
                *v = (*v / self.auto_gain).powf(0.75).clamp(0.0, 1.0);
            }
        }

        // 快攻慢衰阻尼平滑 + 重力落峰（Peak-Hold）
        let attack = (1.0 - (-24.0 * dt).exp()).clamp(0.0, 1.0);
        let decay = (1.0 - (-7.5 * dt).exp()).clamp(0.0, 1.0);
        let peak_fall = 0.65 * dt;

        for i in 0..BAND_COUNT {
            let target = raw[i];
            let k = if target > self.bands[i] { attack } else { decay };
            self.bands[i] += (target - self.bands[i]) * k;
            if self.bands[i] < 0.004 {
                self.bands[i] = 0.0;
            }
            if self.bands[i] >= self.peaks[i] {
                self.peaks[i] = self.bands[i];
            } else {
                self.peaks[i] = (self.peaks[i] - peak_fall).max(self.bands[i]);
            }
        }

        // 汇总前 4 个低频段作为鼓点氛围能量
        self.bass_energy = (self.bands[0] + self.bands[1] + self.bands[2] + self.bands[3]) * 0.25;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_silence_auto_sleep_and_wake() {
        let mut an = SpectrumAnalyzer::new(48_000);
        assert!(!an.is_audible);

        // 注入 440Hz 正弦波应立即唤醒并检出显著能量
        let tone: Vec<f32> = (0..256)
            .map(|i| 0.35 * (TAU * 440.0 * i as f32 / 48_000.0).sin())
            .collect();
        an.process_mono(&tone, 0.02);
        assert!(an.is_audible);
        assert!(an.bands[5] > 0.2, "440Hz 附近频段应检出清晰能量");

        // 持续静音超过 1.5s 后自动进入休眠状态
        let zeros = [0.0f32; 256];
        for _ in 0..90 {
            an.process_mono(&zeros, 0.02);
        }
        assert!(!an.is_audible, "静音超过 1.5 秒应自动休眠");
    }
}
