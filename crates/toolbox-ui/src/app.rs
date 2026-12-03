use std::path::Path;

use eframe::egui;
use toolbox_core::{Config, Ops, Platform};
use toolbox_sys::WinPlatform;

use crate::state::AppState;

const TABS: [&str; 7] = [
    "进程管理",
    "其他管理",
    "广播管理",
    "广播命令",
    "DLL工具",
    "外观",
    "关于",
];

const AUTODESK_DLL: &str = r"C:\Program Files\Autodesk\Autodesk Sync\AdSyncNamespace.dll";

pub struct ToolboxApp {
    state: AppState,
    ops: Ops<WinPlatform>,
    selected: usize,
    bg_texture: Option<egui::TextureHandle>,
    bg_texture_path: Option<std::path::PathBuf>,
    font_path_applied: Option<std::path::PathBuf>,
}

impl ToolboxApp {
    pub fn new(state: AppState, config: Config, platform: WinPlatform) -> Self {
        Self {
            state,
            ops: Ops { platform, config },
            selected: 0,
            bg_texture: None,
            bg_texture_path: None,
            font_path_applied: None,
        }
    }

    fn sync_font(&mut self, ctx: &egui::Context) {
        let wanted = self.ops.config.font_path.clone();
        if wanted == self.font_path_applied {
            return;
        }
        self.font_path_applied = wanted.clone();
        match &wanted {
            Some(path) => {
                if let Err(error) = crate::theme::install_font(ctx, path) {
                    self.state.push_message(crate::state::UiMessage::Error(
                        toolbox_core::ToolError::InvalidCommand(format!("字体加载失败：{error}")),
                    ));
                }
            }
            None => crate::theme::reset_font(ctx),
        }
    }

    fn sync_background(&mut self, ctx: &egui::Context) {
        let wanted = self.ops.config.bg_path.clone();
        if wanted == self.bg_texture_path {
            return;
        }
        self.bg_texture_path = wanted.clone();
        self.bg_texture = match &wanted {
            Some(path) => match crate::theme::load_texture(ctx, path) {
                Ok(texture) => Some(texture),
                Err(error) => {
                    self.state.push_message(crate::state::UiMessage::Error(
                        toolbox_core::ToolError::InvalidCommand(format!(
                            "背景图片加载失败：{error}"
                        )),
                    ));
                    None
                }
            },
            None => None,
        };
    }

    fn rename_autodesk(&mut self) {
        let source = Path::new(AUTODESK_DLL);
        let backup = Path::new(r"C:\Program Files\Autodesk\Autodesk Sync\AdSyncNamespace.dll.bak");
        if source.exists() {
            match self.ops.platform.rename(source, backup) {
                Ok(()) => self.state.push_message(crate::state::UiMessage::Toast(
                    "已重命名 Autodesk 冲突 DLL".into(),
                )),
                Err(e) => self.state.push_message(crate::state::UiMessage::Error(e)),
            }
        }
        self.state.confirm_autodesk(false);
    }
}

impl eframe::App for ToolboxApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        let fill = if self.ops.config.theme_light {
            egui::Visuals::light().panel_fill
        } else {
            egui::Visuals::dark().panel_fill
        };
        let alpha = (self.ops.config.bg_opacity.clamp(0.0, 1.0) * 255.0) as u8;
        egui::Color32::from_rgba_unmultiplied(fill.r(), fill.g(), fill.b(), alpha)
            .to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.state.drain_messages();
        self.sync_background(ui.ctx());
        self.sync_font(ui.ctx());

        if let Some(texture) = &self.bg_texture {
            let alpha = (self.ops.config.bg_opacity.clamp(0.0, 1.0) * 255.0) as u8;
            let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            ui.painter().image(
                texture.id(),
                ui.ctx().viewport_rect(),
                uv,
                egui::Color32::from_white_alpha(alpha),
            );
        }

        ui.horizontal_wrapped(|ui| {
            for (index, label) in TABS.iter().enumerate() {
                if ui
                    .selectable_label(self.selected == index, *label)
                    .clicked()
                {
                    self.selected = index;
                }
            }
        });
        ui.separator();
        if let Some(toast) = self.state.toast.clone() {
            let fill = if self.ops.config.theme_light {
                egui::Color32::from_gray(235)
            } else {
                egui::Color32::from_gray(55)
            };
            egui::Frame::new()
                .fill(fill)
                .inner_margin(egui::Margin::symmetric(8, 4))
                .corner_radius(4)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(&toast);
                        if ui.button("×").clicked() {
                            self.state.toast = None;
                        }
                    });
                });
            ui.separator();
        }
        match self.selected {
            0 => crate::pages::process::ui(ui, &mut self.state, &self.ops),
            1 => crate::pages::other::ui(ui, &mut self.state, &self.ops),
            2 => crate::pages::broadcast::ui(ui, &mut self.state, &self.ops),
            3 => crate::pages::command::ui(ui, &mut self.state, &self.ops),
            4 => crate::pages::dll::ui(ui, &mut self.state, &self.ops),
            5 => crate::pages::appearance::ui(ui, &mut self.state, &mut self.ops),
            6 => crate::pages::about::ui(ui, &mut self.state, &self.ops),
            _ => {
                ui.label(format!("页面：{}（功能实现中）", TABS[self.selected]));
            }
        }

        ui.separator();
        let mut clear_logs = false;
        ui.collapsing("日志", |ui| {
            egui::ScrollArea::vertical()
                .max_height(140.0)
                .show(ui, |ui| {
                    for line in &self.state.logs {
                        ui.label(line);
                    }
                });
            if ui.button("清空日志").clicked() {
                clear_logs = true;
            }
        });
        if clear_logs {
            self.state.logs.clear();
        }

        let ctx = ui.ctx().clone();
        let mut confirmed = false;
        if self.state.confirm_autodesk_rename {
            egui::Window::new("首次启动").show(&ctx, |ui| {
                ui.label("是否重命名 Autodesk 冲突 DLL（AdSyncNamespace.dll）？");
                if ui.button("确认").clicked() {
                    confirmed = true;
                }
                if ui.button("取消").clicked() {
                    self.state.confirm_autodesk(false);
                }
            });
        }
        if confirmed {
            self.rename_autodesk();
        }
    }
}

pub fn run(state: AppState, config: Config, platform: WinPlatform) {
    let options = eframe::NativeOptions::default();
    let visuals = if config.theme_light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    let _ = eframe::run_native(
        "OsEasy ToolBox",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_theme(if config.theme_light {
                egui::Theme::Light
            } else {
                egui::Theme::Dark
            });
            cc.egui_ctx.set_visuals(visuals);
            Ok(Box::new(ToolboxApp::new(state, config, platform)) as Box<dyn eframe::App>)
        }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::AppState;
    use eframe::App as _;

    #[test]
    fn clear_color_uses_config_theme_not_framework_visuals() {
        let (_tx, rx) = std::sync::mpsc::channel();
        let config = Config {
            theme_light: true,
            bg_opacity: 1.0,
            ..Default::default()
        };
        let app = ToolboxApp::new(AppState::new(rx, vec![]), config, WinPlatform);
        let color = app.clear_color(&egui::Visuals::dark());
        let expected = egui::Visuals::light().panel_fill.to_normalized_gamma_f32();
        assert_eq!(color[0], expected[0], "{color:?} vs {expected:?}");
    }

    #[test]
    fn clear_color_follows_panel_fill_and_configured_opacity() {
        let (_tx, rx) = std::sync::mpsc::channel();
        let config = Config {
            bg_opacity: 0.25,
            ..Default::default()
        };
        let app = ToolboxApp::new(AppState::new(rx, vec![]), config, WinPlatform);
        let color = app.clear_color(&egui::Visuals::dark());
        assert!((color[3] - 0.25).abs() < 0.02, "{color:?}");
    }
}
