use std::path::Path;

use eframe::egui;
use toolbox_core::{Ops, Platform, SCRIPT_DIR};
use toolbox_sys::WinPlatform;

use crate::pages::{replace_status_label, report};
use crate::state::{AppState, UiMessage};

const MOD_ALT: u32 = 0x0001;
const MOD_CONTROL: u32 = 0x0002;
const VK_X: u32 = 0x58;
const VK_F: u32 = 0x46;
const VK_K: u32 = 0x4B;
const VK_U: u32 = 0x55;

fn helper_source() -> Option<std::path::PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("ScreenRender_Helper.exe")))
}

pub fn ui(ui: &mut egui::Ui, state: &mut AppState, ops: &Ops<WinPlatform>) {
    ui.heading("广播管理");
    ui.separator();

    let installed = ops
        .platform
        .file_exists(&ops.config.student_path.join("ScreenRender_Y.exe"));
    ui.label(format!("替换程序状态：{}", replace_status_label(installed)));

    if ui.button("替换 ScreenRender 为拦截程序").clicked() {
        match helper_source() {
            Some(path) => report(state, ops.replace_screenrender(&path)),
            None => state.push_message(UiMessage::Toast("未找到 ScreenRender_Helper.exe".into())),
        }
    }
    if ui.button("还原原始 ScreenRender").clicked() {
        report(state, ops.restore_screenrender());
    }
    if ui.button("读取已拦截的命令").clicked() {
        let path = Path::new(SCRIPT_DIR).join("SCCMD.txt");
        match std::fs::read_to_string(&path) {
            Ok(command) => state.push_message(UiMessage::Toast(command)),
            Err(_) => state.push_message(UiMessage::Toast("未拦截到控制命令参数".into())),
        }
    }

    ui.separator();
    ui.label("全局热键");
    if ui.button("Alt+X 截图").clicked() {
        report(state, ops.platform.register_hotkey(1, MOD_ALT, VK_X));
    }
    if ui.button("Ctrl+Alt+F 全屏广播").clicked() {
        report(
            state,
            ops.platform.register_hotkey(2, MOD_CONTROL | MOD_ALT, VK_F),
        );
    }
    if ui.button("Alt+K 杀广播进程").clicked() {
        report(state, ops.platform.register_hotkey(3, MOD_ALT, VK_K));
    }
    if ui.button("Alt+U 窗口广播").clicked() {
        report(state, ops.platform.register_hotkey(4, MOD_ALT, VK_U));
    }
}
