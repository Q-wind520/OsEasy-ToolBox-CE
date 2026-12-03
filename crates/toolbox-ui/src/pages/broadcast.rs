use crate::pages::replace_status_label;
use crate::state::{AppState, UiMessage};
use iced::widget::{button, column, text, Row};
use iced::Element;

pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const VK_X: u32 = 0x58;
pub const VK_F: u32 = 0x46;
pub const VK_K: u32 = 0x4B;
pub const VK_U: u32 = 0x55;

pub const HOTKEYS: [(u32, u32, u32, &str); 4] = [
    (1, MOD_ALT, VK_X, "Alt+X 截图"),
    (2, MOD_CONTROL | MOD_ALT, VK_F, "Ctrl+Alt+F 全屏广播"),
    (3, MOD_ALT, VK_K, "Alt+K 杀广播进程"),
    (4, MOD_ALT, VK_U, "Alt+U 窗口广播"),
];

pub fn view(state: &AppState) -> Element<'_, UiMessage> {
    let hotkey_buttons: Vec<Element<'_, UiMessage>> = HOTKEYS
        .iter()
        .map(|(id, mods, vk, label)| {
            button(*label)
                .on_press(UiMessage::RegisterHotkey {
                    id: *id,
                    mods: *mods,
                    vk: *vk,
                })
                .into()
        })
        .collect();

    column![
        text("广播管理").size(20),
        text(format!(
            "替换程序状态：{}",
            replace_status_label(state.replace_installed)
        )),
        button("替换 ScreenRender 为拦截程序").on_press(UiMessage::ReplaceScreenRender),
        button("还原原始 ScreenRender").on_press(UiMessage::RestoreScreenRender),
        button("读取已拦截的命令").on_press(UiMessage::ReadInterceptedCommand),
        text("全局热键"),
        Row::with_children(hotkey_buttons).spacing(8),
    ]
    .spacing(8)
    .into()
}

#[cfg(test)]
mod tests {
    use crate::pages::broadcast::{HOTKEYS, MOD_ALT, MOD_CONTROL, VK_F, VK_K, VK_U, VK_X};

    #[test]
    fn the_four_hotkeys_have_distinct_ids_and_the_expected_bindings() {
        assert_eq!(
            HOTKEYS,
            [
                (1, MOD_ALT, VK_X, "Alt+X 截图"),
                (2, MOD_CONTROL | MOD_ALT, VK_F, "Ctrl+Alt+F 全屏广播"),
                (3, MOD_ALT, VK_K, "Alt+K 杀广播进程"),
                (4, MOD_ALT, VK_U, "Alt+U 窗口广播"),
            ]
        );
        assert_eq!(HOTKEYS.map(|(id, _, _, _)| id), [1, 2, 3, 4]);
    }
}
