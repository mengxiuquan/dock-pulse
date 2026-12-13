// 栈上零堆分配 UTF-16 文本格式化器
// 用于 1Hz/60fps 渲染热路径，彻底避免 format!() 堆分配与 String->Vec<u16> 转换。

#[derive(Clone, Copy)]
pub struct StackUtf16<const N: usize> {
    buf: [u16; N],
    len: usize,
}

impl<const N: usize> Default for StackUtf16<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> StackUtf16<N> {
    /// 创建空的栈缓冲
    pub const fn new() -> Self {
        Self { buf: [0; N], len: 0 }
    }

    /// 重置长度（复用已有栈内存）
    pub fn clear(&mut self) {
        self.len = 0;
    }

    /// 返回当前有效 UTF-16 切片，可直接传入 DirectWrite
    pub fn as_slice(&self) -> &[u16] {
        &self.buf[..self.len]
    }

    /// 返回当前字符长度
    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        self.len
    }

    /// 是否为空
    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 追加单个 UTF-16 码元（缓冲区满时安全忽略，绝不 panic）
    pub fn push_u16(&mut self, code: u16) {
        if self.len < N {
            self.buf[self.len] = code;
            self.len += 1;
        }
    }

    /// 追加 UTF-8 字符串（按 UTF-16 编码写入栈缓冲）
    pub fn push_str(&mut self, s: &str) {
        for code in s.encode_utf16() {
            if self.len >= N {
                break;
            }
            self.buf[self.len] = code;
            self.len += 1;
        }
    }

    /// 追加无符号整数
    pub fn push_u32(&mut self, mut val: u32) {
        let mut digits = [0u16; 10];
        let mut count = 0usize;
        if val == 0 {
            self.push_u16(b'0' as u16);
            return;
        }
        while val > 0 {
            digits[count] = (b'0' as u16) + (val % 10) as u16;
            val /= 10;
            count += 1;
        }
        while count > 0 {
            count -= 1;
            self.push_u16(digits[count]);
        }
    }

    /// 追加保留一位小数的非负浮点数（例如 14.2）
    pub fn push_f32_1(&mut self, val: f32) {
        let clamped = if val.is_finite() && val > 0.0 { val } else { 0.0 };
        let scaled = (clamped * 10.0 + 0.5) as u32;
        self.push_u32(scaled / 10);
        self.push_u16(b'.' as u16);
        self.push_u16((b'0' as u16) + (scaled % 10) as u16);
    }

    /// 格式化摄氏温度（如 "52°" 或无数据时 "--°"）
    pub fn push_temp_c(&mut self, temp: Option<f32>) {
        match temp {
            Some(t) if t.is_finite() => {
                let rounded = t.clamp(0.0, 199.0).round() as u32;
                self.push_u32(rounded);
                self.push_u16(0x00B0); // '°'
            }
            _ => {
                self.push_str("--");
                self.push_u16(0x00B0);
            }
        }
    }

    /// 格式化百分比整数（如 "48%"）
    pub fn push_pct(&mut self, pct: f32) {
        let clamped = if pct.is_finite() { pct.clamp(0.0, 100.0).round() as u32 } else { 0 };
        self.push_u32(clamped);
        self.push_u16(b'%' as u16);
    }

    /// 格式化内存容量（如 "14.2G"）
    pub fn push_gb(&mut self, gb: f32) {
        self.push_f32_1(gb);
        self.push_u16(b'G' as u16);
    }

    /// 格式化紧凑传输速率（输入 KB/s，自动切换 K / M / G，如 "420K" / "4.2M"）
    pub fn push_rate_compact(&mut self, kbps: f32) {
        let v = if kbps.is_finite() && kbps > 0.0 { kbps } else { 0.0 };
        if v >= 1024.0 * 1024.0 {
            self.push_f32_1(v / (1024.0 * 1024.0));
            self.push_u16(b'G' as u16);
        } else if v >= 1024.0 {
            let mb = v / 1024.0;
            if mb >= 100.0 {
                self.push_u32(mb.round() as u32);
            } else {
                self.push_f32_1(mb);
            }
            self.push_u16(b'M' as u16);
        } else {
            self.push_u32(v.round() as u32);
            self.push_u16(b'K' as u16);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::StackUtf16;

    fn to_string<const N: usize>(s: &StackUtf16<N>) -> String {
        String::from_utf16_lossy(s.as_slice())
    }

    #[test]
    fn test_temp_and_pct_formatting() {
        let mut t = StackUtf16::<16>::new();
        t.push_temp_c(Some(52.4));
        assert_eq!(to_string(&t), "52°");

        t.clear();
        t.push_temp_c(None);
        assert_eq!(to_string(&t), "--°");

        t.clear();
        t.push_pct(99.6);
        assert_eq!(to_string(&t), "100%");
    }

    #[test]
    fn test_rate_and_truncation_safety() {
        let mut r = StackUtf16::<16>::new();
        r.push_rate_compact(420.0);
        assert_eq!(to_string(&r), "420K");

        r.clear();
        r.push_rate_compact(4.2 * 1024.0);
        assert_eq!(to_string(&r), "4.2M");

        r.clear();
        r.push_rate_compact(142.0 * 1024.0);
        assert_eq!(to_string(&r), "142M");

        // 缓冲区极小时安全截断，不发生 panic
        let mut tiny = StackUtf16::<3>::new();
        tiny.push_str("123456");
        assert_eq!(to_string(&tiny), "123");
    }
}
