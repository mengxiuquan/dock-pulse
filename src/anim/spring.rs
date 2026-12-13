// 临界/轻度阻尼物理弹簧与 cubic-bezier(0.22, 1, 0.36, 1) 苹果级缓动函数
// 用于灵动岛弹性展开、底部 Dock 图标微弹升、Tab 滑块追踪与数值平滑过渡。

/// 一维阻尼弹簧（支持随时修改目标值无缝衔接，无生硬回弹抖动）
#[derive(Clone, Copy, Debug)]
pub struct Spring1D {
    pub value: f32,
    pub velocity: f32,
    pub target: f32,
    pub stiffness: f32,
    pub damping: f32,
}

impl Spring1D {
    /// 创建标准 Apple 风格高顺滑阻尼弹簧（无冗余过冲）
    #[allow(dead_code)]
    pub const fn smooth(initial: f32) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            target: initial,
            stiffness: 260.0,
            damping: 29.0,
        }
    }

    /// 创建利落丝滑的灵动岛变形弹簧（临界微阻尼，约 280ms 干脆到位，告别冗长拖尾）
    pub const fn island(initial: f32) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            target: initial,
            stiffness: 380.0,
            damping: 36.0,
        }
    }

    /// 更新目标位置
    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// 立即吸附到目标值（首次初始化时用）
    #[allow(dead_code)]
    pub fn snap(&mut self, val: f32) {
        self.value = val;
        self.target = val;
        self.velocity = 0.0;
    }

    /// 推进物理积分，返回是否仍在运动中
    pub fn update(&mut self, dt: f32) -> bool {
        if !self.is_active() {
            self.value = self.target;
            self.velocity = 0.0;
            return false;
        }
        let displacement = self.value - self.target;
        let force = -self.stiffness * displacement - self.damping * self.velocity;
        self.velocity += force * dt;
        self.value += self.velocity * dt;

        if !self.is_active() {
            self.value = self.target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }

    /// 判断弹簧是否尚未收敛（收敛阈值 0.35 DIP / 0.8 速度，避免末尾亚像素无效空转）
    pub fn is_active(&self) -> bool {
        (self.value - self.target).abs() > 0.35 || self.velocity.abs() > 0.8
    }
}

/// 精确近似 /unslop 标准缓动曲线 cubic-bezier(0.22, 1, 0.36, 1)
#[allow(dead_code)]
pub fn ease_out_quint_like(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    1.0 - (1.0 - x).powi(4)
}

#[cfg(test)]
mod tests {
    use super::Spring1D;

    #[test]
    fn test_spring_converges_and_sleeps() {
        let mut s = Spring1D::island(248.0);
        s.set_target(356.0);
        let mut active = true;
        for _ in 0..180 {
            active = s.update(1.0 / 60.0);
            if !active {
                break;
            }
        }
        assert!(!active, "弹簧应在 3 秒内平稳收敛停帧");
        assert!((s.value - 356.0).abs() < 0.01);
    }
}
