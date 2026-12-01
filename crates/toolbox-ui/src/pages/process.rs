use std::path::Path;

use eframe::egui;
use toolbox_core::{Ops, Platform, ScriptKind, ServiceStatus, SCRIPT_DIR};
use toolbox_sys::WinPlatform;

use crate::pages::{report, service_label};
use crate::state::{AppState, UiMessage};

pub fn ui(ui: &mut egui::Ui, state: &mut AppState, ops: &Ops<WinPlatform>) {
    ui.heading("进程管理");
    ui.separator();

    if ui.button("查询根服务状态").clicked() {
        match ops.platform.service_status("MMPC") {
            Ok(status) => state.push_message(UiMessage::Toast(format!(
                "根服务状态: {}",
                service_label(status)
            ))),
            Err(error) => state.push_message(UiMessage::Error(error)),
        }
    }
    if ui.button("开/关学生端根服务").clicked() {
        match ops.platform.service_status("MMPC") {
            Ok(ServiceStatus::Running) => report(state, ops.set_service(false)),
            Ok(_) => report(state, ops.set_service(true)),
            Err(error) => state.push_message(UiMessage::Error(error)),
        }
    }

    ui.separator();
    if ui.button("挂起学生端").clicked() {
        report(state, ops.suspend_student());
    }
    if ui.button("恢复学生端").clicked() {
        report(state, ops.resume_student());
    }
    if ui.button("启动学生端").clicked() {
        let exe = Path::new(&ops.config.student_path).join(&ops.config.student_exe_name);
        match std::process::Command::new(exe).spawn() {
            Ok(_) => state.push_message(UiMessage::Toast("学生端已启动".into())),
            Err(error) => state.push_message(UiMessage::Error(error.into())),
        }
    }

    ui.separator();
    if ui.button("注册粘滞键替换").clicked() {
        report(state, ops.register_sticky_key(ScriptKind::K));
    }
    if ui.button("Alt+X 屏幕截图").clicked() {
        let target = Path::new(SCRIPT_DIR).join("screenshot.bmp");
        report(state, ops.platform.screenshot(&target));
    }
    if ui.button("启用守护进程").clicked() {
        let target = Path::new(SCRIPT_DIR).join("k.bat");
        report(state, ops.platform.run_script(&target));
    }
}
