// 本 crate 是全项目唯一允许 unsafe 的地方。
// 所有 Win32 / DLL 调用都必须在这里包装成安全函数后再暴露给上层。

pub mod admin;
pub mod command;
pub mod dll;
pub mod hotkey;
pub mod process;
pub mod registry;
pub mod screenshot;
pub mod service;
pub mod util;

pub use command::build_script_command;

use std::path::Path;

use toolbox_core::{DllFunc, DllResult, Platform, Result, ServiceStatus};

#[derive(Debug, Clone, Copy, Default)]
pub struct WinPlatform;

impl Platform for WinPlatform {
    fn is_admin(&self) -> bool {
        admin::is_admin()
    }
    fn elevate(&self) -> Result<()> {
        admin::elevate()
    }
    fn service_status(&self, name: &str) -> Result<ServiceStatus> {
        service::service_status(name)
    }
    fn set_service(&self, name: &str, start: bool) -> Result<()> {
        service::set_service(name, start)
    }
    fn suspend_process(&self, name: &str) -> Result<()> {
        process::suspend_process(name)
    }
    fn resume_process(&self, name: &str) -> Result<()> {
        process::resume_process(name)
    }
    fn terminate_process(&self, name: &str) -> Result<()> {
        process::terminate_process(name)
    }
    fn process_exists(&self, name: &str) -> bool {
        process::process_exists(name)
    }
    fn start_process(&self, path: &Path) -> Result<()> {
        process::start_process(path)
    }
    fn write_registry_string(&self, key: &str, value_name: &str, value: &str) -> Result<()> {
        registry::write_registry_string(key, value_name, value)
    }
    fn delete_registry_tree(&self, key: &str) -> Result<()> {
        registry::delete_registry_tree(key)
    }
    fn register_hotkey(&self, id: u32, mods: u32, vk: u32) -> Result<()> {
        hotkey::register_hotkey(id, mods, vk)
    }
    fn screenshot(&self, path: &Path) -> Result<()> {
        screenshot::screenshot(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        std::fs::rename(from, to)?;
        Ok(())
    }
    fn copy(&self, from: &Path, to: &Path) -> Result<()> {
        // C:\Backups\x86\ must exist before copying the nested sniffer.
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(from, to)?;
        Ok(())
    }
    fn remove_file(&self, path: &Path) -> Result<()> {
        match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
    fn spawn_script(&self, path: &Path) -> Result<u32> {
        command::spawn_script(path)
    }
    fn terminate_process_id(&self, pid: u32) -> Result<()> {
        process::terminate_process_id(pid)
    }
    fn is_script_host(&self, pid: u32) -> bool {
        process::is_script_host(pid)
    }
    fn call_dll(&self, dll_path: &Path, func: DllFunc) -> Result<DllResult> {
        dll::call_dll(dll_path, func)
    }
    fn file_exists(&self, path: &Path) -> bool {
        std::fs::metadata(path).is_ok()
    }
    fn write_file(&self, path: &Path, content: &str) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, content)?;
        Ok(())
    }
}

#[cfg(all(test, windows))]
mod tests {
    use std::path::Path;

    use toolbox_core::{Platform, ServiceStatus};

    use crate::{build_script_command, WinPlatform};

    #[test]
    fn is_admin_returns_without_panicking() {
        let platform = WinPlatform;
        let _admin: bool = platform.is_admin();
    }

    #[test]
    fn missing_service_is_reported_as_not_found() {
        let platform = WinPlatform;
        match platform.service_status("NoSuchService_M-toolbox-test") {
            Ok(ServiceStatus::NotFound) => {}
            other => panic!("unexpected service status: {other:?}"),
        }
    }

    #[test]
    fn script_command_uses_cmd_with_fixed_args() {
        let command = build_script_command(Path::new(r"C:\Users\Administrator\prod\d.bat"));
        let args: Vec<_> = command
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args, vec!["/C", r"C:\Users\Administrator\prod\d.bat"]);
    }

    #[test]
    #[ignore = "需要非管理员终端并观察 UAC 提权弹窗"]
    fn elevate_triggers_uac_manually() {
        let platform = WinPlatform;
        match platform.elevate() {
            Ok(()) => {}
            Err(e) => panic!("elevate failed: {e}"),
        }
    }
}
