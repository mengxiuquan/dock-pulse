// 运行时动态加载系统自带 nvml.dll 读取 NVIDIA 显卡温度、占用率与功耗
// 无需管理员权限，无 NVIDIA 显卡的环境静默跳过。

use libloading::Library;
use std::ffi::c_void;

use super::snapshot::{MetricsSnapshot, SourceMask};
use super::SensorProvider;

const NVML_SUCCESS: i32 = 0;
const NVML_TEMPERATURE_GPU: u32 = 0;

#[repr(C)]
#[derive(Default)]
struct NvmlUtilization {
    gpu: u32,
    memory: u32,
}

type FnInitV2 = unsafe extern "C" fn() -> i32;
type FnShutdown = unsafe extern "C" fn() -> i32;
type FnDeviceGetHandleByIndexV2 = unsafe extern "C" fn(u32, *mut *mut c_void) -> i32;
type FnDeviceGetTemp = unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32;
type FnDeviceGetUtil = unsafe extern "C" fn(*mut c_void, *mut NvmlUtilization) -> i32;
type FnDeviceGetPower = unsafe extern "C" fn(*mut c_void, *mut u32) -> i32;

struct NvmlRuntime {
    _lib: Library,
    device: *mut c_void,
    get_temp: FnDeviceGetTemp,
    get_util: Option<FnDeviceGetUtil>,
    get_power: Option<FnDeviceGetPower>,
    shutdown: Option<FnShutdown>,
}

// SAFETY: NVML 句柄仅被后台单一传感器采集线程持有访问
unsafe impl Send for NvmlRuntime {}

impl Drop for NvmlRuntime {
    fn drop(&mut self) {
        if let Some(shutdown) = self.shutdown {
            unsafe { let _ = shutdown(); }
        }
    }
}

pub struct NvmlProvider {
    runtime: Option<NvmlRuntime>,
}

impl NvmlProvider {
    /// 尝试加载系统 nvml.dll（优先 System32，回退 NVIDIA NVSMI 目录）
    pub fn try_init() -> Self {
        let candidates = [
            r"C:\Windows\System32\nvml.dll",
            r"C:\Program Files\NVIDIA Corporation\NVSMI\nvml.dll",
            "nvml.dll",
        ];
        for path in candidates {
            if let Some(rt) = Self::load_from(path) {
                return Self { runtime: Some(rt) };
            }
        }
        Self { runtime: None }
    }

    fn load_from(path: &str) -> Option<NvmlRuntime> {
        unsafe {
            let lib = Library::new(path).ok()?;
            let init: FnInitV2 = *lib.get(b"nvmlInit_v2\0").ok()?;
            if init() != NVML_SUCCESS {
                return None;
            }
            let shutdown: Option<FnShutdown> = lib.get(b"nvmlShutdown\0").ok().map(|s| *s);
            let get_handle: FnDeviceGetHandleByIndexV2 =
                *lib.get(b"nvmlDeviceGetHandleByIndex_v2\0").ok()?;
            let mut dev: *mut c_void = std::ptr::null_mut();
            if get_handle(0, &mut dev) != NVML_SUCCESS || dev.is_null() {
                if let Some(sd) = shutdown { let _ = sd(); }
                return None;
            }
            let get_temp: FnDeviceGetTemp = *lib.get(b"nvmlDeviceGetTemperature\0").ok()?;
            let get_util: Option<FnDeviceGetUtil> =
                lib.get(b"nvmlDeviceGetUtilizationRates\0").ok().map(|s| *s);
            let get_power: Option<FnDeviceGetPower> =
                lib.get(b"nvmlDeviceGetPowerUsage\0").ok().map(|s| *s);

            Some(NvmlRuntime {
                _lib: lib,
                device: dev,
                get_temp,
                get_util,
                get_power,
                shutdown,
            })
        }
    }
}

impl SensorProvider for NvmlProvider {
    fn poll(&mut self, out: &mut MetricsSnapshot) {
        let Some(rt) = self.runtime.as_ref() else {
            return;
        };
        unsafe {
            let mut temp = 0u32;
            if (rt.get_temp)(rt.device, NVML_TEMPERATURE_GPU, &mut temp) == NVML_SUCCESS {
                out.gpu_temp_c = Some(temp as f32);
                out.sources.set(SourceMask::NVML);
            }
            if let Some(get_util) = rt.get_util {
                let mut util = NvmlUtilization::default();
                if get_util(rt.device, &mut util) == NVML_SUCCESS {
                    out.gpu_usage_pct = Some(util.gpu.min(100) as f32);
                }
            }
            if let Some(get_power) = rt.get_power {
                let mut mw = 0u32;
                if get_power(rt.device, &mut mw) == NVML_SUCCESS {
                    out.gpu_power_w = Some(mw as f32 / 1000.0);
                }
            }
        }
    }
}
