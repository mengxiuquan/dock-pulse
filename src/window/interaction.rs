// 窗口交互工具：鼠标穿透、阴影边距补偿的 12px 边缘磁吸、置顶自愈与微信窗口前置唤醒

use windows::Win32::Foundation::{BOOL, CloseHandle, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::System::ProcessStatus::K32GetModuleBaseNameW;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowLongPtrW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, ShowWindow, GWL_EXSTYLE, HWND_TOPMOST,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_RESTORE, WINDOWPOS,
    WS_EX_TRANSPARENT,
};

use super::dpi::{dip_to_phys, monitor_work_area_for_window, window_dpi};
use crate::theme::metrics::{EDGE_SNAP_PX, SHADOW_PAD_BOTTOM, SHADOW_PAD_TOP, SHADOW_PAD_X};

/// 动态切换窗口鼠标穿透（WS_EX_TRANSPARENT）
pub fn set_click_through(hwnd: HWND, enable: bool) {
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let flag = WS_EX_TRANSPARENT.0 as isize;
        let next = if enable { style | flag } else { style & !flag };
        if next != style {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

/// 置顶层自愈（全屏游戏切出或任务栏重启后恢复 HWND_TOPMOST）
pub fn ensure_topmost(hwnd: HWND) {
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// 响应 WM_WINDOWPOSCHANGING：按胶囊本体（扣除透明投影边）执行防丢失钳制与 12px 边缘自动磁吸
pub fn apply_snap_to_windowpos(hwnd: HWND, pos: &mut WINDOWPOS, snap_enabled: bool) {
    if pos.cx <= 0 || pos.cy <= 0 {
        return;
    }
    let dpi = window_dpi(hwnd);
    let pad_x = dip_to_phys(SHADOW_PAD_X, dpi);
    let pad_top = dip_to_phys(SHADOW_PAD_TOP, dpi);
    let pad_bottom = dip_to_phys(SHADOW_PAD_BOTTOM, dpi);
    let work = monitor_work_area_for_window(hwnd);

    let body_w = (pos.cx - pad_x * 2).max(40);
    let body_h = (pos.cy - pad_top - pad_bottom).max(24);
    let (bx, by) = clamp_and_snap_xy(pos.x + pad_x, pos.y + pad_top, body_w, body_h, work, snap_enabled);
    pos.x = bx - pad_x;
    pos.y = by - pad_top;
}

/// 纯函数：工作区钳制 + 边缘 12px 磁吸（易于单元测试）
pub fn clamp_and_snap_xy(
    mut x: i32,
    mut y: i32,
    w: i32,
    h: i32,
    work: RECT,
    snap_enabled: bool,
) -> (i32, i32) {
    let max_x = (work.right - w).max(work.left);
    let max_y = (work.bottom - h).max(work.top);

    x = x.clamp(work.left, max_x);
    y = y.clamp(work.top, max_y);

    if snap_enabled {
        if (x - work.left).abs() <= EDGE_SNAP_PX {
            x = work.left;
        } else if (max_x - x).abs() <= EDGE_SNAP_PX {
            x = max_x;
        }
        if (y - work.top).abs() <= EDGE_SNAP_PX {
            y = work.top;
        } else if (max_y - y).abs() <= EDGE_SNAP_PX {
            y = max_y;
        }
    }
    (x, y)
}

/// 判定 DIP 坐标点是否命中矩形热区
#[inline]
pub fn hit_rect(x: f32, y: f32, r: D2D_RECT_F) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

/// 将指定应用窗口从最小化恢复并安全前置（供点击微信/系统通知直达使用）
pub fn bring_window_to_front(hwnd: HWND) {
    if hwnd.0.is_null() {
        return;
    }
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);
    }
}

/// 查找已运行的微信（Weixin.exe / WeChat.exe）主窗口并前置
pub fn focus_wechat_window() {
    struct SearchState {
        found: Option<HWND>,
    }
    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return BOOL(1);
        }
        let Ok(proc_h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, false, pid) else {
            return BOOL(1);
        };
        let mut buf = [0u16; 64];
        let len = K32GetModuleBaseNameW(proc_h, None, &mut buf) as usize;
        let _ = CloseHandle(proc_h);
        let name = String::from_utf16_lossy(&buf[..len]).to_ascii_lowercase();
        if name == "weixin.exe" || name == "wechat.exe" {
            let state = &mut *(lparam.0 as *mut SearchState);
            state.found = Some(hwnd);
            return BOOL(0);
        }
        BOOL(1)
    }

    let mut st = SearchState { found: None };
    unsafe {
        let _ = EnumWindows(Some(enum_cb), LPARAM(&mut st as *mut _ as isize));
    }
    if let Some(h) = st.found {
        bring_window_to_front(h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_edge_snap_and_clamp() {
        let work = RECT { left: 0, top: 0, right: 2560, bottom: 1400 };
        assert_eq!(clamp_and_snap_xy(-40, 200, 376, 34, work, true), (0, 200));
        assert_eq!(clamp_and_snap_xy(2560 - 376 - 8, 200, 376, 34, work, true), (2560 - 376, 200));
        assert_eq!(clamp_and_snap_xy(100, 1400 - 34 - 10, 376, 34, work, true), (100, 1400 - 34));
        assert_eq!(clamp_and_snap_xy(8, 10, 376, 34, work, false), (8, 10));
    }
}
