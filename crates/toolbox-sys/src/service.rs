use toolbox_core::{Result, ServiceStatus};
use windows::core::{Error, HSTRING, PCWSTR};
use windows::Win32::System::Services::{
    CloseServiceHandle, ControlService, OpenSCManagerW, OpenServiceW, QueryServiceStatus,
    StartServiceW, SC_MANAGER_CONNECT, SERVICE_CONTROL_STOP, SERVICE_QUERY_STATUS, SERVICE_RUNNING,
    SERVICE_START, SERVICE_STOP,
};

use crate::util::map_win32;

fn open_service(
    name: &str,
    access: u32,
) -> std::result::Result<
    (
        windows::Win32::System::Services::SC_HANDLE,
        windows::Win32::System::Services::SC_HANDLE,
    ),
    Error,
> {
    unsafe {
        // SAFETY: 本地机器名与数据库名传 null 是 OpenSCManagerW 的合法用法。
        let manager = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT)?;
        let wide = HSTRING::from(name);
        match OpenServiceW(manager, &wide, access) {
            Ok(service) => Ok((manager, service)),
            Err(e) => {
                let _ = CloseServiceHandle(manager);
                Err(e)
            }
        }
    }
}

pub fn service_status(name: &str) -> Result<ServiceStatus> {
    let (manager, service) = match open_service(name, SERVICE_QUERY_STATUS) {
        Ok(handles) => handles,
        // 服务不存在或无法打开时按"未找到"处理，供 UI 显示"未知/未运行"。
        Err(_) => return Ok(ServiceStatus::NotFound),
    };
    unsafe {
        // SAFETY: SERVICE_STATUS 是纯数据结构的零初始化，句柄来自 OpenServiceW。
        let mut status: windows::Win32::System::Services::SERVICE_STATUS = std::mem::zeroed();
        let queried = QueryServiceStatus(service, &mut status)
            .map_err(|e| map_win32("QueryServiceStatus", e));
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
        queried?;
        if status.dwCurrentState == SERVICE_RUNNING {
            Ok(ServiceStatus::Running)
        } else {
            Ok(ServiceStatus::Stopped)
        }
    }
}

pub fn set_service(name: &str, start: bool) -> Result<()> {
    let (manager, service) =
        open_service(name, SERVICE_START | SERVICE_STOP | SERVICE_QUERY_STATUS)
            .map_err(|e| map_win32("OpenServiceW", e))?;
    let outcome = unsafe {
        // SAFETY: 句柄来自 OpenServiceW，状态结构为零初始化的纯数据。
        if start {
            StartServiceW(service, None).map_err(|e| map_win32("StartServiceW", e))
        } else {
            let mut status: windows::Win32::System::Services::SERVICE_STATUS = std::mem::zeroed();
            ControlService(service, SERVICE_CONTROL_STOP, &mut status)
                .map_err(|e| map_win32("ControlService", e))
        }
    };
    let _ = unsafe { CloseServiceHandle(service) };
    let _ = unsafe { CloseServiceHandle(manager) };
    outcome
}
