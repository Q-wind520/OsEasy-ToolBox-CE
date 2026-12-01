use std::path::PathBuf;

use eframe::egui;
use toolbox_core::{default_config_path, parse_yiyan, pick_yiyan, Ops};
use toolbox_sys::WinPlatform;

use crate::state::{AppState, UiMessage};

thread_local! {
    static LIGHT_THEME: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    static OPACITY: std::cell::Cell<f32> = const { std::cell::Cell::new(0.6) };
}

fn pick_file(filter: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(filter, &[filter])
        .pick_file()
}

pub fn ui(ui: &mut egui::Ui, state: &mut AppState, ops: &mut Ops<WinPlatform>) {
    ui.heading("外观");
    ui.separator();

    let mut light = LIGHT_THEME.with(|cell| cell.get());
    if ui.checkbox(&mut light, "亮色主题").changed() {
        LIGHT_THEME.with(|cell| cell.set(light));
        let visuals = if light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        ui.ctx().set_visuals(visuals);
    }

    let mut opacity = OPACITY.with(|cell| cell.get());
    ui.add(egui::Slider::new(&mut opacity, 0.0..=1.0).text("背景不透明度"));
    OPACITY.with(|cell| cell.set(opacity));

    if ui.button("加载外部一言文件").clicked() {
        if let Some(path) = pick_file("txt") {
            ops.config.yiyan_path = Some(path);
            save(ops, state);
        }
    }
    if ui.button("更换显示字体").clicked() {
        if let Some(path) = pick_file("ttf") {
            ops.config.font_path = Some(path);
            save(ops, state);
        }
    }
    if ui.button("更换背景图片").clicked() {
        if let Some(path) = pick_file("png") {
            ops.config.bg_path = Some(path);
            save(ops, state);
        }
    }
    if ui.button("清除历史路径记忆").clicked() {
        ops.config.yiyan_path = None;
        ops.config.font_path = None;
        ops.config.bg_path = None;
        save(ops, state);
    }

    if let Some(path) = &ops.config.yiyan_path {
        match std::fs::read_to_string(path) {
            Ok(text) => {
                let lines = parse_yiyan(&text);
                if let Some(line) = pick_yiyan(&lines, 0) {
                    ui.label(line);
                }
            }
            Err(_) => {
                ui.label("一言文件读取失败");
            }
        }
    }
}

fn save(ops: &Ops<WinPlatform>, state: &mut AppState) {
    match ops.config.save(default_config_path()) {
        Ok(()) => state.push_message(UiMessage::Toast("外观设置已保存".into())),
        Err(error) => state.push_message(UiMessage::Error(error)),
    }
}
