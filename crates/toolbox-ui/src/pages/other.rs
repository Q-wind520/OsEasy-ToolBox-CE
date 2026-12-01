use std::path::Path;

use eframe::egui;
use toolbox_core::{script_content, script_names, Ops, Platform, ScriptKind, SCRIPT_DIR};
use toolbox_sys::WinPlatform;

use crate::pages::report;
use crate::state::{AppState, UiMessage};

fn write_and_run(ops: &Ops<WinPlatform>, kind: ScriptKind, state: &mut AppState) {
    let name = match kind {
        ScriptKind::K => "k.bat",
        ScriptKind::Kv2 => "kv2.bat",
        ScriptKind::D => "d.bat",
        ScriptKind::Net => "net.bat",
        ScriptKind::Usb => "usb.bat",
        ScriptKind::Temp => "temp.bat",
    };
    let content = script_content(
        kind,
        &ops.config.student_path,
        &ops.config.student_exe_name,
        true,
        false,
    );
    let path = Path::new(SCRIPT_DIR).join(name);
    match std::fs::write(&path, content) {
        Ok(()) => report(state, ops.platform.run_script(&path)),
        Err(error) => state.push_message(UiMessage::Error(error.into())),
    }
}

pub fn ui(ui: &mut egui::Ui, state: &mut AppState, ops: &Ops<WinPlatform>) {
    ui.heading("其他管理");
    ui.separator();

    if ui.button("删除生成的脚本文件").clicked() {
        for name in script_names() {
            let _ = ops.platform.remove_file(&Path::new(SCRIPT_DIR).join(name));
        }
        state.push_message(UiMessage::Toast("已尝试删除脚本文件".into()));
    }
    if ui.button("删除键盘锁驱动与控屏程序").clicked() {
        write_and_run(ops, ScriptKind::D, state);
    }
    if ui.button("停止网络管控服务（不可逆）").clicked() {
        write_and_run(ops, ScriptKind::Net, state);
    }
    if ui.button("关闭 USB 管控服务（实验性）").clicked() {
        write_and_run(ops, ScriptKind::Usb, state);
    }

    ui.separator();
    if ui.button("恢复所有备份文件").clicked() {
        let backup = ops.config.student_path.join("ScreenRender_Y.exe");
        report(
            state,
            ops.platform
                .rename(&backup, &ops.config.student_path.join("ScreenRender.exe")),
        );
    }
    if ui.button("注册 V2 击杀脚本").clicked() {
        report(state, ops.register_sticky_key(ScriptKind::Kv2));
    }
}
