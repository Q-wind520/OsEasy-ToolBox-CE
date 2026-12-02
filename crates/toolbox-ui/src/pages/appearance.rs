use std::path::PathBuf;

use eframe::egui;
use toolbox_core::{default_config_path, Ops};
use toolbox_sys::WinPlatform;

use crate::state::{AppState, UiMessage};

fn pick_file(filter: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(filter, &[filter])
        .pick_file()
}

pub fn ui(ui: &mut egui::Ui, state: &mut AppState, ops: &mut Ops<WinPlatform>) {
    ui.heading("外观");
    ui.separator();

    if ui
        .checkbox(&mut ops.config.theme_light, "亮色主题")
        .changed()
    {
        let visuals = if ops.config.theme_light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        ui.ctx().set_visuals(visuals);
        save(ops, state);
    }

    if ui
        .add(egui::Slider::new(&mut ops.config.bg_opacity, 0.0..=1.0).text("背景不透明度"))
        .changed()
    {
        save(ops, state);
    }

    if ui.button("更换显示字体").clicked() {
        if let Some(path) = pick_file("ttf") {
            match crate::theme::install_font(ui.ctx(), &path) {
                Ok(()) => {
                    ops.config.font_path = Some(path);
                    save(ops, state);
                }
                Err(error) => {
                    state.push_message(UiMessage::Toast(format!("字体加载失败：{error}")))
                }
            }
        }
    }
    if ui.button("更换背景图片").clicked() {
        if let Some(path) = pick_file("png") {
            ops.config.bg_path = Some(path);
            save(ops, state);
        }
    }
    if ui.button("清除历史路径记忆").clicked() {
        crate::theme::reset_font(ui.ctx());
        ops.config.font_path = None;
        ops.config.bg_path = None;
        save(ops, state);
    }
}

fn save(ops: &Ops<WinPlatform>, state: &mut AppState) {
    match ops.config.save(default_config_path()) {
        Ok(()) => state.push_message(UiMessage::Toast("外观设置已保存".into())),
        Err(error) => state.push_message(UiMessage::Error(error)),
    }
}
