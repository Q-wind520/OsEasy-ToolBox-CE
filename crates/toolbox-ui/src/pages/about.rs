use crate::state::UiMessage;
use iced::widget::{button, column, text};
use iced::Element;

pub fn view() -> Element<'static, UiMessage> {
    column![
        text("关于").size(20),
        text("此工具箱在 GitHub 上发布"),
        text("愿我们的电脑课都不再无聊~🥳"),
        button("打开工具箱 GitHub 页").on_press(UiMessage::OpenGithub),
    ]
    .spacing(8)
    .into()
}
