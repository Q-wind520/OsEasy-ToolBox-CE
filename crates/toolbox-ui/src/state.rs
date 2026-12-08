use std::path::PathBuf;

use toolbox_core::{
    ClassOptions, ClassRun, ClassStep, ClassStepOutcome, Config, EndRun, EndStep, ServiceStatus,
};

pub const MAX_LOG_LINES: usize = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    Home,
    Advanced,
}

#[derive(Debug, Clone)]
pub enum UiMessage {
    Toast(String),
    Error(String),
    SelectTab(usize),
    DismissToast,
    ToggleLogs,
    ClearLogs,
    // 上课首页
    ShowHome,
    ShowAdvanced,
    ToggleClassOption(ClassStep, bool),
    StartClass,
    EndClass,
    ClassStepFinished {
        step: ClassStep,
        outcome: std::result::Result<ClassStepOutcome, String>,
    },
    EndStepFinished {
        step: EndStep,
        outcome: std::result::Result<(), String>,
    },
    // 进程管理
    QueryServiceStatus,
    ToggleService,
    ServiceToggled(std::result::Result<ServiceStatus, String>),
    SuspendStudent,
    ResumeStudent,
    StartStudent,
    RegisterStickyKey,
    UnregisterStickyKey,
    Screenshot,
    RunDaemon,
    // 其他管理
    DeleteScripts,
    DeleteDriver,
    StopNetworkService,
    NetworkGuardStarted(std::result::Result<u32, String>),
    StopUsbService,
    RestoreBackups,
    RegisterV2Key,
    // 广播管理
    ReplaceScreenRender,
    RestoreScreenRender,
    ReadInterceptedCommand,
    RegisterHotkey {
        id: u32,
        mods: u32,
        vk: u32,
    },
    // DLL 工具
    CallDll(usize),
    // 广播命令
    TeacherIpChanged(String),
    FullCommandChanged(String),
    GenerateCommand,
    SaveFullCommand,
    AutoReplaceLocalIp,
    ExtractCommandFromLog,
    CopyCommand,
    // 外观
    ThemeChanged(bool),
    OpacityChanged(f32),
    OpacityReleased,
    PickFont,
    PickBackground,
    ClearAppearance,
    // Autodesk
    ConfirmAutodeskRename(bool),
    // 关于
    OpenGithub,
}

pub struct AppState {
    pub toast: Option<String>,
    pub confirm_autodesk_rename: bool,
    pub teacher_ip: String,
    pub full_command: String,
    pub logs: Vec<String>,
    pub theme_light: bool,
    pub bg_opacity: f32,
    pub font_path: Option<PathBuf>,
    pub bg_path: Option<PathBuf>,
    pub replace_installed: bool,
    pub logs_open: bool,
    pub daemon_pid: Option<u32>,
    pub net_guard_pid: Option<u32>,
    pub view: ViewMode,
    pub class_options: ClassOptions,
    pub class_active: bool,
    pub class_run: Option<ClassRun>,
    pub end_run: Option<EndRun>,
    pub class_error: Option<String>,
}

impl AppState {
    pub fn new(logs: Vec<String>, config: &Config) -> Self {
        let mut state = Self {
            toast: None,
            confirm_autodesk_rename: false,
            teacher_ip: String::new(),
            full_command: String::new(),
            logs,
            theme_light: config.theme_light,
            bg_opacity: config.bg_opacity.clamp(0.0, 1.0),
            font_path: config.font_path.clone(),
            bg_path: config.bg_path.clone(),
            replace_installed: false,
            logs_open: false,
            daemon_pid: config.daemon_pid,
            net_guard_pid: config.net_guard_pid,
            view: ViewMode::Home,
            class_options: config.class_options,
            class_active: config.class_active,
            class_run: None,
            end_run: None,
            class_error: None,
        };
        state.trim_logs();
        state
    }

    pub fn push_log(&mut self, line: String) {
        self.logs.push(line);
        self.trim_logs();
    }

    pub fn clear_logs(&mut self) {
        self.logs.clear();
    }

    pub fn toggle_logs(&mut self) {
        self.logs_open = !self.logs_open;
    }

    pub fn set_replace_installed(&mut self, installed: bool) {
        self.replace_installed = installed;
    }

    pub fn push_message(&mut self, message: UiMessage) {
        let text = match message {
            UiMessage::Toast(text) => text,
            UiMessage::Error(text) => text,
            _ => return,
        };
        self.push_log(text.clone());
        self.toast = Some(text);
    }

    pub fn confirm_autodesk(&mut self, confirmed: bool) {
        self.confirm_autodesk_rename = confirmed;
        if confirmed {
            self.toast = None;
        }
    }

    /// The current start run stopped on a step and waits for a retry.
    pub fn class_step_failed(&self) -> bool {
        self.class_run
            .as_ref()
            .is_some_and(|run| run.failed_step().is_some())
    }

    /// The current end run stopped on a step and waits for a retry.
    pub fn end_step_failed(&self) -> bool {
        self.end_run
            .as_ref()
            .is_some_and(|run| run.failed_step().is_some())
    }

    /// A start run was dispatched and has not finished (failed counts too).
    pub fn class_running(&self) -> bool {
        self.class_run.as_ref().is_some_and(|run| !run.finished())
    }

    /// A start step is executing right now, without a failure to retry.
    pub fn start_in_flight(&self) -> bool {
        self.class_run
            .as_ref()
            .is_some_and(|run| !run.finished() && run.failed_step().is_none())
    }

    fn trim_logs(&mut self) {
        if self.logs.len() > MAX_LOG_LINES {
            let excess = self.logs.len() - MAX_LOG_LINES;
            self.logs.drain(0..excess);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use toolbox_core::{ClassOptions, ClassRun, ClassStep, Config, EndRun, EndStep};

    use crate::state::{AppState, UiMessage, MAX_LOG_LINES};

    fn state() -> AppState {
        AppState::new(vec![], &Config::default())
    }

    #[test]
    fn state_starts_from_the_saved_config() {
        let config = Config {
            theme_light: false,
            bg_opacity: 0.25,
            font_path: Some(PathBuf::from(r"C:\fonts\test.ttf")),
            bg_path: Some(PathBuf::from(r"C:\images\test.png")),
            daemon_pid: Some(7),
            net_guard_pid: Some(8),
            class_options: ClassOptions {
                unlock_network: false,
                ..Default::default()
            },
            class_active: true,
            ..Default::default()
        };
        let state = AppState::new(vec![], &config);
        assert!(!state.theme_light);
        assert!((state.bg_opacity - 0.25).abs() < f32::EPSILON);
        assert_eq!(state.daemon_pid, Some(7));
        assert_eq!(state.net_guard_pid, Some(8));
        assert!(!state.class_options.unlock_network);
        assert!(state.class_active);
        assert_eq!(
            state.font_path.as_deref(),
            Some(std::path::Path::new(r"C:\fonts\test.ttf"))
        );
        assert_eq!(
            state.bg_path.as_deref(),
            Some(std::path::Path::new(r"C:\images\test.png"))
        );
    }

    #[test]
    fn toast_message_is_stored() {
        let mut state = state();
        state.push_message(UiMessage::Toast("ok".into()));
        assert_eq!(state.toast.as_deref(), Some("ok"));
    }

    #[test]
    fn messages_and_initial_lines_are_kept_in_log() {
        let mut state = AppState::new(vec!["启动".into()], &Config::default());
        state.push_message(UiMessage::Toast("保存完成".into()));
        state.push_log("提权请求".into());
        assert_eq!(state.logs, vec!["启动", "保存完成", "提权请求"]);
    }

    #[test]
    fn error_message_shows_offending_text() {
        let mut state = state();
        state.push_message(UiMessage::Error("坏命令".into()));
        assert!(state.toast.as_deref().unwrap_or("").contains("坏命令"));
    }

    #[test]
    fn confirming_autodesk_rename_clears_toast() {
        let mut state = state();
        state.push_message(UiMessage::Toast("上一条".into()));
        state.confirm_autodesk(true);
        assert!(state.confirm_autodesk_rename);
        assert_eq!(state.toast, None);
    }

    #[test]
    fn logs_are_capped_at_the_limit() {
        let mut state = state();
        for index in 0..(MAX_LOG_LINES + 5) {
            state.push_log(format!("line {index}"));
        }
        assert_eq!(state.logs.len(), MAX_LOG_LINES);
        assert_eq!(state.logs.first().map(String::as_str), Some("line 5"));
        assert_eq!(
            state.logs.last().map(String::as_str),
            Some(format!("line {}", MAX_LOG_LINES + 4).as_str())
        );
    }

    #[test]
    fn clear_logs_removes_every_line() {
        let mut state = AppState::new(vec!["启动".into()], &Config::default());
        state.clear_logs();
        assert!(state.logs.is_empty());
    }

    #[test]
    fn logs_start_closed_and_toggle() {
        let mut state = state();
        assert!(!state.logs_open);
        state.toggle_logs();
        assert!(state.logs_open);
        state.toggle_logs();
        assert!(!state.logs_open);
    }

    #[test]
    fn class_run_flags_separate_running_from_failed() {
        let mut state = state();
        assert!(!state.class_running());
        assert!(!state.start_in_flight());
        assert!(!state.class_step_failed());

        let mut run = ClassRun::new(vec![ClassStep::StopService]);
        run.begin_current();
        state.class_run = Some(run);
        assert!(state.class_running());
        assert!(state.start_in_flight());
        assert!(!state.class_step_failed());

        if let Some(run) = state.class_run.as_mut() {
            run.fail_current();
        }
        assert!(state.class_running());
        assert!(!state.start_in_flight());
        assert!(state.class_step_failed());
    }

    #[test]
    fn end_run_flags_report_a_failed_retry() {
        let mut state = state();
        assert!(!state.end_step_failed());
        let mut run = EndRun::new(vec![EndStep::RestoreStudent]);
        run.begin_current();
        state.end_run = Some(run);
        assert!(!state.end_step_failed());
        if let Some(run) = state.end_run.as_mut() {
            run.fail_current();
        }
        assert!(state.end_step_failed());
    }
}
