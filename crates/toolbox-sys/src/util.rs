use toolbox_core::ToolError;

pub(crate) fn map_win32(op: &'static str, error: windows::core::Error) -> ToolError {
    ToolError::Win32 {
        op,
        code: error.code().0,
    }
}
