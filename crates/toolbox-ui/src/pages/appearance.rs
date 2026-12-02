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
        ui.ctx().set_theme(if ops.config.theme_light {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        });
        ui.ctx().set_visuals(visuals);
        save(ops, state, default_config_path());
    }

    if ui
        .add(egui::Slider::new(&mut ops.config.bg_opacity, 0.0..=1.0).text("背景不透明度"))
        .changed()
    {
        save(ops, state, default_config_path());
    }

    if ui.button("更换显示字体").clicked() {
        if let Some(path) = pick_file("ttf") {
            match crate::theme::install_font(ui.ctx(), &path) {
                Ok(()) => {
                    ops.config.font_path = Some(path);
                    save(ops, state, default_config_path());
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
            save(ops, state, default_config_path());
        }
    }
    if ui.button("清除历史路径记忆").clicked() {
        crate::theme::reset_font(ui.ctx());
        ops.config.font_path = None;
        ops.config.bg_path = None;
        save(ops, state, default_config_path());
    }
}

fn save(ops: &Ops<WinPlatform>, state: &mut AppState, path: &std::path::Path) {
    if let Err(error) = ops.config.save(path) {
        state.push_message(UiMessage::Error(error));
    }
}

#[cfg(test)]
mod tests {
    use toolbox_core::{Config, Ops};
    use toolbox_sys::WinPlatform;

    use crate::state::AppState;

    #[test]
    fn successful_save_does_not_show_a_toast() {
        let (_tx, rx) = std::sync::mpsc::channel();
        let mut state = AppState::new(rx, vec![]);
        let ops = Ops {
            platform: WinPlatform,
            config: Config::default(),
        };
        let path = std::env::temp_dir().join("os-easy-toolbox-silent-save.json");
        let _ = std::fs::remove_file(&path);
        super::save(&ops, &mut state, &path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(state.toast, None);
    }
}
