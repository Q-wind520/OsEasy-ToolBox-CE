use std::path::Path;

use toolbox_core::Result;
use windows::Win32::Foundation::{CloseHandle, ERROR_INVALID_PARAMETER};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, Thread32First, Thread32Next,
    PROCESSENTRY32W, TH32CS_SNAPPROCESS, TH32CS_SNAPTHREAD, THREADENTRY32,
};
use windows::Win32::System::Threading::{
    OpenProcess, OpenThread, ResumeThread, SuspendThread, TerminateProcess, PROCESS_TERMINATE,
    THREAD_SUSPEND_RESUME,
};

use crate::util::map_win32;

fn find_pid(name: &str) -> Result<Option<u32>> {
    unsafe {
        // SAFETY: 快照句柄在使用后总是关闭；条目结构体按 Win32 要求设置 dwSize。
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
            .map_err(|e| map_win32("CreateToolhelp32Snapshot", e))?;
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut walked = Process32FirstW(snapshot, &mut entry);
        let mut found = None;
        while walked.is_ok() {
            let len = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(260);
            let exe = String::from_utf16_lossy(&entry.szExeFile[..len]);
            if exe.eq_ignore_ascii_case(name) {
                found = Some(entry.th32ProcessID);
                break;
            }
            walked = Process32NextW(snapshot, &mut entry);
        }
        let _ = CloseHandle(snapshot);
        Ok(found)
    }
}

/// Windows caps a thread's suspend count at `MAXIMUM_SUSPEND_COUNT` (127).
const MAXIMUM_SUSPEND_COUNT: u32 = 127;

/// Resumes a thread until its previous suspend count reaches zero. The hard
/// cap keeps a count that another process keeps raising from hanging the UI.
fn drain_suspend(mut resume: impl FnMut() -> u32) {
    for _ in 0..=MAXIMUM_SUSPEND_COUNT {
        match resume() {
            0 | u32::MAX => return,
            _ => {}
        }
    }
}

fn change_threads(pid: u32, suspend: bool) -> Result<()> {
    unsafe {
        // SAFETY: 线程句柄来自 OpenThread，调用 SuspendThread/ResumeThread 后立即关闭。
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)
            .map_err(|e| map_win32("CreateToolhelp32Snapshot", e))?;
        let mut entry = THREADENTRY32 {
            dwSize: std::mem::size_of::<THREADENTRY32>() as u32,
            ..Default::default()
        };
        let mut walked = Thread32First(snapshot, &mut entry);
        while walked.is_ok() {
            if entry.th32OwnerProcessID == pid {
                if let Ok(thread) = OpenThread(THREAD_SUSPEND_RESUME, false, entry.th32ThreadID) {
                    if suspend {
                        let _ = SuspendThread(thread);
                    } else {
                        // A thread can have been suspended more than once
                        // (partial retry or the Advanced page). Resume until
                        // the previous count reaches zero so one restore
                        // always wakes the process.
                        drain_suspend(|| ResumeThread(thread));
                    }
                    let _ = CloseHandle(thread);
                }
            }
            walked = Thread32Next(snapshot, &mut entry);
        }
        let _ = CloseHandle(snapshot);
    }
    Ok(())
}

pub fn suspend_process(name: &str) -> Result<()> {
    if let Some(pid) = find_pid(name)? {
        change_threads(pid, true)?;
    }
    Ok(())
}

pub fn resume_process(name: &str) -> Result<()> {
    if let Some(pid) = find_pid(name)? {
        change_threads(pid, false)?;
    }
    Ok(())
}

pub fn process_exists(name: &str) -> bool {
    matches!(find_pid(name), Ok(Some(_)))
}

pub fn start_process(path: &Path) -> Result<()> {
    std::process::Command::new(path).spawn()?;
    Ok(())
}

/// True only when `pid` is a live `cmd.exe`. Guard scripts are spawned as
/// `cmd /C`, and a persisted pid may have been reused by an unrelated process.
pub fn is_script_host(pid: u32) -> bool {
    unsafe {
        // SAFETY: 快照句柄在使用后总是关闭；条目结构体按 Win32 要求设置 dwSize。
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return false;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut walked = Process32FirstW(snapshot, &mut entry);
        let mut found = false;
        while walked.is_ok() {
            if entry.th32ProcessID == pid {
                let len = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(260);
                let exe = String::from_utf16_lossy(&entry.szExeFile[..len]);
                found = exe.eq_ignore_ascii_case("cmd.exe");
                break;
            }
            walked = Process32NextW(snapshot, &mut entry);
        }
        let _ = CloseHandle(snapshot);
        found
    }
}

/// Terminates a process by id. A process that has already exited is treated as
/// success, so stopping a finished helper script is idempotent.
pub fn terminate_process_id(pid: u32) -> Result<()> {
    unsafe {
        // SAFETY: 句柄来自 OpenProcess，TerminateProcess 后关闭。
        match OpenProcess(PROCESS_TERMINATE, false, pid) {
            Ok(process) => {
                let result =
                    TerminateProcess(process, 1).map_err(|e| map_win32("TerminateProcess", e));
                let _ = CloseHandle(process);
                result?;
            }
            Err(error)
                if error.code()
                    == windows::core::HRESULT::from_win32(ERROR_INVALID_PARAMETER.0) =>
            {
                // ERROR_INVALID_PARAMETER 表示该 PID 已不存在。
            }
            Err(error) => return Err(map_win32("OpenProcess", error)),
        }
    }
    Ok(())
}

pub fn terminate_process(name: &str) -> Result<()> {
    if let Some(pid) = find_pid(name)? {
        unsafe {
            // SAFETY: 进程句柄来自 OpenProcess，终止后关闭。
            let process = OpenProcess(PROCESS_TERMINATE, false, pid)
                .map_err(|e| map_win32("OpenProcess", e))?;
            let result = TerminateProcess(process, 0).map_err(|e| map_win32("TerminateProcess", e));
            let _ = CloseHandle(process);
            result?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{drain_suspend, MAXIMUM_SUSPEND_COUNT};

    #[test]
    fn drain_suspend_resumes_until_the_previous_count_is_zero() {
        for start in [0u32, 1, 2, MAXIMUM_SUSPEND_COUNT] {
            let mut remaining = start;
            let mut calls = 0u32;
            drain_suspend(|| {
                calls += 1;
                if remaining == 0 {
                    0
                } else {
                    remaining -= 1;
                    remaining + 1
                }
            });
            assert_eq!(remaining, 0);
            assert_eq!(calls, start + 1);
        }
    }

    #[test]
    fn drain_suspend_stops_on_error_and_at_the_cap() {
        let mut calls = 0u32;
        drain_suspend(|| {
            calls += 1;
            u32::MAX
        });
        assert_eq!(calls, 1);

        let mut calls = 0u32;
        drain_suspend(|| {
            calls += 1;
            1
        });
        assert_eq!(calls, MAXIMUM_SUSPEND_COUNT + 1);
    }
}
