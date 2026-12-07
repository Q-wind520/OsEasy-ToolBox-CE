use crate::state::{AppState, UiMessage};
use iced::Element;

pub fn view(state: &AppState) -> Element<'_, UiMessage> {
    let network = if state.net_guard_pid.is_some() {
        "停止网络管控后台守护"
    } else {
        "停止网络管控服务（不可逆）"
    };
    iced::widget::column![
        iced::widget::text("其他管理").size(20),
        iced::widget::button("删除生成的脚本文件").on_press(UiMessage::DeleteScripts),
        iced::widget::button("删除键盘锁驱动与控屏程序（先备份到 C:\\Backups）")
            .on_press(UiMessage::DeleteDriver),
        iced::widget::button(network).on_press(UiMessage::StopNetworkService),
        iced::widget::button("关闭 USB 管控服务（5 秒后自动重启）")
            .on_press(UiMessage::StopUsbService),
        iced::widget::button("恢复所有备份文件").on_press(UiMessage::RestoreBackups),
        iced::widget::button("注册 V2 击杀脚本").on_press(UiMessage::RegisterV2Key),
    ]
    .spacing(8)
    .into()
}
