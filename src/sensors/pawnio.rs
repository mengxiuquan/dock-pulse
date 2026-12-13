// 可选 PawnIO 签名驱动客户端（替代已被 Defender 拉黑的 WinRing0）
// 仅在目标系统自行安装了官方 PawnIO 驱动服务时激活；未安装或无权限时静默跳过，绝不捆绑驱动。

use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_GENERIC_READ, FILE_GENERIC_WRITE,
    FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::IO::DeviceIoControl;

use super::snapshot::{MetricsSnapshot, SourceMask};
use super::SensorProvider;

// PawnIO 标准 MSR 读取控制码与 Intel 温度寄存器地址
const IOCTL_PAWNIO_EXECUTE: u32 = 0x0022_2004;
const IA32_THERM_STATUS: u32 = 0x19C;
const MSR_TEMPERATURE_TARGET: u32 = 0x1A2;

struct PawnHandle(HANDLE);

unsafe impl Send for PawnHandle {}

impl Drop for PawnHandle {
    fn drop(&mut self) {
        unsafe { let _ = CloseHandle(self.0); }
    }
}

pub struct PawnIoProvider {
    handle: Option<PawnHandle>,
    tj_max_c: f32,
}

impl PawnIoProvider {
    /// 探测系统是否安装了 \\.\PawnIO 驱动（不强制要求，无则静默返回禁用态）
    pub fn try_init() -> Self {
        let path: Vec<u16> = "\\\\.\\PawnIO\0".encode_utf16().collect();
        let handle = unsafe {
            CreateFileW(
                PCWSTR(path.as_ptr()),
                (FILE_GENERIC_READ | FILE_GENERIC_WRITE).0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_FLAGS_AND_ATTRIBUTES(0),
                None,
            )
            .ok()
            .filter(|&h| h != INVALID_HANDLE_VALUE)
            .map(PawnHandle)
        };
        let mut p = Self { handle, tj_max_c: 100.0 };
        if let Some(raw_target) = p.read_msr(MSR_TEMPERATURE_TARGET) {
            let tj = ((raw_target >> 16) & 0xFF) as f32;
            if (70.0..=115.0).contains(&tj) {
                p.tj_max_c = tj;
            }
        }
        p
    }

    fn read_msr(&self, msr: u32) -> Option<u64> {
        let h = self.handle.as_ref()?.0;
        let in_buf = [msr as u64];
        let mut out_buf = [0u64; 2];
        let mut returned = 0u32;
        let ok = unsafe {
            DeviceIoControl(
                h,
                IOCTL_PAWNIO_EXECUTE,
                Some(in_buf.as_ptr() as *const _),
                std::mem::size_of_val(&in_buf) as u32,
                Some(out_buf.as_mut_ptr() as *mut _),
                std::mem::size_of_val(&out_buf) as u32,
                Some(&mut returned),
                None,
            )
            .is_ok()
        };
        if ok && returned >= 8 { Some(out_buf[0]) } else { None }
    }
}

impl SensorProvider for PawnIoProvider {
    fn poll(&mut self, out: &mut MetricsSnapshot) {
        let Some(status) = self.read_msr(IA32_THERM_STATUS) else {
            return;
        };
        // Bit 31 表示温度读数有效，Bits 22:16 为距离 TjMax 的温差
        if (status & (1 << 31)) == 0 {
            return;
        }
        let delta = ((status >> 16) & 0x7F) as f32;
        let temp = self.tj_max_c - delta;
        if (10.0..=125.0).contains(&temp) {
            out.cpu_temp_c = Some(temp);
            out.sources.set(SourceMask::PAWNIO);
        }
    }
}
