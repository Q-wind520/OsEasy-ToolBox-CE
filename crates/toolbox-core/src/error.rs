use std::fmt;

#[derive(Debug)]
pub enum ToolError {
    Win32 { op: &'static str, code: i32 },
    Io(std::io::Error),
    Json(serde_json::Error),
    InvalidCommand(String),
    InvalidIp(String),
    StudentPathNotFound,
    UnknownVersion,
    ServiceRunning(&'static str),
    Timeout(&'static str),
    FileMissing(String),
    AlreadyReplaced,
    Cancelled,
}

pub type Result<T> = std::result::Result<T, ToolError>;

impl fmt::Display for ToolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Win32 { op, code } => write!(f, "Win32 调用 {op} 失败，错误码 {code}"),
            Self::Io(e) => write!(f, "IO 错误: {e}"),
            Self::Json(e) => write!(f, "JSON 错误: {e}"),
            Self::InvalidCommand(s) => write!(f, "广播命令格式错误: {s}"),
            Self::InvalidIp(s) => write!(f, "IP 地址无效: {s}"),
            Self::StudentPathNotFound => write!(f, "未找到学生端路径"),
            Self::UnknownVersion => write!(f, "未知学生端版本"),
            Self::ServiceRunning(name) => {
                write!(f, "服务 {name} 仍在运行或正在切换，请先停止并等待完成")
            }
            Self::Timeout(op) => write!(f, "等待超时：{op}"),
            Self::FileMissing(path) => write!(f, "文件不存在：{path}"),
            Self::AlreadyReplaced => write!(f, "ScreenRender 已经替换过，请先还原"),
            Self::Cancelled => write!(f, "操作已取消"),
        }
    }
}

impl std::error::Error for ToolError {}

impl From<std::io::Error> for ToolError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for ToolError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

#[cfg(test)]
mod tests {
    use crate::ToolError;

    #[test]
    fn win32_error_display_contains_operation_and_code() {
        let err = ToolError::Win32 {
            op: "sc stop MMPC",
            code: 5,
        };
        let text = err.to_string();
        assert!(text.contains("sc stop MMPC"), "{text}");
        assert!(text.contains('5'), "{text}");
    }

    #[test]
    fn invalid_command_display_contains_offending_input() {
        let err = ToolError::InvalidCommand("x".into());
        assert!(err.to_string().contains('x'));
    }
}
