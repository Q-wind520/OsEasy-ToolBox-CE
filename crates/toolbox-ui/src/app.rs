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
}

impl ToolboxApp {
    pub fn new(state: AppState, config: Config, platform: WinPlatform) -> Self {
        Self {
            state,
            ops: Ops { platform, config },
            selected: 0,
        }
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
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.state.drain_messages();

        ui.horizontal(|ui| {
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
        if let Some(toast) = self.state.toast.clone() {
            egui::Window::new("提示").show(&ctx, |ui| {
                ui.label(toast);
                if ui.button("关闭").clicked() {
                    self.state.toast = None;
                }
            });
        }
    }
}

pub fn run(state: AppState, config: Config, platform: WinPlatform) {
    let options = eframe::NativeOptions::default();
    let _ = eframe::run_native(
        "OsEasy ToolBox",
        options,
        Box::new(move |_cc| {
            Ok(Box::new(ToolboxApp::new(state, config, platform)) as Box<dyn eframe::App>)
        }),
    );
}
