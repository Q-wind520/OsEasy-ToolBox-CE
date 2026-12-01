use std::path::Path;

use toolbox_core::{default_config_path, intercept, Config, Ops, Platform, SCRIPT_DIR};
use toolbox_sys::WinPlatform;

fn main() {
    let platform = WinPlatform;
    if !platform.is_admin() {
        if let Err(error) = platform.elevate() {
            eprintln!("提权失败：{error}");
        }
        return;
    }

    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "--intercept-scr") {
        let output = Path::new(SCRIPT_DIR).join("SCCMD.txt");
        if let Err(error) = intercept(&args, &output) {
            eprintln!("拦截广播命令失败：{error}");
        }
        return;
    }

    let config = match Config::load(default_config_path()) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("读取配置失败：{error}");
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
            eprintln!("首次启动检查失败：{error}");
            false
        }
    };
    if first_launch {
        if let Err(error) = ops.config.save(default_config_path()) {
            eprintln!("保存配置失败：{error}");
        }
    }

    let (_tx, rx) = std::sync::mpsc::channel();
    let mut state = toolbox_ui::state::AppState::new(rx);
    state.confirm_autodesk_rename = first_launch;
    toolbox_ui::run(state, ops.config, platform);
}
