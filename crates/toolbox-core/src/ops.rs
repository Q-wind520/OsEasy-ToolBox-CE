use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::class::{ClassStep, EndStep};
use crate::{
    script_content, script_file_name, Config, Platform, Result, ScriptKind, ServiceStatus,
    ToolError, SCRIPT_DIR,
};

/// What a successful class step reports back to the state machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassStepOutcome {
    Done,
    GuardStarted(u32),
}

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
        if status == ServiceStatus::Pending {
            return Err(ToolError::ServiceRunning("MMPC"));
        }
        let start = status != ServiceStatus::Running;
        self.platform.set_service("MMPC", start)?;
        Ok(if start {
            ServiceStatus::Running
        } else {
            ServiceStatus::Stopped
        })
    }

    /// Writes the script for `kind` with the current student configuration and
    /// returns its path.
    fn write_script(
        &self,
        kind: ScriptKind,
        del_multi_client: bool,
        logout: bool,
    ) -> Result<std::path::PathBuf> {
        let name = script_file_name(kind);
        let content = script_content(
            kind,
            &self.config.student_path,
            &self.config.student_exe_name,
            del_multi_client,
            logout,
        );
        let path = Path::new(SCRIPT_DIR).join(name);
        self.platform.write_file(&path, &content)?;
        Ok(path)
    }

    /// Writes and starts the killer loop, returning the script process id.
    pub fn start_killer(&self, kind: ScriptKind) -> Result<u32> {
        if !matches!(kind, ScriptKind::K | ScriptKind::Kv2) {
            return Err(ToolError::Cancelled);
        }
        let path = self.write_script(kind, false, false)?;
        self.platform.spawn_script(&path)
    }

    /// Stops a script started by [`Ops::start_killer`] or
    /// [`Ops::stop_network_control`].
    pub fn stop_job(&self, pid: u32) -> Result<()> {
        self.platform.terminate_process_id(pid)
    }

    /// Drops guard pids that no longer point at a live `cmd.exe`, so a
    /// restarted UI neither shows a stale stop toggle nor kills an unrelated
    /// process that reused the pid. Returns whether anything changed.
    pub fn validate_guard_pids(&mut self) -> bool {
        let daemon = self
            .config
            .daemon_pid
            .filter(|pid| self.platform.is_script_host(*pid));
        let net = self
            .config
            .net_guard_pid
            .filter(|pid| self.platform.is_script_host(*pid));
        let changed = daemon != self.config.daemon_pid || net != self.config.net_guard_pid;
        self.config.daemon_pid = daemon;
        self.config.net_guard_pid = net;
        changed
    }

    /// Writes and starts the network unlock loop, then stops the driver
    /// service. The loop stays alive until [`Ops::stop_job`] is called.
    pub fn stop_network_control(&self) -> Result<u32> {
        let path = self.write_script(ScriptKind::Net, false, false)?;
        let pid = self.platform.spawn_script(&path)?;
        if let Err(error) = self.platform.set_service("OeNetlimit", false) {
            // Never leave the endless killer loop running without a pid the
            // caller can use to stop it.
            let _ = self.platform.terminate_process_id(pid);
            return Err(error);
        }
        Ok(pid)
    }

    /// Writes and starts the USB unlock script. The script reboots the machine.
    pub fn stop_usb_control(&self) -> Result<u32> {
        let path = self.write_script(ScriptKind::Usb, false, false)?;
        self.platform.spawn_script(&path)
    }

    /// Writes and starts the driver deletion script, after backing up the
    /// installed student files so [`Ops::restore_backups`] can undo it.
    pub fn delete_driver(&self) -> Result<u32> {
        self.backup_student_files()?;
        let path = self.write_script(ScriptKind::D, true, false)?;
        self.platform.spawn_script(&path)
    }

    /// Copies every installed student file listed by
    /// [`crate::student_backup_files`] to [`crate::BACKUP_DIR`].
    pub fn backup_student_files(&self) -> Result<usize> {
        let mut copied = 0;
        for relative in crate::student_backup_files() {
            let source = self.config.student_path.join(relative);
            if !self.platform.file_exists(&source) {
                continue;
            }
            let target = Path::new(crate::BACKUP_DIR).join(relative);
            self.platform.copy(&source, &target)?;
            copied += 1;
        }
        Ok(copied)
    }

    /// Copies every backup under [`crate::BACKUP_DIR`] back into the student
    /// directory, overwriting the files the deletion script removed.
    pub fn restore_student_files(&self) -> Result<usize> {
        let mut copied = 0;
        for relative in crate::student_backup_files() {
            let source = Path::new(crate::BACKUP_DIR).join(relative);
            if !self.platform.file_exists(&source) {
                continue;
            }
            let target = self.config.student_path.join(relative);
            self.platform.copy(&source, &target)?;
            copied += 1;
        }
        Ok(copied)
    }

    /// Restores the student files and, when a ScreenRender backup exists, the
    /// original ScreenRender as well.
    pub fn restore_backups(&self) -> Result<usize> {
        let restored = self.restore_student_files()?;
        let screenrender_backup = self.config.student_path.join("ScreenRender_Y.exe");
        if self.platform.file_exists(&screenrender_backup) {
            self.restore_screenrender()?;
        }
        Ok(restored)
    }

    pub fn suspend_student(&self) -> Result<()> {
        self.platform.suspend_process(&self.config.student_exe_name)
    }

    pub fn resume_student(&self) -> Result<()> {
        self.platform.resume_process(&self.config.student_exe_name)
    }

    pub fn start_student(&self) -> Result<()> {
        let path = self.config.student_path.join(&self.config.student_exe_name);
        self.platform.start_process(&path)
    }

    /// Resumes a suspended student client, or starts it when it is not
    /// running at all.
    pub fn restore_student(&self) -> Result<()> {
        if self.platform.process_exists(&self.config.student_exe_name) {
            self.resume_student()
        } else {
            self.start_student()
        }
    }

    pub fn run_class_step(
        &self,
        step: ClassStep,
        helper: Option<&Path>,
    ) -> Result<ClassStepOutcome> {
        match step {
            ClassStep::StopService => {
                match self.platform.service_status("MMPC")? {
                    ServiceStatus::Running => self.platform.set_service("MMPC", false)?,
                    ServiceStatus::Pending => return Err(ToolError::ServiceRunning("MMPC")),
                    ServiceStatus::Stopped | ServiceStatus::NotFound => {}
                }
                Ok(ClassStepOutcome::Done)
            }
            ClassStep::UnlockNetwork => match self.config.net_guard_pid {
                Some(pid) => Ok(ClassStepOutcome::GuardStarted(pid)),
                None => self
                    .stop_network_control()
                    .map(ClassStepOutcome::GuardStarted),
            },
            ClassStep::ReplaceScreenRender => {
                if self
                    .platform
                    .file_exists(&self.config.student_path.join("ScreenRender_Y.exe"))
                {
                    return Ok(ClassStepOutcome::Done);
                }
                let helper = helper
                    .ok_or_else(|| ToolError::FileMissing("ScreenRender_Helper.exe".into()))?;
                self.replace_screenrender(helper)?;
                Ok(ClassStepOutcome::Done)
            }
            ClassStep::SuspendStudent => {
                self.suspend_student()?;
                Ok(ClassStepOutcome::Done)
            }
        }
    }

    pub fn run_end_step(&self, step: EndStep, net_guard_pid: Option<u32>) -> Result<()> {
        match step {
            EndStep::StopNetworkGuard => match net_guard_pid {
                Some(pid) => self.stop_job(pid),
                None => Ok(()),
            },
            EndStep::RestoreScreenRender => {
                if self
                    .platform
                    .file_exists(&self.config.student_path.join("ScreenRender_Y.exe"))
                {
                    self.restore_screenrender()?;
                }
                Ok(())
            }
            EndStep::StartService => {
                match self.platform.service_status("MMPC")? {
                    ServiceStatus::Stopped => self.platform.set_service("MMPC", true)?,
                    ServiceStatus::Pending => return Err(ToolError::ServiceRunning("MMPC")),
                    ServiceStatus::Running | ServiceStatus::NotFound => {}
                }
                Ok(())
            }
            EndStep::RestoreStudent => self.restore_student(),
        }
    }

    pub fn replace_screenrender(&self, helper_source: &Path) -> Result<()> {
        match self.platform.service_status("MMPC")? {
            ServiceStatus::Running | ServiceStatus::Pending => {
                return Err(ToolError::ServiceRunning("MMPC"))
            }
            ServiceStatus::Stopped | ServiceStatus::NotFound => {}
        }
        if !self.platform.file_exists(helper_source) {
            return Err(ToolError::FileMissing(helper_source.display().to_string()));
        }
        let student = &self.config.student_path;
        let original = student.join("ScreenRender.exe");
        let backup = student.join("ScreenRender_Y.exe");
        let staged = student.join("ScreenRender_Helper.exe.new");
        if self.platform.file_exists(&backup) {
            return Err(ToolError::AlreadyReplaced);
        }
        // Stage the helper first so the original is only touched once the new
        // binary is safely on disk.
        self.platform.copy(helper_source, &staged)?;
        if let Err(error) = self.platform.rename(&original, &backup) {
            let _ = self.platform.remove_file(&staged);
            return Err(error);
        }
        if let Err(error) = self.platform.rename(&staged, &original) {
            // Put the original back so a failed swap never leaves the student
            // client without ScreenRender.exe.
            let _ = self.platform.rename(&backup, &original);
            let _ = self.platform.remove_file(&staged);
            return Err(error);
        }
        Ok(())
    }

    pub fn restore_screenrender(&self) -> Result<()> {
        match self.platform.service_status("MMPC")? {
            ServiceStatus::Running | ServiceStatus::Pending => {
                return Err(ToolError::ServiceRunning("MMPC"))
            }
            ServiceStatus::Stopped | ServiceStatus::NotFound => {}
        }
        let student = &self.config.student_path;
        let backup = student.join("ScreenRender_Y.exe");
        if !self.platform.file_exists(&backup) {
            return Err(ToolError::FileMissing(backup.display().to_string()));
        }
        let original = student.join("ScreenRender.exe");
        let staged = student.join("ScreenRender_Replaced.exe");
        // Move the replacement aside instead of deleting it, so a failed
        // restore can put it back and never leaves the directory empty.
        if self.platform.file_exists(&original) {
            self.platform.rename(&original, &staged)?;
        }
        if let Err(error) = self.platform.rename(&backup, &original) {
            let _ = self.platform.rename(&staged, &original);
            return Err(error);
        }
        let _ = self.platform.remove_file(&staged);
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
        let value = format!("{SCRIPT_DIR}\\{script}");
        self.platform
            .write_registry_string(crate::STICKY_KEY_SUBKEY, "Debugger", &value)
    }

    /// Removes the sticky-key `Debugger` hijack.
    pub fn unregister_sticky_key(&self) -> Result<()> {
        self.platform.delete_registry_tree(crate::STICKY_KEY_SUBKEY)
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

    use crate::class::{ClassStep, EndStep};
    use crate::ops::ClassStepOutcome;
    use crate::{
        Config, DllFunc, DllResult, Platform, Result, ScriptKind, ServiceStatus, ToolError,
    };

    #[derive(Default)]
    struct MockPlatform {
        calls: RefCell<Vec<String>>,
        last_write: RefCell<Option<(std::path::PathBuf, String)>>,
        spawned: RefCell<Vec<(std::path::PathBuf, u32)>>,
        terminated: RefCell<Vec<u32>>,
        next_pid: u32,
        status: ServiceStatus,
        helper_exists: bool,
        backup_exists: bool,
        original_exists: bool,
        existing_student: Vec<String>,
        existing_backups: Vec<String>,
        alive_hosts: Vec<u32>,
        fail_service_on: Option<String>,
        fail_rename_on: RefCell<Option<String>>,
        student_running: bool,
        started_processes: RefCell<Vec<std::path::PathBuf>>,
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
            if self
                .fail_service_on
                .as_deref()
                .is_some_and(|needle| name.contains(needle))
            {
                return Err(ToolError::Cancelled);
            }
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
        fn process_exists(&self, name: &str) -> bool {
            self.calls.borrow_mut().push(format!("exists:{name}"));
            self.student_running
        }
        fn start_process(&self, path: &Path) -> Result<()> {
            self.calls
                .borrow_mut()
                .push(format!("start:{}", path.display()));
            self.started_processes.borrow_mut().push(path.to_path_buf());
            Ok(())
        }
        fn write_registry_string(&self, key: &str, value_name: &str, value: &str) -> Result<()> {
            self.calls
                .borrow_mut()
                .push(format!("reg:{key}|{value_name}|{value}"));
            Ok(())
        }
        fn delete_registry_tree(&self, key: &str) -> Result<()> {
            self.calls.borrow_mut().push(format!("regdel:{key}"));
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
            if let Some(needle) = self.fail_rename_on.borrow().as_deref() {
                if from.to_string_lossy().contains(needle) || to.to_string_lossy().contains(needle)
                {
                    return Err(ToolError::Cancelled);
                }
            }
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
        fn spawn_script(&self, path: &Path) -> Result<u32> {
            let pid = if self.next_pid == 0 {
                4242
            } else {
                self.next_pid
            };
            self.calls
                .borrow_mut()
                .push(format!("spawn:{}", path.display()));
            self.spawned.borrow_mut().push((path.to_path_buf(), pid));
            Ok(pid)
        }
        fn terminate_process_id(&self, pid: u32) -> Result<()> {
            self.calls.borrow_mut().push(format!("kill:{pid}"));
            self.terminated.borrow_mut().push(pid);
            Ok(())
        }
        fn is_script_host(&self, pid: u32) -> bool {
            self.alive_hosts.contains(&pid)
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
                "ScreenRender_Helper.exe" => return self.helper_exists,
                "ScreenRender_Y.exe" => return self.backup_exists,
                "ScreenRender.exe" => return self.original_exists,
                _ => {}
            }
            if let Ok(relative) = path.strip_prefix(crate::BACKUP_DIR) {
                return self
                    .existing_backups
                    .iter()
                    .any(|p| relative == Path::new(p));
            }
            match path.strip_prefix(crate::DEFAULT_STUDENT_PATH) {
                Ok(relative) => self
                    .existing_student
                    .iter()
                    .any(|p| relative == Path::new(p)),
                Err(_) => false,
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

    fn position_of(calls: &[String], needle: &str) -> usize {
        calls
            .iter()
            .position(|call| call == needle)
            .unwrap_or_else(|| panic!("missing {needle}: {calls:?}"))
    }

    fn position_starting_with(calls: &[String], prefix: &str) -> usize {
        calls
            .iter()
            .position(|call| call.starts_with(prefix))
            .unwrap_or_else(|| panic!("missing {prefix}: {calls:?}"))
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
    fn start_killer_writes_k_script_before_spawning() {
        let ops = ops(MockPlatform::default());
        match ops.start_killer(ScriptKind::K) {
            Ok(_) => {}
            Err(error) => panic!("start_killer failed: {error}"),
        }
        let calls = ops.platform.calls();
        let write = position_starting_with(&calls, "write:");
        let spawn = position_starting_with(&calls, "spawn:");
        assert!(write < spawn, "{calls:?}");
        assert!(calls[write].ends_with("k.bat"), "{calls:?}");
        assert!(calls[spawn].ends_with("k.bat"), "{calls:?}");

        let written = ops.platform.last_write.borrow().clone();
        match written {
            Some((path, content)) => {
                assert!(path.ends_with("k.bat"), "{}", path.display());
                assert!(content.contains("taskkill"), "{content}");
            }
            None => panic!("script content was not written"),
        }
    }

    #[test]
    fn start_killer_returns_the_spawned_pid() {
        let ops = ops(MockPlatform::default());
        let pid = match ops.start_killer(ScriptKind::Kv2) {
            Ok(pid) => pid,
            Err(error) => panic!("start_killer failed: {error}"),
        };
        assert_eq!(pid, 4242);
        assert_eq!(ops.platform.spawned.borrow()[0].1, 4242);
    }

    #[test]
    fn start_killer_rejects_non_killer_scripts() {
        let ops = ops(MockPlatform::default());
        assert!(ops.start_killer(ScriptKind::D).is_err());
        assert!(ops.platform.calls().is_empty());
    }

    #[test]
    fn stop_network_control_spawns_then_stops_oenetlimit() {
        let ops = ops(MockPlatform::default());
        match ops.stop_network_control() {
            Ok(_) => {}
            Err(error) => panic!("stop_network_control failed: {error}"),
        }
        let calls = ops.platform.calls();
        let write = position_starting_with(&calls, "write:");
        let spawn = position_starting_with(&calls, "spawn:");
        let service = position_of(&calls, "service:OeNetlimit:false");
        assert!(write < spawn, "{calls:?}");
        assert!(spawn < service, "{calls:?}");
        assert!(calls[spawn].ends_with("net.bat"), "{calls:?}");
    }

    #[test]
    fn stop_network_control_kills_the_guard_when_the_service_stop_fails() {
        let platform = MockPlatform {
            fail_service_on: Some("OeNetlimit".into()),
            ..Default::default()
        };
        let ops = ops(platform);
        let result = ops.stop_network_control();
        assert!(result.is_err(), "{result:?}");
        let pid = ops.platform.spawned.borrow()[0].1;
        assert_eq!(ops.platform.terminated.borrow().as_slice(), [pid]);
    }

    #[test]
    fn toggle_service_refuses_while_the_service_is_pending() {
        let platform = MockPlatform {
            status: ServiceStatus::Pending,
            ..Default::default()
        };
        let ops = ops(platform);
        let result = ops.toggle_service();
        assert!(result.is_err(), "{result:?}");
        assert!(
            !ops.platform
                .calls()
                .iter()
                .any(|call| call.starts_with("service:")),
            "toggled a service that was still switching"
        );
    }

    #[test]
    fn validate_guard_pids_drops_stale_and_foreign_pids() {
        let platform = MockPlatform {
            alive_hosts: vec![100],
            ..Default::default()
        };
        let mut ops = ops(platform);
        ops.config.daemon_pid = Some(100);
        ops.config.net_guard_pid = Some(200);

        assert!(ops.validate_guard_pids());
        assert_eq!(ops.config.daemon_pid, Some(100));
        assert_eq!(ops.config.net_guard_pid, None);
        assert!(!ops.validate_guard_pids());
    }

    #[test]
    fn stop_job_terminates_the_given_pid() {
        let ops = ops(MockPlatform::default());
        match ops.stop_job(99) {
            Ok(()) => {}
            Err(error) => panic!("stop_job failed: {error}"),
        }
        assert_eq!(ops.platform.terminated.borrow().as_slice(), [99]);
    }

    #[test]
    fn delete_driver_spawns_d_script() {
        let ops = ops(MockPlatform::default());
        match ops.delete_driver() {
            Ok(_) => {}
            Err(error) => panic!("delete_driver failed: {error}"),
        }
        let calls = ops.platform.calls();
        assert!(
            calls.iter().any(|call| call.ends_with("d.bat")),
            "{calls:?}"
        );
    }

    #[test]
    fn delete_driver_backs_up_before_running_the_script() {
        let platform = MockPlatform {
            existing_student: vec!["OeNetLimit.sys".into()],
            ..Default::default()
        };
        let ops = ops(platform);
        match ops.delete_driver() {
            Ok(_) => {}
            Err(error) => panic!("delete_driver failed: {error}"),
        }
        let calls = ops.platform.calls();
        let copy = position_starting_with(&calls, "copy:");
        let spawn = position_starting_with(&calls, "spawn:");
        assert!(copy < spawn, "{calls:?}");
        assert!(calls[copy].contains("OeNetLimit.sys"), "{calls:?}");
    }

    #[test]
    fn backup_skips_files_that_are_not_installed() {
        let platform = MockPlatform {
            existing_student: vec!["OeNetLimit.sys".into()],
            ..Default::default()
        };
        let ops = ops(platform);
        let count = match ops.backup_student_files() {
            Ok(count) => count,
            Err(error) => panic!("backup failed: {error}"),
        };
        assert_eq!(count, 1);
        let copies: Vec<_> = ops
            .platform
            .calls()
            .into_iter()
            .filter(|call| call.starts_with("copy:"))
            .collect();
        assert_eq!(copies.len(), 1, "{copies:?}");
        assert!(copies[0].contains(crate::BACKUP_DIR), "{copies:?}");
    }

    #[test]
    fn restore_backups_copies_every_existing_backup() {
        let platform = MockPlatform {
            backup_exists: true,
            existing_backups: crate::student_backup_files()
                .iter()
                .map(|name| (*name).to_string())
                .collect(),
            ..Default::default()
        };
        let ops = ops(platform);
        let count = match ops.restore_backups() {
            Ok(count) => count,
            Err(error) => panic!("restore failed: {error}"),
        };
        assert_eq!(count, 9);
        let calls = ops.platform.calls();
        let copies: Vec<_> = calls
            .iter()
            .filter(|call| call.starts_with(&format!("copy:{}", crate::BACKUP_DIR)))
            .collect();
        assert_eq!(copies.len(), 9, "{calls:?}");
    }

    #[test]
    fn every_file_deleted_by_the_driver_script_is_backed_up() {
        let content = crate::script_content(
            ScriptKind::D,
            Path::new(crate::DEFAULT_STUDENT_PATH),
            "Student.exe",
            true,
            false,
        );
        let backups: Vec<&str> = crate::student_backup_files()
            .iter()
            .map(|path| path.rsplit('\\').next().unwrap_or(*path))
            .collect();
        let mut checked = 0;
        for line in content.lines() {
            if let Some(name) = line.trim().strip_prefix("del /F /S ") {
                checked += 1;
                assert!(
                    backups.contains(&name.trim()),
                    "{name} is deleted but never backed up"
                );
            }
        }
        assert_eq!(checked, 9, "{content}");
    }

    #[test]
    fn restore_backups_without_screenrender_backup_still_restores_files() {
        let platform = MockPlatform {
            existing_backups: vec!["OeNetLimit.sys".into()],
            ..Default::default()
        };
        let ops = ops(platform);
        let count = match ops.restore_backups() {
            Ok(count) => count,
            Err(error) => panic!("restore failed: {error}"),
        };
        assert_eq!(count, 1);
        assert!(
            !ops.platform
                .calls()
                .iter()
                .any(|call| call.starts_with("rename:")),
            "ScreenRender was restored without a backup"
        );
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
        assert!(file_ops[0].starts_with("copy:"), "{file_ops:?}");
        assert!(
            file_ops[0].contains("ScreenRender_Helper.exe.new"),
            "{file_ops:?}"
        );
        assert!(file_ops[1].contains("ScreenRender.exe->"), "{file_ops:?}");
        assert!(
            file_ops[2].contains("ScreenRender_Helper.exe.new->"),
            "{file_ops:?}"
        );
    }

    #[test]
    fn replace_refuses_when_backup_already_exists() {
        let platform = MockPlatform {
            status: ServiceStatus::Stopped,
            helper_exists: true,
            backup_exists: true,
            ..Default::default()
        };
        let ops = ops(platform);
        let result = ops.replace_screenrender(Path::new(r"C:\tmp\ScreenRender_Helper.exe"));
        assert!(
            matches!(result, Err(ToolError::AlreadyReplaced)),
            "{result:?}"
        );
        let calls = ops.platform.calls();
        assert!(!calls.iter().any(|c| c.starts_with("copy:")), "{calls:?}");
    }

    #[test]
    fn replace_rolls_back_when_final_rename_fails() {
        let platform = MockPlatform {
            status: ServiceStatus::Stopped,
            helper_exists: true,
            fail_rename_on: RefCell::new(Some("ScreenRender_Helper.exe.new".into())),
            ..Default::default()
        };
        let ops = ops(platform);
        let result = ops.replace_screenrender(Path::new(r"C:\tmp\ScreenRender_Helper.exe"));
        assert!(result.is_err(), "{result:?}");

        let calls = ops.platform.calls();
        let renames: Vec<_> = calls
            .iter()
            .filter(|c| c.starts_with("rename:"))
            .cloned()
            .collect();
        assert!(
            renames
                .last()
                .is_some_and(|call| call.contains("ScreenRender_Y.exe->")),
            "{renames:?}"
        );
        assert!(
            calls
                .iter()
                .any(|c| c.starts_with("remove:") && c.contains("ScreenRender_Helper.exe.new")),
            "{calls:?}"
        );
    }

    #[test]
    fn replace_treats_not_found_service_as_stopped() {
        let platform = MockPlatform {
            status: ServiceStatus::NotFound,
            helper_exists: true,
            ..Default::default()
        };
        let ops = ops(platform);
        match ops.replace_screenrender(Path::new(r"C:\tmp\ScreenRender_Helper.exe")) {
            Ok(()) => {}
            Err(error) => panic!("replace failed: {error}"),
        }
    }

    #[test]
    fn restore_rolls_back_when_restoring_backup_fails() {
        let platform = MockPlatform {
            status: ServiceStatus::Stopped,
            backup_exists: true,
            original_exists: true,
            fail_rename_on: RefCell::new(Some("ScreenRender_Y.exe".into())),
            ..Default::default()
        };
        let ops = ops(platform);
        let result = ops.restore_screenrender();
        assert!(result.is_err(), "{result:?}");

        let calls = ops.platform.calls();
        let renames: Vec<_> = calls
            .iter()
            .filter(|c| c.starts_with("rename:"))
            .cloned()
            .collect();
        assert!(
            renames
                .last()
                .is_some_and(|call| call.contains("ScreenRender_Replaced.exe->")),
            "{renames:?}"
        );
    }

    #[test]
    fn restore_refuses_while_service_pending() {
        let platform = MockPlatform {
            status: ServiceStatus::Pending,
            backup_exists: true,
            original_exists: true,
            ..Default::default()
        };
        let ops = ops(platform);
        let result = ops.restore_screenrender();
        assert!(
            matches!(result, Err(ToolError::ServiceRunning("MMPC"))),
            "{result:?}"
        );
        assert!(!ops
            .platform
            .calls()
            .iter()
            .any(|c| c.starts_with("rename:")));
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
        let entry = calls
            .iter()
            .find(|c| c.starts_with("reg:"))
            .cloned()
            .unwrap_or_default();
        assert!(entry.contains(crate::STICKY_KEY_SUBKEY), "{entry}");
        assert!(!entry.contains("HKLM"), "{entry}");
        assert!(entry.contains("|Debugger|"), "{entry}");
        assert!(entry.ends_with("k.bat"), "{entry}");
    }

    #[test]
    fn sticky_key_subkey_is_relative_to_hklm() {
        assert!(crate::STICKY_KEY_SUBKEY.starts_with("SOFTWARE\\"));
        assert!(!crate::STICKY_KEY_SUBKEY.starts_with("HKLM"));
    }

    #[test]
    fn unregister_sticky_key_deletes_the_same_subkey() {
        let ops = ops(MockPlatform::default());
        match ops.unregister_sticky_key() {
            Ok(()) => {}
            Err(error) => panic!("unregister failed: {error}"),
        }
        let calls = ops.platform.calls();
        assert_eq!(calls, vec![format!("regdel:{}", crate::STICKY_KEY_SUBKEY)]);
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

    #[test]
    fn run_class_step_skips_stop_when_the_service_is_already_stopped() {
        let platform = MockPlatform {
            status: ServiceStatus::Stopped,
            ..Default::default()
        };
        let ops = ops(platform);
        let outcome = ops
            .run_class_step(ClassStep::StopService, None)
            .unwrap_or_else(|error| panic!("step failed: {error}"));
        assert!(matches!(outcome, ClassStepOutcome::Done));
        assert!(!ops
            .platform
            .calls()
            .iter()
            .any(|call| call.starts_with("service:")));
    }

    #[test]
    fn run_class_step_stops_a_running_service() {
        let platform = MockPlatform {
            status: ServiceStatus::Running,
            ..Default::default()
        };
        let ops = ops(platform);
        ops.run_class_step(ClassStep::StopService, None)
            .unwrap_or_else(|error| panic!("step failed: {error}"));
        assert!(ops
            .platform
            .calls()
            .iter()
            .any(|call| call == "service:MMPC:false"));
    }

    #[test]
    fn run_class_step_refuses_while_the_service_is_pending() {
        let platform = MockPlatform {
            status: ServiceStatus::Pending,
            ..Default::default()
        };
        let ops = ops(platform);
        let result = ops.run_class_step(ClassStep::StopService, None);
        assert!(
            matches!(result, Err(ToolError::ServiceRunning("MMPC"))),
            "{result:?}"
        );
        assert!(!ops
            .platform
            .calls()
            .iter()
            .any(|call| call.starts_with("service:")));
    }

    #[test]
    fn run_class_step_returns_the_existing_guard_pid_without_spawning_again() {
        let platform = MockPlatform::default();
        let mut ops = ops(platform);
        ops.config.net_guard_pid = Some(77);
        let outcome = ops
            .run_class_step(ClassStep::UnlockNetwork, None)
            .unwrap_or_else(|error| panic!("step failed: {error}"));
        assert!(matches!(outcome, ClassStepOutcome::GuardStarted(77)));
        assert!(!ops
            .platform
            .calls()
            .iter()
            .any(|call| call.starts_with("spawn:")));
    }

    #[test]
    fn run_class_step_skips_replace_when_a_backup_exists() {
        let platform = MockPlatform {
            backup_exists: true,
            ..Default::default()
        };
        let ops = ops(platform);
        ops.run_class_step(ClassStep::ReplaceScreenRender, None)
            .unwrap_or_else(|error| panic!("step failed: {error}"));
        assert!(!ops
            .platform
            .calls()
            .iter()
            .any(|call| call.starts_with("rename:")));
    }

    #[test]
    fn run_class_step_requires_a_helper_when_not_replaced() {
        let ops = ops(MockPlatform::default());
        let result = ops.run_class_step(ClassStep::ReplaceScreenRender, None);
        assert!(
            matches!(result, Err(ToolError::FileMissing(_))),
            "{result:?}"
        );
    }

    #[test]
    fn run_class_step_replace_fails_while_the_service_is_running() {
        let platform = MockPlatform {
            status: ServiceStatus::Running,
            helper_exists: true,
            ..Default::default()
        };
        let ops = ops(platform);
        let result = ops.run_class_step(
            ClassStep::ReplaceScreenRender,
            Some(Path::new(r"C:\tmp\ScreenRender_Helper.exe")),
        );
        assert!(
            matches!(result, Err(ToolError::ServiceRunning("MMPC"))),
            "{result:?}"
        );
    }

    #[test]
    fn run_class_step_unlock_failure_does_not_leave_a_guard() {
        let platform = MockPlatform {
            fail_service_on: Some("OeNetlimit".into()),
            ..Default::default()
        };
        let ops = ops(platform);
        let result = ops.run_class_step(ClassStep::UnlockNetwork, None);
        assert!(result.is_err(), "{result:?}");
        let pid = ops.platform.spawned.borrow()[0].1;
        assert_eq!(ops.platform.terminated.borrow().as_slice(), [pid]);
    }

    #[test]
    fn run_end_step_skips_missing_guard_and_backup() {
        let ops = ops(MockPlatform::default());
        ops.run_end_step(EndStep::StopNetworkGuard, None)
            .unwrap_or_else(|error| panic!("guard step failed: {error}"));
        ops.run_end_step(EndStep::RestoreScreenRender, None)
            .unwrap_or_else(|error| panic!("restore step failed: {error}"));
        let calls = ops.platform.calls();
        assert!(
            !calls.iter().any(|call| call.starts_with("kill:")),
            "{calls:?}"
        );
        assert!(
            !calls.iter().any(|call| call.starts_with("rename:")),
            "{calls:?}"
        );
    }

    #[test]
    fn run_end_step_stops_the_given_guard() {
        let ops = ops(MockPlatform::default());
        ops.run_end_step(EndStep::StopNetworkGuard, Some(77))
            .unwrap_or_else(|error| panic!("guard step failed: {error}"));
        assert_eq!(ops.platform.terminated.borrow().as_slice(), [77]);
    }

    #[test]
    fn run_end_step_restores_screenrender_when_a_backup_exists() {
        let platform = MockPlatform {
            backup_exists: true,
            original_exists: true,
            ..Default::default()
        };
        let ops = ops(platform);
        ops.run_end_step(EndStep::RestoreScreenRender, None)
            .unwrap_or_else(|error| panic!("restore step failed: {error}"));
        assert!(ops
            .platform
            .calls()
            .iter()
            .any(|call| call.starts_with("rename:")));
    }

    #[test]
    fn run_end_step_starts_a_stopped_service() {
        let platform = MockPlatform {
            status: ServiceStatus::Stopped,
            ..Default::default()
        };
        let ops = ops(platform);
        ops.run_end_step(EndStep::StartService, None)
            .unwrap_or_else(|error| panic!("start step failed: {error}"));
        assert!(ops
            .platform
            .calls()
            .iter()
            .any(|call| call == "service:MMPC:true"));
    }

    #[test]
    fn run_end_step_leaves_a_running_service_alone() {
        let platform = MockPlatform {
            status: ServiceStatus::Running,
            ..Default::default()
        };
        let ops = ops(platform);
        ops.run_end_step(EndStep::StartService, None)
            .unwrap_or_else(|error| panic!("start step failed: {error}"));
        assert!(!ops
            .platform
            .calls()
            .iter()
            .any(|call| call.starts_with("service:")));
    }

    #[test]
    fn run_end_step_refuses_to_start_a_pending_service() {
        let platform = MockPlatform {
            status: ServiceStatus::Pending,
            ..Default::default()
        };
        let ops = ops(platform);
        let result = ops.run_end_step(EndStep::StartService, None);
        assert!(
            matches!(result, Err(ToolError::ServiceRunning("MMPC"))),
            "{result:?}"
        );
        assert!(!ops
            .platform
            .calls()
            .iter()
            .any(|call| call.starts_with("service:")));
    }

    #[test]
    fn restore_student_resumes_when_running_and_starts_when_missing() {
        let running = ops(MockPlatform {
            student_running: true,
            ..Default::default()
        });
        running
            .restore_student()
            .unwrap_or_else(|error| panic!("resume failed: {error}"));
        assert!(running
            .platform
            .calls()
            .iter()
            .any(|call| call == "resume:Student.exe"));

        let missing = ops(MockPlatform {
            student_running: false,
            ..Default::default()
        });
        missing
            .restore_student()
            .unwrap_or_else(|error| panic!("start failed: {error}"));
        assert_eq!(missing.platform.started_processes.borrow().len(), 1);
    }
}
