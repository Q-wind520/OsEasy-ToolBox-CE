use std::net::{Ipv4Addr, UdpSocket};
use std::path::Path;

use eframe::egui;
use toolbox_core::{parse_log_file, BroadcastCommand, Ops, SCRIPT_DIR, TEMPLATE};
use toolbox_sys::WinPlatform;

use crate::state::{AppState, UiMessage};

pub fn validate_ipv4(input: &str) -> Result<Ipv4Addr, String> {
    input.parse::<Ipv4Addr>().map_err(|error| error.to_string())
}

fn local_ip() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    socket.local_addr().ok().map(|addr| addr.ip().to_string())
}

fn save_command(command: &str, state: &mut AppState) {
    let path = Path::new(SCRIPT_DIR).join("SCCMD.txt");
    match std::fs::write(path, command) {
        Ok(()) => state.push_message(UiMessage::Toast("广播命令已保存".into())),
        Err(error) => state.push_message(UiMessage::Error(error.into())),
    }
}

pub fn ui(ui: &mut egui::Ui, state: &mut AppState, _ops: &Ops<WinPlatform>) {
    ui.heading("广播命令");
    ui.separator();
    ui.horizontal(|ui| {
        ui.label("教师机 IP：");
        ui.text_edit_singleline(&mut state.teacher_ip);
    });
    ui.horizontal(|ui| {
        ui.label("完整命令：");
        ui.text_edit_singleline(&mut state.full_command);
    });

    if ui.button("由教师机 IP 生成广播命令").clicked() {
        match validate_ipv4(&state.teacher_ip) {
            Err(error) => state.push_message(UiMessage::Toast(error)),
            Ok(teacher) => match local_ip() {
                None => state.push_message(UiMessage::Toast("无法获取本机 IPv4 地址".into())),
                Some(local) => match BroadcastCommand::parse(TEMPLATE) {
                    Err(error) => state.push_message(UiMessage::Error(error)),
                    Ok(command) => {
                        let generated = command
                            .with_local(&local)
                            .with_remote(&teacher.to_string())
                            .to_command();
                        save_command(&generated, state);
                    }
                },
            },
        }
    }
    if ui.button("手动更新完整命令").clicked() {
        let command = state.full_command.clone();
        save_command(&command, state);
    }
    if ui.button("自动替换本地 IP 并更新").clicked() {
        let text = state.full_command.clone();
        match local_ip() {
            None => state.push_message(UiMessage::Toast("无法获取本机 IPv4 地址".into())),
            Some(local) => match BroadcastCommand::parse(&text) {
                Err(error) => state.push_message(UiMessage::Error(error)),
                Ok(command) => save_command(&command.with_local(&local).to_command(), state),
            },
        }
    }
    if ui.button("从日志提取广播命令").clicked() {
        let appdata = std::env::var("APPDATA").unwrap_or_default();
        let log = Path::new(&appdata).join("Mmc").join("ScreenRender.log");
        match parse_log_file(&log) {
            Ok(lines) if !lines.is_empty() => save_command(&lines[0], state),
            Ok(_) => state.push_message(UiMessage::Toast("日志中没有广播命令".into())),
            Err(error) => state.push_message(UiMessage::Error(error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::command::validate_ipv4;

    #[test]
    fn valid_ipv4_is_accepted() {
        assert!(validate_ipv4("172.18.36.132").is_ok());
    }

    #[test]
    fn invalid_ipv4_is_rejected() {
        assert!(validate_ipv4("999.1.1.1").is_err());
        assert!(validate_ipv4("abc").is_err());
    }
}
