use eframe::egui;
use toolbox_core::Ops;
use toolbox_sys::WinPlatform;

use crate::state::AppState;

pub fn ui(ui: &mut egui::Ui, _state: &mut AppState, _ops: &Ops<WinPlatform>) {
    ui.heading("关于");
    ui.separator();
    ui.label("此工具箱在 GitHub 上发布");
    ui.label("愿我们的电脑课都不再无聊~🥳");
    ui.hyperlink_to(
        "打开工具箱 GitHub 页",
        "https://github.com/ZiHaoSaMa66/OsEasy-ToolBox",
    );
}
