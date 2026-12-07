use std::path::Path;
use std::process::Command;

use toolbox_core::Result;

pub fn build_script_command(path: &Path) -> Command {
    let mut command = Command::new("cmd");
    command.args(["/C", &path.to_string_lossy()]);
    command
}

/// Starts a script without waiting for it, so an endless loop such as
/// `net.bat` cannot block the UI thread. Returns the `cmd.exe` process id.
pub fn spawn_script(path: &Path) -> Result<u32> {
    use std::os::windows::process::CommandExt;

    // Keep the helper console out of the user's way; the script itself still
    // runs taskkill and sc normally.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let child = build_script_command(path)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()?;
    Ok(child.id())
}
