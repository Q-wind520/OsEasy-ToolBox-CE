use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{
    script_content, script_file_name, Config, Platform, Result, ScriptKind, ServiceStatus,
    ToolError, SCRIPT_DIR,
};

pub struct Ops<P: Platform> {
    pub platform: P,
    pub config: Config,
}

impl<P: Platform> Ops<P> {
    pub fn set_service(&self, start: bool) -> Result<()> {
        self.platform.set_service("MMPC", start)
    }

    /// Starts the root service when it is not running, stops it otherwise.
    /// Returns the state the service was switched to.
    pub fn toggle_service(&self) -> Result<ServiceStatus> {
        let status = self.platform.service_status("MMPC")?;
        let start = status != ServiceStatus::Running;
        self.platform.set_service("MMPC", start)?;
        Ok(if start {
            ServiceStatus::Running
        } else {
            ServiceStatus::Stopped
        })
    }

    /// Writes the script for `kind` with the current student configuration and
    /// launches it through the platform.
    pub fn write_and_run_script(&self, kind: ScriptKind) -> Result<()> {
        let name = script_file_name(kind);
        let content = script_content(
            kind,
            &self.config.student_path,
            &self.config.student_exe_name,
            true,
            false,
        );
        let path = Path::new(SCRIPT_DIR).join(name);
        self.platform.write_file(&path, &content)?;
        self.platform.run_script(&path)
    }

    pub fn suspend_student(&self) -> Result<()> {
        self.platform.suspend_process(&self.config.student_exe_name)
    }

    pub fn resume_student(&self) -> Result<()> {
        self.platform.resume_process(&self.config.student_exe_name)
    }

    pub fn replace_screenrender(&self, helper_source: &Path) -> Result<()> {
        if self.platform.service_status("MMPC")? != ServiceStatus::Stopped {
            return Err(ToolError::Cancelled);
        }
        if !self.platform.file_exists(helper_source) {
            return Err(ToolError::Cancelled);
        }
        let student = &self.config.student_path;
        let original = student.join("ScreenRender.exe");
        let backup = student.join("ScreenRender_Y.exe");
        let helper_destination = student.join("ScreenRender_Helper.exe");
        self.platform.rename(&original, &backup)?;
        self.platform.copy(helper_source, &helper_destination)?;
        self.platform.rename(&helper_destination, &original)?;
        Ok(())
    }

    pub fn restore_screenrender(&self) -> Result<()> {
        let student = &self.config.student_path;
        let backup = student.join("ScreenRender_Y.exe");
        if !self.platform.file_exists(&backup) {
            return Err(ToolError::Cancelled);
        }
        let original = student.join("ScreenRender.exe");
        self.platform.remove_file(&original)?;
        self.platform.rename(&backup, &original)?;
        Ok(())
    }

    pub fn register_sticky_key(&self, kind: ScriptKind) -> Result<()> {
        let script = match kind {
            ScriptKind::K => "k.bat",
            ScriptKind::Kv2 => "kv2.bat",
            _ => return Err(ToolError::Cancelled),
        };
        let content = crate::script_content(
            kind,
            &self.config.student_path,
            &self.config.student_exe_name,
            false,
            false,
        );
        self.platform
            .write_file(&Path::new(SCRIPT_DIR).join(script), &content)?;
        let key = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\sethc.exe";
        let value = format!("{SCRIPT_DIR}\\{script}");
        self.platform.write_registry_string(key, "Debugger", &value)
    }

    pub fn check_first_launch(&mut self) -> Result<bool> {
        if self.config.first_launch_time.is_some() {
            return Ok(false);
        }
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        self.config.first_launch_time = Some(seconds.to_string());
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::Path;

    use crate::{Config, DllFunc, DllResult, Platform, Result, ScriptKind, ServiceStatus};

    #[derive(Default)]
    struct MockPlatform {
        calls: RefCell<Vec<String>>,
        last_write: RefCell<Option<(std::path::PathBuf, String)>>,
        status: ServiceStatus,
        helper_exists: bool,
        backup_exists: bool,
    }

    impl MockPlatform {
        fn calls(&self) -> Vec<String> {
            self.calls.borrow().clone()
        }
    }

    impl Platform for MockPlatform {
        fn is_admin(&self) -> bool {
            true
        }
        fn elevate(&self) -> Result<()> {
            Ok(())
        }
        fn service_status(&self, name: &str) -> Result<ServiceStatus> {
            self.calls.borrow_mut().push(format!("status:{name}"));
            Ok(self.status)
        }
        fn set_service(&self, name: &str, start: bool) -> Result<()> {
            self.calls
                .borrow_mut()
                .push(format!("service:{name}:{start}"));
            Ok(())
        }
        fn suspend_process(&self, name: &str) -> Result<()> {
            self.calls.borrow_mut().push(format!("suspend:{name}"));
            Ok(())
        }
        fn resume_process(&self, name: &str) -> Result<()> {
            self.calls.borrow_mut().push(format!("resume:{name}"));
            Ok(())
        }
        fn terminate_process(&self, name: &str) -> Result<()> {
            self.calls.borrow_mut().push(format!("terminate:{name}"));
            Ok(())
        }
        fn write_registry_string(&self, key: &str, value_name: &str, value: &str) -> Result<()> {
            self.calls
                .borrow_mut()
                .push(format!("reg:{key}|{value_name}|{value}"));
            Ok(())
        }
        fn register_hotkey(&self, id: u32, mods: u32, vk: u32) -> Result<()> {
            self.calls
                .borrow_mut()
                .push(format!("hotkey:{id}:{mods}:{vk}"));
            Ok(())
        }
        fn screenshot(&self, path: &Path) -> Result<()> {
            self.calls
                .borrow_mut()
                .push(format!("shot:{}", path.display()));
            Ok(())
        }
        fn rename(&self, from: &Path, to: &Path) -> Result<()> {
            self.calls
                .borrow_mut()
                .push(format!("rename:{}->{}", from.display(), to.display()));
            Ok(())
        }
        fn copy(&self, from: &Path, to: &Path) -> Result<()> {
            self.calls
                .borrow_mut()
                .push(format!("copy:{}->{}", from.display(), to.display()));
            Ok(())
        }
        fn remove_file(&self, path: &Path) -> Result<()> {
            self.calls
                .borrow_mut()
                .push(format!("remove:{}", path.display()));
            Ok(())
        }
        fn run_script(&self, path: &Path) -> Result<()> {
            self.calls
                .borrow_mut()
                .push(format!("script:{}", path.display()));
            Ok(())
        }
        fn call_dll(&self, _dll_path: &Path, _func: DllFunc) -> Result<DllResult> {
            Ok(DllResult::I32(0))
        }
        fn file_exists(&self, path: &Path) -> bool {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            match name.as_str() {
                "ScreenRender_Helper.exe" => self.helper_exists,
                "ScreenRender_Y.exe" => self.backup_exists,
                _ => false,
            }
        }
        fn write_file(&self, path: &Path, content: &str) -> Result<()> {
            self.calls
                .borrow_mut()
                .push(format!("write:{}", path.display()));
            *self.last_write.borrow_mut() = Some((path.to_path_buf(), content.to_string()));
            Ok(())
        }
    }

    fn ops(platform: MockPlatform) -> crate::Ops<MockPlatform> {
        crate::Ops {
            platform,
            config: Config::default(),
        }
    }

    #[test]
    fn toggle_service_starts_a_stopped_service() {
        let platform = MockPlatform {
            status: ServiceStatus::Stopped,
            ..Default::default()
        };
        let ops = ops(platform);
        match ops.toggle_service() {
            Ok(ServiceStatus::Running) => {}
            other => panic!("expected running, got {other:?}"),
        }
        let calls = ops.platform.calls();
        assert!(
            calls.iter().any(|call| call == "service:MMPC:true"),
            "{calls:?}"
        );
    }

    #[test]
    fn toggle_service_stops_a_running_service() {
        let platform = MockPlatform {
            status: ServiceStatus::Running,
            ..Default::default()
        };
        let ops = ops(platform);
        match ops.toggle_service() {
            Ok(ServiceStatus::Stopped) => {}
            other => panic!("expected stopped, got {other:?}"),
        }
        let calls = ops.platform.calls();
        assert!(
            calls.iter().any(|call| call == "service:MMPC:false"),
            "{calls:?}"
        );
    }

    #[test]
    fn write_and_run_script_writes_the_matching_script_before_running_it() {
        let ops = ops(MockPlatform::default());
        match ops.write_and_run_script(ScriptKind::Net) {
            Ok(()) => {}
            Err(error) => panic!("write_and_run failed: {error}"),
        }
        let calls = ops.platform.calls();
        let write = calls.iter().position(|call| call.starts_with("write:"));
        let run = calls.iter().position(|call| call.starts_with("script:"));
        assert!(write.is_some(), "{calls:?}");
        assert!(run.is_some(), "{calls:?}");
        assert!(write < run, "{calls:?}");
        assert!(calls[run.unwrap_or(0)].ends_with("net.bat"), "{calls:?}");

        let written = ops.platform.last_write.borrow().clone();
        match written {
            Some((path, content)) => {
                assert!(path.ends_with("net.bat"), "{}", path.display());
                assert!(content.contains("taskkill"), "{content}");
            }
            None => panic!("script content was not written"),
        }
    }

    #[test]
    fn replace_refuses_while_service_running() {
        let platform = MockPlatform {
            status: ServiceStatus::Running,
            helper_exists: true,
            ..Default::default()
        };
        let ops = ops(platform);
        let result = ops.replace_screenrender(Path::new(r"C:\tmp\ScreenRender_Helper.exe"));
        assert!(result.is_err());
        let calls = ops.platform.calls();
        assert!(!calls.iter().any(|c| c.starts_with("rename:")), "{calls:?}");
        assert!(!calls.iter().any(|c| c.starts_with("copy:")), "{calls:?}");
    }

    #[test]
    fn replace_refuses_when_helper_missing() {
        let platform = MockPlatform {
            status: ServiceStatus::Stopped,
            helper_exists: false,
            ..Default::default()
        };
        let ops = ops(platform);
        assert!(ops
            .replace_screenrender(Path::new(r"C:\tmp\ScreenRender_Helper.exe"))
            .is_err());
        let calls = ops.platform.calls();
        assert!(!calls.iter().any(|c| c.starts_with("rename:")), "{calls:?}");
    }

    #[test]
    fn replace_runs_three_file_operations_in_order() {
        let platform = MockPlatform {
            status: ServiceStatus::Stopped,
            helper_exists: true,
            ..Default::default()
        };
        let ops = ops(platform);
        match ops.replace_screenrender(Path::new(r"C:\tmp\ScreenRender_Helper.exe")) {
            Ok(()) => {}
            Err(e) => panic!("replace failed: {e}"),
        }
        let calls = ops.platform.calls();
        let file_ops: Vec<_> = calls
            .iter()
            .filter(|c| c.starts_with("rename:") || c.starts_with("copy:"))
            .cloned()
            .collect();
        assert_eq!(file_ops.len(), 3, "{calls:?}");
        assert!(file_ops[0].contains("ScreenRender.exe->"), "{file_ops:?}");
        assert!(file_ops[1].starts_with("copy:"), "{file_ops:?}");
        assert!(
            file_ops[2].contains("ScreenRender_Helper.exe->"),
            "{file_ops:?}"
        );
    }

    #[test]
    fn restore_refuses_without_backup() {
        let ops = ops(MockPlatform::default());
        assert!(ops.restore_screenrender().is_err());
    }

    #[test]
    fn sticky_key_registry_value_points_to_k_script() {
        let ops = ops(MockPlatform::default());
        match ops.register_sticky_key(ScriptKind::K) {
            Ok(()) => {}
            Err(e) => panic!("register failed: {e}"),
        }
        let calls = ops.platform.calls();
        let expected_key = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\sethc.exe";
        let entry = calls
            .iter()
            .find(|c| c.starts_with("reg:"))
            .cloned()
            .unwrap_or_default();
        assert!(entry.contains(expected_key), "{entry}");
        assert!(entry.contains("|Debugger|"), "{entry}");
        assert!(entry.ends_with("k.bat"), "{entry}");
    }

    #[test]
    fn sticky_key_writes_script_before_registering_registry() {
        let ops = ops(MockPlatform::default());
        match ops.register_sticky_key(ScriptKind::K) {
            Ok(()) => {}
            Err(e) => panic!("register failed: {e}"),
        }
        let calls = ops.platform.calls();
        let write = calls.iter().position(|c| c.starts_with("write:"));
        let registry = calls.iter().position(|c| c.starts_with("reg:"));
        assert!(write.is_some(), "{calls:?}");
        assert!(registry.is_some(), "{calls:?}");
        assert!(write < registry, "{calls:?}");
        assert!(calls[write.unwrap_or(0)].ends_with("k.bat"), "{calls:?}");
    }

    #[test]
    fn first_launch_is_true_once() {
        let mut ops = ops(MockPlatform::default());
        let first = match ops.check_first_launch() {
            Ok(v) => v,
            Err(e) => panic!("check failed: {e}"),
        };
        let second = match ops.check_first_launch() {
            Ok(v) => v,
            Err(e) => panic!("check failed: {e}"),
        };
        assert!(first);
        assert!(!second);
        assert!(ops.config.first_launch_time.is_some());
    }
}
