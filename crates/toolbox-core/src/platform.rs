use std::path::Path;

use crate::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ServiceStatus {
    Running,
    #[default]
    Stopped,
    /// A start/stop/pause transition is in progress. Files may still be locked.
    Pending,
    NotFound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DllFunc {
    UsbStop,
    UsbStart,
    UsbIsWorking,
    NetDisable,
    NetEnable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DllResult {
    I32(i32),
    U32(u32),
}

/// 平台能力的唯一抽象。core 只依赖此 trait，不直接调用 Win32。
pub trait Platform {
    fn is_admin(&self) -> bool;
    fn elevate(&self) -> Result<()>;
    fn service_status(&self, name: &str) -> Result<ServiceStatus>;
    fn set_service(&self, name: &str, start: bool) -> Result<()>;
    fn suspend_process(&self, name: &str) -> Result<()>;
    fn resume_process(&self, name: &str) -> Result<()>;
    fn terminate_process(&self, name: &str) -> Result<()>;
    /// True when a process with this image name is running.
    fn process_exists(&self, name: &str) -> bool;
    /// Starts a program and returns immediately.
    fn start_process(&self, path: &Path) -> Result<()>;
    /// Writes a `REG_SZ` value under `HKEY_LOCAL_MACHINE`; `key` is the
    /// subkey relative to the root and must not start with `HKLM\`.
    fn write_registry_string(&self, key: &str, value_name: &str, value: &str) -> Result<()>;
    fn delete_registry_tree(&self, key: &str) -> Result<()>;
    fn register_hotkey(&self, id: u32, mods: u32, vk: u32) -> Result<()>;
    fn screenshot(&self, path: &Path) -> Result<()>;
    fn rename(&self, from: &Path, to: &Path) -> Result<()>;
    fn copy(&self, from: &Path, to: &Path) -> Result<()>;
    fn remove_file(&self, path: &Path) -> Result<()>;
    /// Starts a script without waiting for it to finish and returns the
    /// spawned process id so the caller can stop it later.
    fn spawn_script(&self, path: &Path) -> Result<u32>;
    /// Terminates a previously spawned process; an already exited process is
    /// treated as success.
    fn terminate_process_id(&self, pid: u32) -> Result<()>;
    /// True only when `pid` is a live `cmd.exe`, so a persisted guard id whose
    /// process was recycled by something else is never terminated.
    fn is_script_host(&self, pid: u32) -> bool;
    fn call_dll(&self, dll_path: &Path, func: DllFunc) -> Result<DllResult>;
    fn file_exists(&self, path: &Path) -> bool;
    fn write_file(&self, path: &Path, content: &str) -> Result<()>;
}
