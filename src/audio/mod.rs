// 桌面音乐动态声波与媒体控制层（WASAPI Loopback + SMTC）

pub mod smtc;
pub mod spectrum;
pub mod wasapi;

/// 频谱柱数量（16 频段兼顾细腻律动感与极低计算开销）
pub const BAND_COUNT: usize = 16;

/// 全栈定长实时音频与媒体状态快照（零堆分配）
#[derive(Clone, Copy)]
pub struct AudioSnapshot {
    /// 16 个对数频段平滑能量（0.0..=1.0）
    pub bands: [f32; BAND_COUNT],
    /// 16 个频段重力落峰标（Peak-Hold，0.0..=1.0）
    pub peaks: [f32; BAND_COUNT],
    /// 低频鼓点能量（用于壁纸微光柔和呼应）
    pub bass_energy: f32,
    /// 当前是否检测到桌面音频输出（静音 > 1.5s 后自动置 false 以休眠停帧）
    pub is_audible: bool,
    /// 系统媒体播放状态（来自 SMTC）
    pub media_playing: bool,
    /// 当前播放曲名（UTF-16 栈缓冲，零堆分配）
    pub title_utf16: [u16; 64],
    pub title_len: usize,
    /// 连续动画相位（用于丝带声波柔滑流动）
    pub phase: f32,
}

impl Default for AudioSnapshot {
    fn default() -> Self {
        Self {
            bands: [0.0; BAND_COUNT],
            peaks: [0.0; BAND_COUNT],
            bass_energy: 0.0,
            is_audible: false,
            media_playing: false,
            title_utf16: [0; 64],
            title_len: 0,
            phase: 0.0,
        }
    }
}

impl AudioSnapshot {
    pub fn set_title(&mut self, title: &str) {
        self.title_len = 0;
        for u in title.encode_utf16() {
            if self.title_len >= self.title_utf16.len() {
                break;
            }
            self.title_utf16[self.title_len] = u;
            self.title_len += 1;
        }
    }

    pub fn title_slice(&self) -> &[u16] {
        &self.title_utf16[..self.title_len]
    }
}
