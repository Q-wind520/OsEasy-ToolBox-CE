use std::borrow::Cow;
use std::path::{Path, PathBuf};

use iced::font::Font;
use iced::widget::image::Handle;
use iced::widget::{button, column, container, image, row, scrollable, stack, text, Column, Row};
use iced::{ContentFit, Element, Length, Task, Theme};
use toolbox_core::{
    default_config_path, end_steps, start_steps, ClassRun, ClassSnapshot, ClassStep,
    ClassStepOutcome, Config, DllResult, EndRun, EndStep, Ops, Platform, Result, ScriptKind,
    ServiceStatus, SCRIPT_DIR,
};
use toolbox_sys::dll::dll_functions;
use toolbox_sys::WinPlatform;

use crate::pages::{
    about, appearance, broadcast, command, dll, home, other, process, service_label,
};
use crate::state::{AppState, UiMessage, ViewMode};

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
const AUTODESK_BACKUP: &str = r"C:\Program Files\Autodesk\Autodesk Sync\AdSyncNamespace.dll.bak";
const GITHUB_URL: &str = "https://github.com/ZiHaoSaMa66/OsEasy-ToolBox";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClassButton {
    Start,
    End,
    Busy,
}

fn class_button_action(state: &AppState) -> ClassButton {
    if state.class_run.as_ref().is_some_and(|run| !run.finished()) {
        return ClassButton::Busy;
    }
    if state
        .end_run
        .as_ref()
        .is_some_and(|run| run.failed_step().is_none())
    {
        return ClassButton::Busy;
    }
    if state.class_active {
        ClassButton::End
    } else {
        ClassButton::Start
    }
}

/// What a class button press should do, after all in-flight and retry
/// guards are applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClassAction {
    Begin,
    Retry,
    Ignore,
}

fn start_action(state: &AppState) -> ClassAction {
    if state.end_run.is_some() {
        return ClassAction::Ignore;
    }
    if state.class_step_failed() {
        return ClassAction::Retry;
    }
    if state.start_in_flight() || state.class_active || !state.class_options.any() {
        return ClassAction::Ignore;
    }
    ClassAction::Begin
}

fn end_action(state: &AppState) -> ClassAction {
    if state.end_step_failed() {
        return ClassAction::Retry;
    }
    if state.end_run.is_some() || state.start_in_flight() {
        return ClassAction::Ignore;
    }
    if !state.class_active && !state.class_step_failed() {
        return ClassAction::Ignore;
    }
    ClassAction::Begin
}

fn class_step_label(step: ClassStep) -> &'static str {
    match step {
        ClassStep::StopService => "停止根服务",
        ClassStep::UnlockNetwork => "解锁网络",
        ClassStep::ReplaceScreenRender => "替换 ScreenRender",
        ClassStep::SuspendStudent => "挂起学生端",
    }
}

fn end_step_label(step: EndStep) -> &'static str {
    match step {
        EndStep::StopNetworkGuard => "停止网络守护",
        EndStep::RestoreScreenRender => "还原 ScreenRender",
        EndStep::StartService => "启动根服务",
        EndStep::RestoreStudent => "恢复学生端",
    }
}

pub struct ToolboxApp {
    state: AppState,
    ops: Ops<WinPlatform>,
    selected: usize,
    bg_handle: Option<Handle>,
    bg_handle_path: Option<PathBuf>,
}

impl ToolboxApp {
    pub fn new(state: AppState, config: Config, platform: WinPlatform) -> Self {
        let mut app = Self {
            state,
            ops: Ops { platform, config },
            selected: 0,
            bg_handle: None,
            bg_handle_path: None,
        };
        app.sync_background();
        app.refresh_replace_status();
        if app.ops.validate_guard_pids() {
            app.state.daemon_pid = app.ops.config.daemon_pid;
            app.state.net_guard_pid = app.ops.config.net_guard_pid;
            app.save_config();
        }
        app
    }

    fn sync_background(&mut self) {
        let wanted = self.ops.config.bg_path.clone();
        if wanted == self.bg_handle_path {
            return;
        }
        self.bg_handle_path = wanted.clone();
        self.bg_handle = match &wanted {
            Some(path) => match crate::theme::load_texture(path) {
                Ok(handle) => Some(handle),
                Err(error) => {
                    self.state
                        .push_message(UiMessage::Error(format!("背景图片加载失败：{error}")));
                    None
                }
            },
            None => None,
        };
    }

    fn refresh_replace_status(&mut self) {
        let installed = self
            .ops
            .platform
            .file_exists(&self.ops.config.student_path.join("ScreenRender_Y.exe"));
        self.state.set_replace_installed(installed);
    }

    fn rename_autodesk(&mut self) {
        let source = Path::new(AUTODESK_DLL);
        let backup = Path::new(AUTODESK_BACKUP);
        if source.exists() {
            match self.ops.platform.rename(source, backup) {
                Ok(()) => self
                    .state
                    .push_message(UiMessage::Toast("已重命名 Autodesk 冲突 DLL".into())),
                Err(error) => self.state.push_message(UiMessage::Error(error.to_string())),
            }
        } else {
            self.state.push_message(UiMessage::Toast(
                "未找到 Autodesk 冲突 DLL，无需重命名".into(),
            ));
        }
        self.state.confirm_autodesk(false);
    }

    fn report(&mut self, outcome: Result<()>, success: &str) {
        match outcome {
            Ok(()) => self
                .state
                .push_message(UiMessage::Toast(success.to_string())),
            Err(error) => self.state.push_message(UiMessage::Error(error.to_string())),
        }
    }

    fn save_config(&mut self) -> bool {
        let path = default_config_path();
        match self.ops.config.save(path) {
            Ok(()) => true,
            Err(error) => {
                self.state.push_message(UiMessage::Error(error.to_string()));
                false
            }
        }
    }

    /// Mirrors the in-memory guard pids into the config so a reopened UI can
    /// still stop loops started by the previous session.
    fn persist_guard_pids(&mut self) {
        self.ops.config.daemon_pid = self.state.daemon_pid;
        self.ops.config.net_guard_pid = self.state.net_guard_pid;
        self.save_config();
    }

    fn save_command(&mut self, command: &str, success: &str) {
        let path = Path::new(SCRIPT_DIR).join("SCCMD.txt");
        match self.ops.platform.write_file(&path, command) {
            Ok(()) => self
                .state
                .push_message(UiMessage::Toast(success.to_string())),
            Err(error) => self.state.push_message(UiMessage::Error(error.to_string())),
        }
    }

    fn helper_source() -> Option<PathBuf> {
        std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|dir| dir.join("ScreenRender_Helper.exe")))
    }

    fn page(&self) -> Element<'_, UiMessage> {
        match self.selected {
            0 => process::view(&self.state),
            1 => other::view(&self.state),
            2 => broadcast::view(&self.state),
            3 => command::view(&self.state),
            4 => dll::view(&self.state),
            5 => appearance::view(&self.state),
            6 => about::view(),
            _ => text("未知页面").into(),
        }
    }
}

fn dispatch_class_step(app: &mut ToolboxApp) -> Task<UiMessage> {
    let Some(step) = app
        .state
        .class_run
        .as_mut()
        .and_then(|run| run.begin_current())
    else {
        return Task::none();
    };
    let platform = app.ops.platform;
    let config = app.ops.config.clone();
    let helper = ToolboxApp::helper_source();
    Task::perform(
        async move {
            Ops { platform, config }
                .run_class_step(step, helper.as_deref())
                .map_err(|error| error.to_string())
        },
        move |outcome| UiMessage::ClassStepFinished { step, outcome },
    )
}

fn dispatch_end_step(app: &mut ToolboxApp) -> Task<UiMessage> {
    let Some(step) = app
        .state
        .end_run
        .as_mut()
        .and_then(|run| run.begin_current())
    else {
        return Task::none();
    };
    let platform = app.ops.platform;
    let config = app.ops.config.clone();
    let guard = app.state.net_guard_pid;
    Task::perform(
        async move {
            Ops { platform, config }
                .run_end_step(step, guard)
                .map_err(|error| error.to_string())
        },
        move |outcome| UiMessage::EndStepFinished { step, outcome },
    )
}

fn system_font_or_warn(state: &mut AppState) -> Option<(Cow<'static, [u8]>, Font)> {
    let font = crate::theme::default_cjk_font();
    if font.is_none() {
        state.push_message(UiMessage::Error(
            "未找到可用的中文字体，界面文字可能无法正常显示".into(),
        ));
    }
    font
}

pub fn run(state: AppState, config: Config, platform: WinPlatform) {
    let mut state = state;
    let loaded_font = match config.font_path.as_deref() {
        Some(path) => match crate::theme::load_font(path) {
            Ok((bytes, font)) if crate::theme::font_supports_chinese(&bytes) => Some((bytes, font)),
            Ok(_) => {
                state.push_message(UiMessage::Error(
                    "已保存的字体不包含中文字形，已改用系统默认中文字体".into(),
                ));
                system_font_or_warn(&mut state)
            }
            Err(error) => {
                state.push_message(UiMessage::Error(format!("字体加载失败：{error}")));
                system_font_or_warn(&mut state)
            }
        },
        None => system_font_or_warn(&mut state),
    };

    let app = ToolboxApp::new(state, config, platform);

    let mut application = iced::application("OsEasy Tool Box", update, view)
        .window(iced::window::Settings {
            size: (800.0, 600.0).into(),
            min_size: Some((640.0, 480.0).into()),
            resizable: true,
            visible: true,
            ..Default::default()
        })
        .theme(|app: &ToolboxApp| {
            if app.state.theme_light {
                Theme::Light
            } else {
                Theme::Dark
            }
        });

    if let Some((bytes, font)) = loaded_font {
        application = application.font(bytes).default_font(font);
    }

    application
        .run_with(move || (app, Task::none()))
        .unwrap_or_else(|error| {
            eprintln!("Failed to run iced application: {error}");
            std::process::exit(1);
        });
}

fn update(app: &mut ToolboxApp, message: UiMessage) -> Task<UiMessage> {
    match message {
        UiMessage::Toast(_) | UiMessage::Error(_) => {
            app.state.push_message(message);
        }
        UiMessage::SelectTab(index) => {
            app.selected = index;
            if index == 2 {
                app.refresh_replace_status();
            }
        }
        UiMessage::DismissToast => {
            app.state.toast = None;
        }
        UiMessage::ToggleLogs => {
            app.state.toggle_logs();
        }
        UiMessage::ClearLogs => {
            app.state.clear_logs();
        }
        UiMessage::QueryServiceStatus => match app.ops.platform.service_status("MMPC") {
            Ok(status) => app.state.push_message(UiMessage::Toast(format!(
                "根服务状态：{}",
                service_label(status)
            ))),
            Err(error) => app.state.push_message(UiMessage::Error(error.to_string())),
        },
        UiMessage::ToggleService => {
            let platform = app.ops.platform;
            let config = app.ops.config.clone();
            app.state
                .push_message(UiMessage::Toast("正在切换根服务…".into()));
            return Task::perform(
                async move {
                    Ops { platform, config }
                        .toggle_service()
                        .map_err(|error| error.to_string())
                },
                UiMessage::ServiceToggled,
            );
        }
        UiMessage::ServiceToggled(result) => match result {
            Ok(ServiceStatus::Running) => app
                .state
                .push_message(UiMessage::Toast("根服务已启动".into())),
            Ok(_) => app
                .state
                .push_message(UiMessage::Toast("根服务已停止".into())),
            Err(error) => app.state.push_message(UiMessage::Error(error)),
        },
        UiMessage::SuspendStudent => {
            let outcome = app.ops.suspend_student();
            app.report(outcome, "学生端已挂起");
        }
        UiMessage::ResumeStudent => {
            let outcome = app.ops.resume_student();
            app.report(outcome, "学生端已恢复");
        }
        UiMessage::StartStudent => {
            let outcome = app.ops.start_student();
            app.report(outcome, "学生端已启动");
        }
        UiMessage::RegisterStickyKey => {
            let outcome = app.ops.register_sticky_key(ScriptKind::K);
            app.report(outcome, "粘滞键替换已注册");
        }
        UiMessage::UnregisterStickyKey => {
            let outcome = app.ops.unregister_sticky_key();
            app.report(outcome, "粘滞键替换已取消");
        }
        UiMessage::Screenshot => {
            let target = Path::new(SCRIPT_DIR).join("screenshot.bmp");
            let outcome = app.ops.platform.screenshot(&target);
            app.report(outcome, "截图已保存");
        }
        UiMessage::RunDaemon => match app.state.daemon_pid {
            Some(pid) => {
                let outcome = app.ops.stop_job(pid);
                if outcome.is_ok() {
                    app.state.daemon_pid = None;
                    app.persist_guard_pids();
                }
                app.report(outcome, "守护进程已停止");
            }
            None => match app.ops.start_killer(ScriptKind::K) {
                Ok(pid) => {
                    app.state.daemon_pid = Some(pid);
                    app.persist_guard_pids();
                    app.state
                        .push_message(UiMessage::Toast("守护进程已启动".into()));
                }
                Err(error) => app.state.push_message(UiMessage::Error(error.to_string())),
            },
        },
        UiMessage::DeleteScripts => {
            for name in toolbox_core::script_names() {
                let _ = app
                    .ops
                    .platform
                    .remove_file(&Path::new(SCRIPT_DIR).join(name));
            }
            app.state
                .push_message(UiMessage::Toast("已尝试删除脚本文件".into()));
        }
        UiMessage::DeleteDriver => {
            let outcome = app.ops.delete_driver().map(|_| ());
            app.report(outcome, "删除驱动脚本已在后台执行");
        }
        UiMessage::StopNetworkService => match app.state.net_guard_pid {
            Some(pid) => {
                let outcome = app.ops.stop_job(pid);
                if outcome.is_ok() {
                    app.state.net_guard_pid = None;
                    app.persist_guard_pids();
                }
                app.report(outcome, "网络管控守护已停止");
            }
            None => {
                let platform = app.ops.platform;
                let config = app.ops.config.clone();
                app.state
                    .push_message(UiMessage::Toast("正在停止网络管控…".into()));
                return Task::perform(
                    async move {
                        Ops { platform, config }
                            .stop_network_control()
                            .map_err(|error| error.to_string())
                    },
                    UiMessage::NetworkGuardStarted,
                );
            }
        },
        UiMessage::NetworkGuardStarted(result) => match result {
            Ok(pid) => {
                app.state.net_guard_pid = Some(pid);
                app.persist_guard_pids();
                app.state
                    .push_message(UiMessage::Toast("网络管控已停止，后台守护已启动".into()));
            }
            Err(error) => app.state.push_message(UiMessage::Error(error)),
        },
        UiMessage::StopUsbService => {
            let outcome = app.ops.stop_usb_control().map(|_| ());
            app.report(outcome, "USB 管控脚本已在后台执行");
        }
        UiMessage::RestoreBackups => {
            match app.ops.restore_backups() {
                Ok(count) => app.state.push_message(UiMessage::Toast(format!(
                    "已恢复 {count} 个备份文件与原始 ScreenRender"
                ))),
                Err(error) => app.state.push_message(UiMessage::Error(error.to_string())),
            }
            app.refresh_replace_status();
        }
        UiMessage::RegisterV2Key => {
            let outcome = app.ops.register_sticky_key(ScriptKind::Kv2);
            app.report(outcome, "V2 击杀脚本已注册");
        }
        UiMessage::ReplaceScreenRender => match ToolboxApp::helper_source() {
            Some(path) => {
                let outcome = app.ops.replace_screenrender(&path);
                app.report(outcome, "ScreenRender 已替换为拦截程序");
                app.refresh_replace_status();
            }
            None => app.state.push_message(UiMessage::Error(
                "无法定位当前程序目录下的 ScreenRender_Helper.exe".into(),
            )),
        },
        UiMessage::RestoreScreenRender => {
            let outcome = app.ops.restore_screenrender();
            app.report(outcome, "原始 ScreenRender 已还原");
            app.refresh_replace_status();
        }
        UiMessage::ReadInterceptedCommand => {
            let path = Path::new(SCRIPT_DIR).join("SCCMD.txt");
            match std::fs::read_to_string(&path) {
                Ok(command) => app.state.push_message(UiMessage::Toast(command)),
                Err(_) => app
                    .state
                    .push_message(UiMessage::Toast("未拦截到控制命令参数".into())),
            }
        }
        UiMessage::RegisterHotkey { id, mods, vk } => {
            let outcome = app.ops.platform.register_hotkey(id, mods, vk);
            app.report(outcome, "全局热键已注册");
        }
        UiMessage::CallDll(index) => {
            let specs = dll_functions();
            match specs.get(index) {
                Some(spec) => {
                    let path = app.ops.config.student_path.join(spec.relative_path);
                    match app.ops.platform.call_dll(&path, spec.func) {
                        Ok(DllResult::I32(value)) => app.state.push_message(UiMessage::Toast(
                            format!("DLL 调用成功（返回值 {value}）"),
                        )),
                        Ok(DllResult::U32(value)) => app.state.push_message(UiMessage::Toast(
                            format!("DLL 调用成功（返回值 {value}）"),
                        )),
                        Err(error) => app.state.push_message(UiMessage::Error(error.to_string())),
                    }
                }
                None => app
                    .state
                    .push_message(UiMessage::Toast("未知的 DLL 调用".into())),
            }
        }
        UiMessage::TeacherIpChanged(ip) => {
            app.state.teacher_ip = ip;
        }
        UiMessage::FullCommandChanged(command) => {
            app.state.full_command = command;
        }
        UiMessage::GenerateCommand => match command::generate_command(&app.state.teacher_ip) {
            Ok(generated) => {
                app.state.full_command = generated.clone();
                app.save_command(&generated, "广播命令已保存");
            }
            Err(error) => app
                .state
                .push_message(UiMessage::Toast(format!("生成失败：{error}"))),
        },
        UiMessage::SaveFullCommand => {
            let command = app.state.full_command.clone();
            app.save_command(&command, "广播命令已保存");
        }
        UiMessage::AutoReplaceLocalIp => match command::replace_local_ip(&app.state.full_command) {
            Ok(replaced) => {
                app.state.full_command = replaced.clone();
                app.save_command(&replaced, "本地 IP 已替换并保存");
            }
            Err(error) => app
                .state
                .push_message(UiMessage::Toast(format!("替换失败：{error}"))),
        },
        UiMessage::ExtractCommandFromLog => match command::command_from_log() {
            Ok(extracted) => {
                app.state.full_command = extracted.clone();
                app.save_command(&extracted, "已从日志提取广播命令");
            }
            Err(error) => app
                .state
                .push_message(UiMessage::Toast(format!("提取失败：{error}"))),
        },
        UiMessage::CopyCommand => {
            let command = app.state.full_command.clone();
            if command.is_empty() {
                app.state
                    .push_message(UiMessage::Toast("没有可复制的命令".into()));
            } else {
                app.state
                    .push_message(UiMessage::Toast("命令已复制到剪贴板".into()));
                return iced::clipboard::write(command);
            }
        }
        UiMessage::ThemeChanged(light) => {
            app.state.theme_light = light;
            app.ops.config.theme_light = light;
            if app.save_config() {
                app.state.push_message(UiMessage::Toast(
                    if light {
                        "已切换为浅色主题"
                    } else {
                        "已切换为深色主题"
                    }
                    .into(),
                ));
            }
        }
        UiMessage::OpacityChanged(opacity) => {
            let opacity = opacity.clamp(0.0, 1.0);
            app.state.bg_opacity = opacity;
            app.ops.config.bg_opacity = opacity;
        }
        UiMessage::OpacityReleased => {
            if app.save_config() {
                app.state.push_message(UiMessage::Toast(format!(
                    "背景不透明度已保存（{:.0}%）",
                    app.state.bg_opacity * 100.0
                )));
            }
        }
        UiMessage::PickFont => {
            let picked = rfd::FileDialog::new()
                .add_filter("字体文件", &["ttf", "otf", "ttc", "otc"])
                .pick_file();
            if let Some(path) = picked {
                match crate::theme::load_font(&path) {
                    Ok((bytes, _)) if !crate::theme::font_supports_chinese(&bytes) => {
                        app.state.push_message(UiMessage::Error(
                            "该字体不包含中文字形，请选择支持中文的字体（例如微软雅黑）".into(),
                        ));
                    }
                    Ok(_) => {
                        app.state.font_path = Some(path.clone());
                        app.ops.config.font_path = Some(path);
                        if app.save_config() {
                            app.state.push_message(UiMessage::Toast(
                                "字体已保存，重启程序后生效".into(),
                            ));
                        }
                    }
                    Err(error) => {
                        app.state
                            .push_message(UiMessage::Error(format!("字体加载失败：{error}")));
                    }
                }
            }
        }
        UiMessage::PickBackground => {
            let picked = rfd::FileDialog::new()
                .add_filter("图片文件", &["png", "jpg", "jpeg"])
                .pick_file();
            if let Some(path) = picked {
                app.state.bg_path = Some(path.clone());
                app.ops.config.bg_path = Some(path);
                app.save_config();
                app.sync_background();
            }
        }
        UiMessage::ClearAppearance => {
            app.state.font_path = None;
            app.state.bg_path = None;
            app.ops.config.font_path = None;
            app.ops.config.bg_path = None;
            app.sync_background();
            if app.save_config() {
                app.state.push_message(UiMessage::Toast(
                    "外观路径记忆已清除，重启程序后字体恢复默认".into(),
                ));
            }
        }
        UiMessage::ConfirmAutodeskRename(confirmed) => {
            app.state.confirm_autodesk(confirmed);
            if confirmed {
                app.rename_autodesk();
            }
        }
        UiMessage::OpenGithub => {
            use std::os::windows::process::CommandExt;

            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            match std::process::Command::new("cmd")
                .args(["/C", "start", "", GITHUB_URL])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
            {
                Ok(_) => {}
                Err(error) => app.state.push_message(UiMessage::Error(error.to_string())),
            }
        }
        UiMessage::ShowHome => {
            app.state.view = ViewMode::Home;
        }
        UiMessage::ShowAdvanced => {
            app.state.view = ViewMode::Advanced;
        }
        UiMessage::ToggleClassOption(step, on) => {
            if class_button_action(&app.state) == ClassButton::Start {
                app.state.class_options.set(step, on);
                app.ops.config.class_options = app.state.class_options;
                app.save_config();
            }
        }
        UiMessage::StartClass => {
            return match start_action(&app.state) {
                ClassAction::Ignore => Task::none(),
                ClassAction::Retry => {
                    app.state.class_error = None;
                    dispatch_class_step(app)
                }
                ClassAction::Begin => {
                    app.state.class_error = None;
                    app.state.class_run = Some(ClassRun::new(start_steps(app.state.class_options)));
                    dispatch_class_step(app)
                }
            }
        }
        UiMessage::ClassStepFinished { step, outcome } => {
            let is_current = app
                .state
                .class_run
                .as_ref()
                .is_some_and(|run| run.current() == Some(step));
            if !is_current {
                return Task::none();
            }
            let guard = match outcome {
                Ok(ClassStepOutcome::GuardStarted(pid)) => Some(pid),
                Ok(ClassStepOutcome::Done) => None,
                Err(error) => {
                    if let Some(run) = app.state.class_run.as_mut() {
                        run.fail_current();
                    }
                    let message = format!("{} 失败：{error}", class_step_label(step));
                    app.state.class_error = Some(message.clone());
                    app.state.push_message(UiMessage::Error(message));
                    return Task::none();
                }
            };
            if let Some(pid) = guard {
                app.state.net_guard_pid = Some(pid);
                app.persist_guard_pids();
            }
            let finished = {
                let Some(run) = app.state.class_run.as_mut() else {
                    return Task::none();
                };
                run.complete_current();
                run.finished()
            };
            return if finished {
                app.state.class_active = true;
                app.ops.config.class_active = true;
                app.refresh_replace_status();
                if app.save_config() {
                    app.state
                        .push_message(UiMessage::Toast("上课准备完成".into()));
                }
                Task::none()
            } else {
                dispatch_class_step(app)
            };
        }
        UiMessage::EndClass => {
            return match end_action(&app.state) {
                ClassAction::Ignore => Task::none(),
                ClassAction::Retry => {
                    app.state.class_error = None;
                    dispatch_end_step(app)
                }
                ClassAction::Begin => {
                    let service_running = matches!(
                        app.ops.platform.service_status("MMPC"),
                        Ok(ServiceStatus::Running)
                    );
                    app.refresh_replace_status();
                    let snapshot = ClassSnapshot {
                        net_guard_active: app.state.net_guard_pid.is_some(),
                        screenrender_replaced: app.state.replace_installed,
                        service_running,
                    };
                    app.state.class_error = None;
                    app.state.end_run = Some(EndRun::new(end_steps(snapshot)));
                    dispatch_end_step(app)
                }
            }
        }
        UiMessage::EndStepFinished { step, outcome } => {
            let is_current = app
                .state
                .end_run
                .as_ref()
                .is_some_and(|run| run.current() == Some(step));
            if !is_current {
                return Task::none();
            }
            if let Err(error) = outcome {
                if let Some(run) = app.state.end_run.as_mut() {
                    run.fail_current();
                }
                let message = format!("{} 失败：{error}", end_step_label(step));
                app.state.class_error = Some(message.clone());
                app.state.push_message(UiMessage::Error(message));
                return Task::none();
            }
            if step == EndStep::StopNetworkGuard {
                app.state.net_guard_pid = None;
                app.persist_guard_pids();
            }
            let finished = {
                let Some(run) = app.state.end_run.as_mut() else {
                    return Task::none();
                };
                run.complete_current();
                run.finished()
            };
            return if finished {
                let was_active = app.state.class_active;
                app.state.class_active = false;
                app.ops.config.class_active = false;
                app.state.class_run = None;
                app.state.end_run = None;
                app.state.class_error = None;
                app.refresh_replace_status();
                if app.save_config() {
                    app.state.push_message(UiMessage::Toast(
                        if was_active {
                            "已结束上课"
                        } else {
                            "已放弃本次上课"
                        }
                        .into(),
                    ));
                }
                Task::none()
            } else {
                dispatch_end_step(app)
            };
        }
    }
    Task::none()
}

fn view(app: &ToolboxApp) -> Element<'_, UiMessage> {
    let switch = row![
        button("上课")
            .on_press(UiMessage::ShowHome)
            .style(if app.state.view == ViewMode::Home {
                button::primary
            } else {
                button::secondary
            }),
        button("高级").on_press(UiMessage::ShowAdvanced).style(
            if app.state.view == ViewMode::Advanced {
                button::primary
            } else {
                button::secondary
            }
        ),
    ]
    .spacing(4);

    let toast: Element<'_, UiMessage> = match &app.state.toast {
        Some(message) => container(
            row![
                text(message.as_str()).width(Length::Fill),
                button("×").on_press(UiMessage::DismissToast),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
        )
        .padding([6, 10])
        .width(Length::Fill)
        .style(container::rounded_box)
        .into(),
        None => text("").into(),
    };

    let content: Element<'_, UiMessage> = match app.state.view {
        ViewMode::Home => scrollable(home::view(&app.state))
            .height(Length::Fill)
            .width(Length::Fill)
            .into(),
        ViewMode::Advanced => {
            let tab_buttons: Vec<Element<'_, UiMessage>> = TABS
                .iter()
                .enumerate()
                .map(|(index, label)| {
                    let selected = app.selected == index;
                    button(*label)
                        .on_press(UiMessage::SelectTab(index))
                        .style(if selected {
                            button::primary
                        } else {
                            button::secondary
                        })
                        .into()
                })
                .collect();
            let tabs = Row::with_children(tab_buttons).spacing(4).wrap();
            let page = scrollable(app.page())
                .height(Length::Fill)
                .width(Length::Fill);
            column![tabs, page].spacing(8).into()
        }
    };

    let log_section: Element<'_, UiMessage> = if app.state.logs_open {
        let lines: Vec<Element<'_, UiMessage>> = app
            .state
            .logs
            .iter()
            .map(|line| text(line.as_str()).size(12).into())
            .collect();
        let body: Element<'_, UiMessage> = if lines.is_empty() {
            text("暂无日志").size(12).into()
        } else {
            Column::with_children(lines).spacing(2).into()
        };
        let panel = container(scrollable(body).height(140))
            .padding(8)
            .width(Length::Fill)
            .style(container::rounded_box);
        column![
            row![
                button("收起日志").on_press(UiMessage::ToggleLogs),
                button("清空日志").on_press(UiMessage::ClearLogs),
            ]
            .spacing(8),
            panel,
        ]
        .spacing(6)
        .into()
    } else {
        button("展开日志").on_press(UiMessage::ToggleLogs).into()
    };

    let main = column![switch, toast, content, log_section]
        .spacing(8)
        .padding(12)
        .width(Length::Fill)
        .height(Length::Fill);

    let mut root: Element<'_, UiMessage> = match &app.bg_handle {
        Some(handle) => {
            let background = image(handle.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Cover)
                .opacity(app.state.bg_opacity);
            stack![
                background,
                container(main).width(Length::Fill).height(Length::Fill)
            ]
            .into()
        }
        None => container(main)
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
    };

    if app.state.confirm_autodesk_rename {
        let dialog = container(
            column![
                text("首次启动").size(20),
                text("是否重命名 Autodesk 冲突 DLL（AdSyncNamespace.dll）？"),
                row![
                    button("确认").on_press(UiMessage::ConfirmAutodeskRename(true)),
                    button("取消").on_press(UiMessage::ConfirmAutodeskRename(false)),
                ]
                .spacing(8),
            ]
            .spacing(12),
        )
        .padding(20)
        .width(Length::Fixed(460.0))
        .style(container::bordered_box);

        root = stack![root, container(dialog).center(Length::Fill)].into();
    }

    root
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::app::{
        class_button_action, end_action, start_action, ClassAction, ClassButton, ToolboxApp,
    };
    use crate::state::AppState;
    use toolbox_core::{ClassOptions, ClassRun, ClassStep, Config, EndRun, EndStep};

    #[test]
    fn helper_source_points_next_to_the_running_executable() {
        match ToolboxApp::helper_source() {
            Some(path) => {
                assert!(
                    path.ends_with("ScreenRender_Helper.exe"),
                    "{}",
                    path.display()
                );
                assert_eq!(
                    path.parent(),
                    std::env::current_exe()
                        .ok()
                        .and_then(|exe| exe.parent().map(Path::to_path_buf))
                        .as_deref()
                );
            }
            None => panic!("current exe has no parent directory"),
        }
    }

    #[test]
    fn class_button_action_follows_active_state() {
        let mut state = AppState::new(vec![], &Config::default());
        assert_eq!(class_button_action(&state), ClassButton::Start);
        state.class_active = true;
        assert_eq!(class_button_action(&state), ClassButton::End);
        state.class_run = Some(ClassRun::new(vec![ClassStep::StopService]));
        assert_eq!(class_button_action(&state), ClassButton::Busy);
    }

    #[test]
    fn empty_options_cannot_start_a_class() {
        let mut state = AppState::new(vec![], &Config::default());
        state.class_options = ClassOptions {
            stop_service: false,
            unlock_network: false,
            replace_screenrender: false,
            suspend_student: false,
        };
        assert_eq!(start_action(&state), ClassAction::Ignore);
    }

    #[test]
    fn start_action_covers_idle_running_failed_and_ending() {
        let mut state = AppState::new(vec![], &Config::default());
        assert_eq!(start_action(&state), ClassAction::Begin);

        state.class_active = true;
        assert_eq!(start_action(&state), ClassAction::Ignore);
        state.class_active = false;

        state.class_run = Some(ClassRun::new(vec![ClassStep::StopService]));
        assert_eq!(start_action(&state), ClassAction::Ignore);
        if let Some(run) = state.class_run.as_mut() {
            run.begin_current();
        }
        assert_eq!(start_action(&state), ClassAction::Ignore);
        if let Some(run) = state.class_run.as_mut() {
            run.fail_current();
        }
        assert_eq!(start_action(&state), ClassAction::Retry);

        state.end_run = Some(EndRun::new(vec![EndStep::RestoreStudent]));
        assert_eq!(start_action(&state), ClassAction::Ignore);
    }

    #[test]
    fn end_action_covers_idle_running_failed_and_rollback() {
        let mut state = AppState::new(vec![], &Config::default());
        assert_eq!(end_action(&state), ClassAction::Ignore);

        state.class_active = true;
        assert_eq!(end_action(&state), ClassAction::Begin);
        state.class_active = false;

        state.class_run = Some(ClassRun::new(vec![ClassStep::StopService]));
        assert_eq!(end_action(&state), ClassAction::Ignore);
        if let Some(run) = state.class_run.as_mut() {
            run.begin_current();
            run.fail_current();
        }
        assert_eq!(end_action(&state), ClassAction::Begin);

        state.end_run = Some(EndRun::new(vec![EndStep::RestoreStudent]));
        assert_eq!(end_action(&state), ClassAction::Ignore);
        if let Some(run) = state.end_run.as_mut() {
            run.begin_current();
            run.fail_current();
        }
        assert_eq!(end_action(&state), ClassAction::Retry);
    }
}
