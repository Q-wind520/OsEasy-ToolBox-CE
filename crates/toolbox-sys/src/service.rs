use toolbox_core::{Result, ServiceStatus, ToolError};
use windows::core::{Error, HRESULT, HSTRING, PCWSTR};
use windows::Win32::Foundation::{
    ERROR_SERVICE_ALREADY_RUNNING, ERROR_SERVICE_DOES_NOT_EXIST, ERROR_SERVICE_NOT_ACTIVE,
};
use windows::Win32::System::Services::{
    CloseServiceHandle, ControlService, OpenSCManagerW, OpenServiceW, QueryServiceStatus,
    StartServiceW, SC_HANDLE, SC_MANAGER_CONNECT, SERVICE_CONTINUE_PENDING, SERVICE_CONTROL_STOP,
    SERVICE_PAUSE_PENDING, SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_START,
    SERVICE_START_PENDING, SERVICE_STATUS, SERVICE_STATUS_CURRENT_STATE, SERVICE_STOP,
    SERVICE_STOPPED, SERVICE_STOP_PENDING,
};

use crate::util::map_win32;

fn classify_state(state: SERVICE_STATUS_CURRENT_STATE) -> ServiceStatus {
    if state == SERVICE_RUNNING {
        ServiceStatus::Running
    } else if state == SERVICE_STOP_PENDING
        || state == SERVICE_START_PENDING
        || state == SERVICE_CONTINUE_PENDING
        || state == SERVICE_PAUSE_PENDING
    {
        ServiceStatus::Pending
    } else {
        ServiceStatus::Stopped
    }
}

fn is_missing_service(error: &Error) -> bool {
    error.code() == HRESULT::from_win32(ERROR_SERVICE_DOES_NOT_EXIST.0)
}

fn wait_for_state(service: SC_HANDLE, target: SERVICE_STATUS_CURRENT_STATE) -> Result<()> {
    for _ in 0..50 {
        let mut status: SERVICE_STATUS = unsafe { std::mem::zeroed() };
        unsafe {
            // SAFETY: service 来自 OpenServiceW，status 是纯数据结构。
            QueryServiceStatus(service, &mut status)
                .map_err(|e| map_win32("QueryServiceStatus", e))?;
        }
        if status.dwCurrentState == target {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    Err(ToolError::Timeout("等待服务状态"))
}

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
        Err(error) if is_missing_service(&error) => return Ok(ServiceStatus::NotFound),
        // 权限不足等真实错误必须冒泡，否则 UI 会把"打不开"说成"未运行"。
        Err(error) => return Err(map_win32("OpenServiceW", error)),
    };
    unsafe {
        // SAFETY: SERVICE_STATUS 是纯数据结构的零初始化，句柄来自 OpenServiceW。
        let mut status: SERVICE_STATUS = std::mem::zeroed();
        let queried = QueryServiceStatus(service, &mut status)
            .map_err(|e| map_win32("QueryServiceStatus", e));
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
        queried?;
        Ok(classify_state(status.dwCurrentState))
    }
}

pub fn set_service(name: &str, start: bool) -> Result<()> {
    let (manager, service) =
        open_service(name, SERVICE_START | SERVICE_STOP | SERVICE_QUERY_STATUS)
            .map_err(|e| map_win32("OpenServiceW", e))?;
    let outcome = unsafe {
        // SAFETY: 句柄来自 OpenServiceW，状态结构为零初始化的纯数据。
        if start {
            match StartServiceW(service, None) {
                Ok(()) => wait_for_state(service, SERVICE_RUNNING),
                // 已经运行视为成功，避免重复点击报错。
                Err(error)
                    if error.code() == HRESULT::from_win32(ERROR_SERVICE_ALREADY_RUNNING.0) =>
                {
                    Ok(())
                }
                Err(error) => Err(map_win32("StartServiceW", error)),
            }
        } else {
            let mut status: SERVICE_STATUS = std::mem::zeroed();
            match ControlService(service, SERVICE_CONTROL_STOP, &mut status) {
                Ok(_) => wait_for_state(service, SERVICE_STOPPED),
                // 本来就没运行视为成功。
                Err(error) if error.code() == HRESULT::from_win32(ERROR_SERVICE_NOT_ACTIVE.0) => {
                    Ok(())
                }
                Err(error) => Err(map_win32("ControlService", error)),
            }
        }
    };
    let _ = unsafe { CloseServiceHandle(service) };
    let _ = unsafe { CloseServiceHandle(manager) };
    outcome
}

#[cfg(test)]
mod tests {
    use toolbox_core::ServiceStatus;
    use windows::Win32::System::Services::*;

    use crate::service::classify_state;

    #[test]
    fn pending_states_are_not_reported_as_stopped() {
        assert_eq!(classify_state(SERVICE_STOP_PENDING), ServiceStatus::Pending);
        assert_eq!(
            classify_state(SERVICE_START_PENDING),
            ServiceStatus::Pending
        );
        assert_eq!(
            classify_state(SERVICE_CONTINUE_PENDING),
            ServiceStatus::Pending
        );
        assert_eq!(
            classify_state(SERVICE_PAUSE_PENDING),
            ServiceStatus::Pending
        );
        assert_eq!(classify_state(SERVICE_RUNNING), ServiceStatus::Running);
        assert_eq!(classify_state(SERVICE_STOPPED), ServiceStatus::Stopped);
    }
}
