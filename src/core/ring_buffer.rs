// 零堆分配定长泛型环形缓冲区
// 用于记录最近 30 秒 CPU/GPU/NET 历史样本，复用于折线图与趋势曲线绘制。

#[derive(Clone, Copy)]
pub struct RingBuffer<T: Copy + Default, const N: usize> {
    data: [T; N],
    head: usize,
    len: usize,
}

impl<T: Copy + Default, const N: usize> Default for RingBuffer<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Copy + Default, const N: usize> RingBuffer<T, N> {
    /// 创建空环形缓冲区
    pub fn new() -> Self {
        Self {
            data: [T::default(); N],
            head: 0,
            len: 0,
        }
    }

    /// 推入最新采样点（满时自动覆盖最旧元素）
    pub fn push(&mut self, value: T) {
        if N == 0 {
            return;
        }
        self.data[self.head] = value;
        self.head = (self.head + 1) % N;
        if self.len < N {
            self.len += 1;
        }
    }

    /// 当前有效采样数量
    pub fn len(&self) -> usize {
        self.len
    }

    /// 是否为空
    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 按时间从旧到新读取第 idx 个元素
    pub fn get(&self, idx: usize) -> Option<T> {
        if idx >= self.len || N == 0 {
            return None;
        }
        let start = if self.len < N { 0 } else { self.head };
        Some(self.data[(start + idx) % N])
    }

    /// 返回最新推入的元素
    #[allow(dead_code)]
    pub fn latest(&self) -> Option<T> {
        if self.len == 0 || N == 0 {
            return None;
        }
        let idx = (self.head + N - 1) % N;
        Some(self.data[idx])
    }

    /// 顺序遍历所有元素（从旧到新，零堆分配）
    pub fn iter(&self) -> RingIter<'_, T, N> {
        RingIter { buf: self, pos: 0 }
    }
}

pub struct RingIter<'a, T: Copy + Default, const N: usize> {
    buf: &'a RingBuffer<T, N>,
    pos: usize,
}

impl<'a, T: Copy + Default, const N: usize> Iterator for RingIter<'a, T, N> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        let item = self.buf.get(self.pos)?;
        self.pos += 1;
        Some(item)
    }
}

#[cfg(test)]
mod tests {
    use super::RingBuffer;

    #[test]
    fn test_ring_buffer_wrap_order() {
        let mut rb = RingBuffer::<u8, 4>::new();
        assert!(rb.is_empty());
        rb.push(10);
        rb.push(20);
        assert_eq!(rb.iter().collect::<Vec<_>>(), vec![10, 20]);
        rb.push(30);
        rb.push(40);
        rb.push(50);
        assert_eq!(rb.len(), 4);
        assert_eq!(rb.latest(), Some(50));
        assert_eq!(rb.iter().collect::<Vec<_>>(), vec![20, 30, 40, 50]);
    }
}
