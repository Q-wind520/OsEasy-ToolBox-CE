use std::path::Path;

use crate::{Result, ToolError};

pub const TEMPLATE: &str = "{#decoderName#:#h264#,#fullscreen#:0,#local#:#172.18.36.132#,#port#:7778,#remote#:#229.1.36.200#,#teacher_ip#:0,#verityPort#:7788}";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BroadcastCommand {
    pub decoder_name: String,
    pub fullscreen: String,
    pub local: String,
    pub port: String,
    pub remote: String,
    pub teacher_ip: String,
    pub verity_port: String,
}

impl BroadcastCommand {
    pub fn parse(s: &str) -> Result<Self> {
        let trimmed = s.trim();
        if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
            return Err(ToolError::InvalidCommand(s.into()));
        }
        let inner = &trimmed[1..trimmed.len() - 1];
        let mut cmd = Self {
            decoder_name: String::new(),
            fullscreen: String::new(),
            local: String::new(),
            port: String::new(),
            remote: String::new(),
            teacher_ip: String::new(),
            verity_port: String::new(),
        };
        for part in inner.split(',') {
            let mut pieces = part.splitn(2, "#:");
            let key = pieces.next().unwrap_or("").trim_matches('#').trim();
            let value = match pieces.next() {
                Some(v) => v.trim_matches('#').trim(),
                None => return Err(ToolError::InvalidCommand(s.into())),
            };
            match key {
                "decoderName" => cmd.decoder_name = value.into(),
                "fullscreen" => cmd.fullscreen = value.into(),
                "local" => cmd.local = value.into(),
                "port" => cmd.port = value.into(),
                "remote" => cmd.remote = value.into(),
                "teacher_ip" => cmd.teacher_ip = value.into(),
                "verityPort" => cmd.verity_port = value.into(),
                _ => {}
            }
        }
        Ok(cmd)
    }

    pub fn to_command(&self) -> String {
        format!(
            "{{#decoderName#:#{}#,#fullscreen#:{},#local#:#{}#,#port#:{},#remote#:#{}#,#teacher_ip#:{},#verityPort#:{}}}",
            self.decoder_name,
            self.fullscreen,
            self.local,
            self.port,
            self.remote,
            self.teacher_ip,
            self.verity_port
        )
    }

    pub fn with_fullscreen_off(&self) -> Self {
        let mut next = self.clone();
        next.fullscreen = "0".into();
        next
    }

    pub fn with_local(&self, ip: &str) -> Self {
        let mut next = self.clone();
        next.local = ip.into();
        next
    }

    pub fn with_remote(&self, ip: &str) -> Self {
        let mut next = self.clone();
        next.remote = ip.into();
        next
    }
}

/// 按字节扫描日志：只把 ASCII 的命令段解码为 UTF-8，避免引入 GBK 解码依赖。
pub fn parse_log_file(path: &Path) -> Result<Vec<String>> {
    let bytes = std::fs::read(path)?;
    let mut result = Vec::new();
    for line in bytes.split(|b| *b == b'\n') {
        let open = match line.iter().position(|b| *b == b'{') {
            Some(p) => p,
            None => continue,
        };
        let close = match line.iter().rposition(|b| *b == b'}') {
            Some(p) if p > open => p,
            _ => continue,
        };
        if !has_timestamp_prefix(&line[open.saturating_sub(15)..open]) {
            continue;
        }
        let mut command = line[open + 1..close].to_vec();
        for byte in &mut command {
            if *byte == b'"' {
                *byte = b'#';
            }
        }
        let text =
            String::from_utf8(command).map_err(|e| ToolError::InvalidCommand(e.to_string()))?;
        if !text.is_empty() {
            result.push(text);
        }
    }
    Ok(result)
}

fn has_timestamp_prefix(window: &[u8]) -> bool {
    if window.len() < 15 {
        return false;
    }
    let tail = &window[window.len() - 15..];
    let digit = |b: u8| b.is_ascii_digit();
    digit(tail[0])
        && digit(tail[1])
        && tail[2] == b'-'
        && digit(tail[3])
        && digit(tail[4])
        && tail[5] == b' '
        && digit(tail[6])
        && digit(tail[7])
        && tail[8] == b':'
        && digit(tail[9])
        && digit(tail[10])
        && tail[11] == b':'
        && digit(tail[12])
        && digit(tail[13])
        && tail[14] == b' '
}

pub fn intercept(argv: &[String], out_path: &Path) -> Result<()> {
    let raw = argv
        .iter()
        .rev()
        .find(|arg| arg.contains('{') && arg.contains('}'))
        .ok_or_else(|| ToolError::InvalidCommand("未找到广播命令参数".into()))?;
    let command = BroadcastCommand::parse(raw)?.with_fullscreen_off();
    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(out_path, command.to_command())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::broadcast::{intercept, parse_log_file, BroadcastCommand};

    const TEMPLATE: &str = "{#decoderName#:#h264#,#fullscreen#:0,#local#:#172.18.36.132#,#port#:7778,#remote#:#229.1.36.200#,#teacher_ip#:0,#verityPort#:7788}";

    #[test]
    fn template_parses_and_serializes_exactly() {
        let cmd = match BroadcastCommand::parse(TEMPLATE) {
            Ok(v) => v,
            Err(e) => panic!("parse failed: {e}"),
        };
        assert_eq!(cmd.decoder_name, "h264");
        assert_eq!(cmd.fullscreen, "0");
        assert_eq!(cmd.local, "172.18.36.132");
        assert_eq!(cmd.verity_port, "7788");
        assert_eq!(cmd.to_command(), TEMPLATE);
    }

    #[test]
    fn fullscreen_off_restores_template() {
        let fullscreen_on = TEMPLATE.replace("#fullscreen#:0", "#fullscreen#:1");
        let cmd = match BroadcastCommand::parse(&fullscreen_on) {
            Ok(v) => v,
            Err(e) => panic!("parse failed: {e}"),
        };
        assert_eq!(cmd.with_fullscreen_off().to_command(), TEMPLATE);
    }

    #[test]
    fn local_and_remote_replacement_touches_only_target_field() {
        let cmd = match BroadcastCommand::parse(TEMPLATE) {
            Ok(v) => v,
            Err(e) => panic!("parse failed: {e}"),
        };
        let local = cmd.with_local("10.0.0.2");
        assert!(local.to_command().contains("#local#:#10.0.0.2#"));
        assert!(local.to_command().contains("#remote#:#229.1.36.200#"));
        assert!(local.to_command().contains("#verityPort#:7788"));

        let remote = cmd.with_remote("229.1.1.1");
        assert!(remote.to_command().contains("#remote#:#229.1.1.1#"));
        assert!(remote.to_command().contains("#local#:#172.18.36.132#"));
        assert!(remote.to_command().contains("#verityPort#:7788"));
    }

    #[test]
    fn log_file_extracts_command_from_gbk_line() {
        let log =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/screenrender_gbk.log");
        let lines = match parse_log_file(&log) {
            Ok(v) => v,
            Err(e) => panic!("log parse failed: {e}"),
        };
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("#decoderName#:#h264#"), "{}", lines[0]);
        assert!(!lines[0].contains('"'), "{}", lines[0]);
    }

    #[test]
    fn intercept_creates_missing_output_directory() {
        let dir =
            std::env::temp_dir().join(format!("toolbox-intercept-dir-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let out = dir.join("nested").join("SCCMD.txt");
        let argv = vec![
            "ScreenRender.exe".into(),
            "{#decoderName#:#h264#,#fullscreen#:1,#local#:#1.2.3.4#,#port#:7778,#remote#:#229.1.36.200#,#teacher_ip#:0,#verityPort#:7788}".into(),
        ];
        match intercept(&argv, &out) {
            Ok(()) => {}
            Err(e) => panic!("intercept failed: {e}"),
        }
        let created = out.exists();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(created, "输出目录不存在时拦截应自动创建目录");
    }

    #[test]
    fn intercept_forces_fullscreen_off() {
        let out = std::env::temp_dir().join("os-easy-toolbox-intercept-test.txt");
        let argv = vec![
            "ScreenRender.exe".into(),
            "{#decoderName#:#h264#,#fullscreen#:1,#local#:#1.2.3.4#,#port#:7778,#remote#:#229.1.36.200#,#teacher_ip#:0,#verityPort#:7788}".into(),
        ];
        match intercept(&argv, &out) {
            Ok(()) => {}
            Err(e) => panic!("intercept failed: {e}"),
        }
        let written = match std::fs::read_to_string(&out) {
            Ok(v) => v,
            Err(e) => panic!("read failed: {e}"),
        };
        let _ = std::fs::remove_file(&out);
        assert!(written.contains("#fullscreen#:0"), "{written}");
        assert!(!written.contains("#fullscreen#:1"), "{written}");
    }
}
