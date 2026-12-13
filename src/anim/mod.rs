// ProMotion 自适应三态帧率动画调度器
// 核心节能与丝滑双铁律：
// - Idle：完全 KillTimer（0% CPU）
// - Audio30：纯音频声波采用 33ms（30fps，肉眼平滑且功耗减半）
// - Morph60：展开/收缩弹簧形变立刻提速至 10ms（规避 Windows 15.6ms 计时器量化至 31ms，稳定满帧 ~60fps）

pub mod spring;

use std::time::Instant;

/// 目标渲染步频三态
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimPace {
    Idle,
    Audio30,
    Morph60,
}

impl AnimPace {
    /// 返回对应 Win32 SetTimer 间隔（毫秒）；Idle 返回 None
    #[inline]
    pub fn timer_ms(self) -> Option<u32> {
        match self {
            Self::Idle => None,
            Self::Audio30 => Some(33),
            Self::Morph60 => Some(10),
        }
    }
}

/// 自适应三态帧调度器
pub struct FrameScheduler {
    last_tick: Instant,
    pace: AnimPace,
}

impl Default for FrameScheduler {
    fn default() -> Self {
        Self::new()
    }
}

impl FrameScheduler {
    pub fn new() -> Self {
        Self {
            last_tick: Instant::now(),
            pace: AnimPace::Idle,
        }
    }

    /// 推进一帧并返回安全钳制的帧时间增量 dt（秒）
    pub fn step_dt(&mut self) -> f32 {
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f32();
        self.last_tick = now;
        dt.clamp(0.001, 0.04)
    }

    /// 重置时间戳（从休眠态唤醒时调用，避免首帧产生巨大 dt 跳变）
    pub fn wake(&mut self) {
        self.last_tick = Instant::now();
    }

    /// 同步目标步频；仅当步频发生实际切换时返回 Some(新步频) 以更新 Win32 计时器
    pub fn sync_pace(&mut self, next: AnimPace) -> Option<AnimPace> {
        if next != self.pace {
            let was_idle = self.pace == AnimPace::Idle;
            self.pace = next;
            if was_idle && next != AnimPace::Idle {
                self.wake();
            }
            Some(next)
        } else {
            None
        }
    }

    #[allow(dead_code)]
    pub fn pace(&self) -> AnimPace {
        self.pace
    }
}
