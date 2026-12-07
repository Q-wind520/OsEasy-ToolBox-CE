use crate::state::{AppState, UiMessage};
use iced::Element;

pub fn view(state: &AppState) -> Element<'_, UiMessage> {
    let daemon = if state.daemon_pid.is_some() {
        "停止守护进程"
    } else {
        "启用守护进程"
    };
    iced::widget::column![
        iced::widget::text("进程管理").size(24),
        iced::widget::button("查询根服务状态").on_press(UiMessage::QueryServiceStatus),
        iced::widget::button("开/关学生端根服务").on_press(UiMessage::ToggleService),
        iced::widget::button("挂起学生端").on_press(UiMessage::SuspendStudent),
        iced::widget::button("恢复学生端").on_press(UiMessage::ResumeStudent),
        iced::widget::button("启动学生端").on_press(UiMessage::StartStudent),
        iced::widget::button("注册粘滞键替换").on_press(UiMessage::RegisterStickyKey),
        iced::widget::button("取消粘滞键替换").on_press(UiMessage::UnregisterStickyKey),
        iced::widget::button("Alt+X 屏幕截图").on_press(UiMessage::Screenshot),
        iced::widget::button(daemon).on_press(UiMessage::RunDaemon),
    ]
    .spacing(8)
    .into()
}
