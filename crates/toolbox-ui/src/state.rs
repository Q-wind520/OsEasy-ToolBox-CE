use std::sync::mpsc::Receiver;

use toolbox_core::ToolError;

pub enum UiMessage {
    Toast(String),
    Error(ToolError),
}

pub struct AppState {
    pub toast: Option<String>,
    pub confirm_autodesk_rename: bool,
    pub teacher_ip: String,
    pub full_command: String,
    pub logs: Vec<String>,
    pub rx: Receiver<UiMessage>,
}

impl AppState {
    pub fn new(rx: Receiver<UiMessage>, initial_logs: Vec<String>) -> Self {
        Self {
            toast: None,
            confirm_autodesk_rename: false,
            teacher_ip: String::new(),
            full_command: String::new(),
            logs: initial_logs,
            rx,
        }
    }

    pub fn push_log(&mut self, line: String) {
        self.logs.push(line);
    }

    pub fn push_message(&mut self, message: UiMessage) {
        let text = match message {
            UiMessage::Toast(text) => text,
            UiMessage::Error(error) => error.to_string(),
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

    pub fn drain_messages(&mut self) {
        while let Ok(message) = self.rx.try_recv() {
            self.push_message(message);
        }
    }
}

#[cfg(test)]
mod tests {
    use toolbox_core::ToolError;

    use crate::state::{AppState, UiMessage};

    fn state() -> AppState {
        let (_tx, rx) = std::sync::mpsc::channel();
        AppState::new(rx, vec![])
    }

    #[test]
    fn toast_message_is_stored() {
        let mut state = state();
        state.push_message(UiMessage::Toast("ok".into()));
        assert_eq!(state.toast.as_deref(), Some("ok"));
    }

    #[test]
    fn messages_and_initial_lines_are_kept_in_log() {
        let (_tx, rx) = std::sync::mpsc::channel();
        let mut state = AppState::new(rx, vec!["启动".into()]);
        state.push_message(UiMessage::Toast("保存完成".into()));
        state.push_log("提权请求".into());
        assert_eq!(state.logs, vec!["启动", "保存完成", "提权请求"]);
    }

    #[test]
    fn error_message_shows_offending_text() {
        let mut state = state();
        state.push_message(UiMessage::Error(ToolError::InvalidCommand("坏命令".into())));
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
}
