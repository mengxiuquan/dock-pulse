// 运行时动态加载 AMD 显卡驱动库 atiadlxx.dll（兼容 AMD 独显与 APU 核显）
// 免管理员权限、零静态依赖，无 AMD 显卡环境静默跳过。

use libloading::Library;
use std::alloc::{alloc, Layout};
use std::ffi::c_void;

use super::snapshot::{MetricsSnapshot, SourceMask};
use super::SensorProvider;

const ADL_OK: i32 = 0;

type AdlAllocFn = unsafe extern "C" fn(i32) -> *mut c_void;
type FnAdl2Create = unsafe extern "C" fn(AdlAllocFn, i32, *mut *mut c_void) -> i32;
type FnAdl2Destroy = unsafe extern "C" fn(*mut c_void) -> i32;
type FnAdl2NumAdapters = unsafe extern "C" fn(*mut c_void, *mut i32) -> i32;
type FnAdl2OdnTemp = unsafe extern "C" fn(*mut c_void, i32, i32, *mut i32) -> i32;
type FnAdl2OdnPerf = unsafe extern "C" fn(*mut c_void, i32, *mut AdlOdnPerfStatus) -> i32;

#[repr(C)]
#[derive(Default)]
struct AdlOdnPerfStatus {
    core_clock: i32,
    memory_clock: i32,
    dcef_clock: i32,
    gfx_clock: i32,
    u_vd_clock: i32,
    vce_clock: i32,
    gpu_activity_percent: i32,
    current_core_perf_level: i32,
    current_mem_perf_level: i32,
    current_dcef_perf_level: i32,
    current_pcie_perf_level: i32,
    vdci_voltage: i32,
    vddc_voltage: i32,
}

unsafe extern "C" fn adl_malloc(size: i32) -> *mut c_void {
    if size <= 0 {
        return std::ptr::null_mut();
    }
    let Ok(layout) = Layout::from_size_align(size as usize, 8) else {
        return std::ptr::null_mut();
    };
    alloc(layout) as *mut c_void
}

struct AmdAdlRuntime {
    _lib: Library,
    ctx: *mut c_void,
    adapter_index: i32,
    get_temp: Option<FnAdl2OdnTemp>,
    get_perf: Option<FnAdl2OdnPerf>,
    destroy: Option<FnAdl2Destroy>,
}

unsafe impl Send for AmdAdlRuntime {}

impl Drop for AmdAdlRuntime {
    fn drop(&mut self) {
        if let Some(destroy) = self.destroy {
            unsafe { let _ = destroy(self.ctx); }
        }
    }
}

pub struct AmdAdlProvider {
    runtime: Option<AmdAdlRuntime>,
}

impl AmdAdlProvider {
    pub fn try_init() -> Self {
        Self {
            runtime: Self::load(),
        }
    }

    fn load() -> Option<AmdAdlRuntime> {
        unsafe {
            let lib = Library::new("atiadlxx.dll").ok()?;
            let create: FnAdl2Create = *lib.get(b"ADL2_Main_Control_Create\0").ok()?;
            let destroy: Option<FnAdl2Destroy> =
                lib.get(b"ADL2_Main_Control_Destroy\0").ok().map(|s| *s);
            let mut ctx: *mut c_void = std::ptr::null_mut();
            if create(adl_malloc, 1, &mut ctx) != ADL_OK || ctx.is_null() {
                return None;
            }
            let num_fn: FnAdl2NumAdapters =
                *lib.get(b"ADL2_Adapter_NumberOfAdapters_Get\0").ok()?;
            let mut count = 0i32;
            if num_fn(ctx, &mut count) != ADL_OK || count <= 0 {
                if let Some(d) = destroy { let _ = d(ctx); }
                return None;
            }
            let get_temp = lib
                .get::<FnAdl2OdnTemp>(b"ADL2_OverdriveN_Temperature_Get\0")
                .ok()
                .map(|s| *s);
            let get_perf = lib
                .get::<FnAdl2OdnPerf>(b"ADL2_OverdriveN_PerformanceStatus_Get\0")
                .ok()
                .map(|s| *s);
            if get_temp.is_none() && get_perf.is_none() {
                if let Some(d) = destroy { let _ = d(ctx); }
                return None;
            }
            Some(AmdAdlRuntime {
                _lib: lib,
                ctx,
                adapter_index: 0,
                get_temp,
                get_perf,
                destroy,
            })
        }
    }
}

impl SensorProvider for AmdAdlProvider {
    fn poll(&mut self, out: &mut MetricsSnapshot) {
        let Some(rt) = self.runtime.as_ref() else {
            return;
        };
        unsafe {
            if let Some(get_temp) = rt.get_temp {
                let mut milli_c = 0i32;
                // 1 = EDGE 温度传感器，返回值通常为毫摄氏度
                if get_temp(rt.ctx, rt.adapter_index, 1, &mut milli_c) == ADL_OK && milli_c > 0 {
                    let temp = if milli_c > 300 { milli_c as f32 / 1000.0 } else { milli_c as f32 };
                    if (5.0..=140.0).contains(&temp) {
                        out.gpu_temp_c = Some(temp);
                        out.sources.set(SourceMask::AMD_ADL);
                    }
                }
            }
            if let Some(get_perf) = rt.get_perf {
                let mut perf = AdlOdnPerfStatus::default();
                if get_perf(rt.ctx, rt.adapter_index, &mut perf) == ADL_OK {
                    out.gpu_usage_pct = Some(perf.gpu_activity_percent.clamp(0, 100) as f32);
                    out.sources.set(SourceMask::AMD_ADL);
                }
            }
        }
    }
}
