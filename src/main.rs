#![windows_subsystem = "windows"]

use std::path::Path;

use toolbox_core::{
    default_config_path, intercept, quarantine_config, Config, Ops, Platform, SCRIPT_DIR,
};
use toolbox_sys::WinPlatform;

fn write_log(logs: &[String]) {
    use std::io::Write;

    let path = Path::new(SCRIPT_DIR).join("toolbox.log");
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut text = logs.join("\n");
    text.push('\n');
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = file.write_all(text.as_bytes());
    }
}

fn main() {
    let mut logs = Vec::new();
    let platform = WinPlatform;
    if !platform.is_admin() {
        if let Err(error) = platform.elevate() {
            logs.push(format!("提权失败：{error}"));
        }
        write_log(&logs);
        return;
    }

    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "--intercept-scr") {
        let output = Path::new(SCRIPT_DIR).join("SCCMD.txt");
        match intercept(&args, &output) {
            Ok(()) => logs.push("广播命令已拦截并写入 SCCMD.txt".into()),
            Err(error) => logs.push(format!("拦截广播命令失败：{error}")),
        }
        write_log(&logs);
        return;
    }

    let config = match Config::load(default_config_path()) {
        Ok(value) => value,
        Err(error) => {
            logs.push(format!("读取配置失败：{error}"));
            if let Some(backup) = quarantine_config(default_config_path()) {
                logs.push(format!("已保留损坏的配置为 {}", backup.display()));
            }
            Config::default()
        }
    };
    let mut ops = Ops {
        platform: WinPlatform,
        config,
    };
    let first_launch = match ops.check_first_launch() {
        Ok(value) => value,
        Err(error) => {
            logs.push(format!("首次启动检查失败：{error}"));
            false
        }
    };
    if first_launch {
        if let Err(error) = ops.config.save(default_config_path()) {
            logs.push(format!("保存配置失败：{error}"));
        }
    }

    let mut state = toolbox_ui::state::AppState::new(logs, &ops.config);
    state.confirm_autodesk_rename = first_launch;
    toolbox_ui::run(state, ops.config, platform);
}
