#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]

pub mod broadcast;
pub mod class;
pub mod config;
pub mod error;
pub mod ops;
pub mod platform;
pub mod scripts;
pub mod student;

/// Sticky-key hijack target, relative to `HKEY_LOCAL_MACHINE`. The Win32
/// registry APIs take the subkey without the `HKLM\` prefix.
pub const STICKY_KEY_SUBKEY: &str =
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\sethc.exe";

/// Directory the old Python tool used for its backups; kept so an existing
/// installation can still restore files backed up before this rewrite.
pub const BACKUP_DIR: &str = r"C:\Backups";

/// Student files the deletion script removes. Backed up before the script runs
/// and restored by [`Ops::restore_backups`].
pub fn student_backup_files() -> [&'static str; 9] {
    [
        "OeNetLimitSetup.exe",
        "OeNetLimit.sys",
        "OeNetLimit.inf",
        "oenetlimitx64.cat",
        "LockKeyboard.dll",
        "LoadDriver.exe",
        "BlackSlient.exe",
        "MultiClient.exe",
        "x86\\LISSNetInfoSniffer.exe",
    ]
}

pub use broadcast::{intercept, parse_log_file, BroadcastCommand, TEMPLATE};
pub use class::{
    end_steps, start_steps, ClassOptions, ClassRun, ClassSnapshot, ClassStep, EndRun, EndStep, Run,
    StepState,
};
pub use config::{default_config_path, quarantine_config, Config, DEFAULT_STUDENT_PATH};
pub use error::{Result, ToolError};
pub use ops::{ClassStepOutcome, Ops};
pub use platform::{DllFunc, DllResult, Platform, ServiceStatus};
pub use scripts::{script_content, script_file_name, script_names, ScriptKind, SCRIPT_DIR};
pub use student::{default_student_paths, guess_version};
