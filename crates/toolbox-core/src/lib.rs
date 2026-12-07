#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]

pub mod broadcast;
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

pub use broadcast::{intercept, parse_log_file, BroadcastCommand, TEMPLATE};
pub use config::{default_config_path, Config, DEFAULT_STUDENT_PATH};
pub use error::{Result, ToolError};
pub use ops::Ops;
pub use platform::{DllFunc, DllResult, Platform, ServiceStatus};
pub use scripts::{script_content, script_file_name, script_names, ScriptKind, SCRIPT_DIR};
pub use student::{default_student_paths, guess_version};
