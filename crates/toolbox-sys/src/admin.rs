use toolbox_core::Result;
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::UI::Shell::{IsUserAnAdmin, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOW;

pub fn is_admin() -> bool {
    // SAFETY: IsUserAnAdmin 不接受参数，shell32 在 Windows 上始终可用。
    unsafe { IsUserAnAdmin().as_bool() }
}

pub fn elevate() -> Result<()> {
    let exe = std::env::current_exe()?;
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| format!("\"{}\"", a.to_string_lossy()))
        .collect();
    let operation = HSTRING::from("runas");
    let file = HSTRING::from(exe.to_string_lossy().as_ref());
    let parameters = HSTRING::from(args.join(" "));
    // SAFETY: ShellExecuteW 的字符串参数均为有效的 HSTRING 或 null，句柄返回后不解引用。
    let result = unsafe {
        ShellExecuteW(
            None,
            &operation,
            &file,
            &parameters,
            PCWSTR::null(),
            SW_SHOW,
        )
    };
    if result.0 as isize <= 32 {
        return Err(toolbox_core::ToolError::Win32 {
            op: "ShellExecuteW",
            code: result.0 as i32,
        });
    }
    Ok(())
}
