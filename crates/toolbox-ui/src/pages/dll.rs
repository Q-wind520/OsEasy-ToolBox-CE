use eframe::egui;
use toolbox_core::{Ops, Platform};
use toolbox_sys::dll::dll_functions;
use toolbox_sys::WinPlatform;

use crate::pages::report;
use crate::state::AppState;

pub fn dll_button_labels() -> [&'static str; 5] {
    [
        "关闭USB管控",
        "启动USB管控",
        "查询USB管控状态",
        "开启网络管控",
        "关闭网络管控",
    ]
}

pub fn ui(ui: &mut egui::Ui, state: &mut AppState, ops: &Ops<WinPlatform>) {
    ui.heading("DLL工具");
    ui.separator();
    ui.label("仅允许以下固定调用，不接受自定义签名。");
    for (label, spec) in dll_button_labels().into_iter().zip(dll_functions()) {
        if ui.button(label).clicked() {
            let path = ops.config.student_path.join(spec.relative_path);
            report(state, ops.platform.call_dll(&path, spec.func).map(|_| ()));
        }
    }
}

#[cfg(test)]
mod tests {
    use toolbox_sys::dll::dll_functions;

    use crate::pages::dll::dll_button_labels;

    #[test]
    fn button_labels_match_the_five_fixed_calls() {
        assert_eq!(
            dll_button_labels(),
            [
                "关闭USB管控",
                "启动USB管控",
                "查询USB管控状态",
                "开启网络管控",
                "关闭网络管控"
            ]
        );
        assert_eq!(dll_button_labels().len(), dll_functions().len());
    }
}
