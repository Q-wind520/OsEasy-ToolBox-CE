pub mod about;
pub mod appearance;
pub mod broadcast;
pub mod command;
pub mod dll;
pub mod other;
pub mod process;

use toolbox_core::{Result, ServiceStatus};

use crate::state::{AppState, UiMessage};

pub fn service_label(status: ServiceStatus) -> &'static str {
    match status {
        ServiceStatus::Running => "正在运行",
        ServiceStatus::Stopped => "未运行",
        ServiceStatus::NotFound => "未知",
    }
}

pub fn replace_status_label(installed: bool) -> &'static str {
    if installed {
        "已替换"
    } else {
        "未替换"
    }
}

pub(crate) fn report(state: &mut AppState, outcome: Result<()>) {
    match outcome {
        Ok(()) => state.push_message(UiMessage::Toast("操作成功".into())),
        Err(error) => state.push_message(UiMessage::Error(error)),
    }
}

#[cfg(test)]
mod tests {
    use toolbox_core::ServiceStatus;

    use crate::pages::{replace_status_label, service_label};

    #[test]
    fn service_status_has_expected_labels() {
        assert_eq!(service_label(ServiceStatus::Running), "正在运行");
        assert_eq!(service_label(ServiceStatus::Stopped), "未运行");
        assert_eq!(service_label(ServiceStatus::NotFound), "未知");
    }

    #[test]
    fn replace_status_has_expected_labels() {
        assert_eq!(replace_status_label(true), "已替换");
        assert_eq!(replace_status_label(false), "未替换");
    }
}
