use std::path::Path;
use std::process::Command;

use toolbox_core::{Result, ToolError};

pub fn build_script_command(path: &Path) -> Command {
    let mut command = Command::new("cmd");
    command.args(["/C", &path.to_string_lossy()]);
    command
}

pub fn run_script(path: &Path) -> Result<()> {
    let status = build_script_command(path).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(ToolError::Win32 {
            op: "run_script",
            code: status.code().unwrap_or(-1),
        })
    }
}
