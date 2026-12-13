// 普通权限零 UAC 活跃联网进程采集器
// 通过 GetExtendedTcpTable + GetExtendedUdpTable 统计当前有网络连接的进程，
// 作为普通权限下打开「进程网速」浮层时的优雅降级数据源。

use std::collections::HashMap;
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, ERROR_INSUFFICIENT_BUFFER};
use windows::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, GetExtendedUdpTable, MIB_TCPTABLE_OWNER_PID, MIB_UDPTABLE_OWNER_PID,
    TCP_TABLE_OWNER_PID_CONNECTIONS, UDP_TABLE_OWNER_PID,
};
use windows::Win32::Networking::WinSock::AF_INET;
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};

use super::proc_net::ProcessNetEntry;

/// 采集当前活跃 TCP/UDP 联网进程 Top N
pub fn sample_active_connections(limit: usize) -> Vec<ProcessNetEntry> {
    let mut map: HashMap<u32, (u32, u32)> = HashMap::new();
    collect_tcp_pids(&mut map);
    collect_udp_pids(&mut map);

    let mut list: Vec<ProcessNetEntry> = map
        .into_iter()
        .filter(|&(pid, _)| pid > 4)
        .map(|(pid, (tcp, udp))| ProcessNetEntry {
            pid,
            name: query_process_name(pid),
            down_kbps: 0.0,
            up_kbps: 0.0,
            tcp_conns: tcp,
            udp_endpoints: udp,
        })
        .collect();

    list.sort_by(|a, b| (b.tcp_conns * 2 + b.udp_endpoints).cmp(&(a.tcp_conns * 2 + a.udp_endpoints)));
    list.truncate(limit);
    list
}

fn collect_tcp_pids(map: &mut HashMap<u32, (u32, u32)>) {
    unsafe {
        let mut size = 0u32;
        let ret = GetExtendedTcpTable(None, &mut size, false, AF_INET.0 as u32, TCP_TABLE_OWNER_PID_CONNECTIONS, 0);
        if ret != ERROR_INSUFFICIENT_BUFFER.0 || size == 0 {
            return;
        }
        let mut buf = vec![0u8; size as usize];
        if GetExtendedTcpTable(
            Some(buf.as_mut_ptr() as *mut _),
            &mut size,
            false,
            AF_INET.0 as u32,
            TCP_TABLE_OWNER_PID_CONNECTIONS,
            0,
        ) != 0
        {
            return;
        }
        let table = &*(buf.as_ptr() as *const MIB_TCPTABLE_OWNER_PID);
        let rows = std::slice::from_raw_parts(table.table.as_ptr(), table.dwNumEntries as usize);
        for row in rows {
            // 仅计入 ESTABLISHED (5) 及活跃连接态
            if row.dwState == 5 {
                map.entry(row.dwOwningPid).or_default().0 += 1;
            }
        }
    }
}

fn collect_udp_pids(map: &mut HashMap<u32, (u32, u32)>) {
    unsafe {
        let mut size = 0u32;
        let ret = GetExtendedUdpTable(None, &mut size, false, AF_INET.0 as u32, UDP_TABLE_OWNER_PID, 0);
        if ret != ERROR_INSUFFICIENT_BUFFER.0 || size == 0 {
            return;
        }
        let mut buf = vec![0u8; size as usize];
        if GetExtendedUdpTable(
            Some(buf.as_mut_ptr() as *mut _),
            &mut size,
            false,
            AF_INET.0 as u32,
            UDP_TABLE_OWNER_PID,
            0,
        ) != 0
        {
            return;
        }
        let table = &*(buf.as_ptr() as *const MIB_UDPTABLE_OWNER_PID);
        let rows = std::slice::from_raw_parts(table.table.as_ptr(), table.dwNumEntries as usize);
        for row in rows {
            map.entry(row.dwOwningPid).or_default().1 += 1;
        }
    }
}

/// 免高权限根据 PID 解析进程可执行文件名（如 "steam.exe"）
pub fn query_process_name(pid: u32) -> String {
    if pid == 0 {
        return "System Idle".to_string();
    }
    if pid == 4 {
        return "System".to_string();
    }
    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return format!("PID {pid}");
        };
        let mut buf = [0u16; 260];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
        let _ = CloseHandle(handle);
        if !ok || len == 0 {
            return format!("PID {pid}");
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        full.rsplit('\\').next().unwrap_or(&full).to_string()
    }
}
