use crate::state::{AppState, UiMessage};
use iced::Element;

pub fn dll_button_labels() -> [&'static str; 5] {
    [
        "关闭USB管控",
        "启动USB管控",
        "查询USB管控状态",
        "开启网络管控",
        "关闭网络管控",
    ]
}

pub fn view(_state: &AppState) -> Element<'_, UiMessage> {
    let buttons: Vec<Element<'_, UiMessage>> = dll_button_labels()
        .into_iter()
        .enumerate()
        .map(|(index, label)| {
            iced::widget::button(label)
                .on_press(UiMessage::CallDll(index))
                .into()
        })
        .collect();

    iced::widget::column![
        iced::widget::text("DLL工具").size(20),
        iced::widget::text("仅允许以下固定调用，不接受自定义签名。"),
        iced::widget::Column::with_children(buttons).spacing(8),
    ]
    .spacing(8)
    .into()
}

#[cfg(test)]
mod tests {
    use toolbox_sys::dll::dll_functions;

    use crate::pages::dll::dll_button_labels;

    #[test]
    fn button_labels_match_the_five_fixed_calls() {
        assert_eq!(
            dll_button_labels(),
            [
                "关闭USB管控",
                "启动USB管控",
                "查询USB管控状态",
                "开启网络管控",
                "关闭网络管控"
            ]
        );
        assert_eq!(dll_button_labels().len(), dll_functions().len());
    }
}
