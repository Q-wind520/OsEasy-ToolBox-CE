use std::net::{Ipv4Addr, UdpSocket};
use std::path::Path;

use toolbox_core::{parse_log_file, BroadcastCommand, TEMPLATE};

use crate::state::{AppState, UiMessage};
use iced::widget::{button, column, row, text, text_input};
use iced::Element;

pub fn validate_ipv4(input: &str) -> Result<Ipv4Addr, String> {
    input.parse::<Ipv4Addr>().map_err(|error| error.to_string())
}

pub fn local_ip() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    socket.local_addr().ok().map(|addr| addr.ip().to_string())
}

pub fn generate_command(teacher_ip: &str) -> Result<String, String> {
    let teacher = validate_ipv4(teacher_ip)?;
    let local = local_ip().ok_or_else(|| "无法获取本机 IPv4 地址".to_string())?;
    let command = BroadcastCommand::parse(TEMPLATE).map_err(|error| error.to_string())?;
    Ok(command
        .with_local(&local)
        .with_remote(&teacher.to_string())
        .to_command())
}

pub fn replace_local_ip(command: &str) -> Result<String, String> {
    let local = local_ip().ok_or_else(|| "无法获取本机 IPv4 地址".to_string())?;
    let command = BroadcastCommand::parse(command).map_err(|error| error.to_string())?;
    Ok(command.with_local(&local).to_command())
}

pub fn command_from_log() -> Result<String, String> {
    let appdata = std::env::var("APPDATA").map_err(|_| "无法获取 APPDATA 目录".to_string())?;
    let log = Path::new(&appdata).join("Mmc").join("ScreenRender.log");
    let mut lines = parse_log_file(&log).map_err(|error| error.to_string())?;
    let first = lines.drain(..).next();
    first.ok_or_else(|| "日志中没有广播命令".to_string())
}

pub fn view(state: &AppState) -> Element<'_, UiMessage> {
    column![
        text("广播命令").size(20),
        row![
            text("教师机 IP："),
            text_input("例如 172.18.36.1", &state.teacher_ip).on_input(UiMessage::TeacherIpChanged),
        ]
        .spacing(8),
        row![
            text("完整命令："),
            text_input("粘贴完整广播命令", &state.full_command)
                .on_input(UiMessage::FullCommandChanged),
        ]
        .spacing(8),
        button("由教师机 IP 生成广播命令").on_press(UiMessage::GenerateCommand),
        button("手动更新完整命令").on_press(UiMessage::SaveFullCommand),
        button("自动替换本地 IP 并更新").on_press(UiMessage::AutoReplaceLocalIp),
        button("从日志提取广播命令").on_press(UiMessage::ExtractCommandFromLog),
        button("复制命令").on_press(UiMessage::CopyCommand),
    ]
    .spacing(8)
    .into()
}

#[cfg(test)]
mod tests {
    use crate::pages::command::{generate_command, replace_local_ip, validate_ipv4};

    #[test]
    fn valid_ipv4_is_accepted() {
        assert!(validate_ipv4("172.18.36.132").is_ok());
    }

    #[test]
    fn invalid_ipv4_is_rejected() {
        assert!(validate_ipv4("999.1.1.1").is_err());
        assert!(validate_ipv4("abc").is_err());
    }

    #[test]
    fn generating_a_command_rejects_an_invalid_teacher_ip() {
        assert!(generate_command("999.1.1.1").is_err());
        assert!(generate_command("abc").is_err());
    }

    #[test]
    fn replacing_the_local_ip_rejects_a_malformed_command() {
        assert!(replace_local_ip("not a command").is_err());
    }
}
