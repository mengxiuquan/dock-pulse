// ProMotion 自适应帧率动画调度器
// 核心节能铁律：仅在存在活跃物理动效或实时音乐声波时以 60fps 推进，一旦静止立即停帧归 0% CPU。

pub mod spring;

use std::time::Instant;

/// 自适应帧调度器
pub struct FrameScheduler {
    last_tick: Instant,
    high_fps_active: bool,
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
            high_fps_active: false,
        }
    }

    /// 推进一帧并返回安全钳制的帧时间增量 dt（秒）
    pub fn step_dt(&mut self) -> f32 {
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f32();
        self.last_tick = now;
        dt.clamp(0.001, 0.05)
    }

    /// 重置时间戳（从休眠态唤醒时调用，避免首帧产生巨大 dt 跳变）
    pub fn wake(&mut self) {
        self.last_tick = Instant::now();
    }

    /// 根据当前各组件是否需要连续帧，返回高帧率状态是否发生切换（用于启停 Win32 16ms 计时器）
    pub fn sync_demand(&mut self, any_anim_active: bool) -> Option<bool> {
        if any_anim_active != self.high_fps_active {
            self.high_fps_active = any_anim_active;
            if any_anim_active {
                self.wake();
            }
            Some(any_anim_active)
        } else {
            None
        }
    }

    #[allow(dead_code)]
    pub fn is_high_fps(&self) -> bool {
        self.high_fps_active
    }
}
