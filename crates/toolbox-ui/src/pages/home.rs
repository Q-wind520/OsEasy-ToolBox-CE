use iced::widget::{button, column, container, row, text, Column};
use iced::{Alignment, Element, Length};
use toolbox_core::{ClassOptions, ClassStep, StepState};

use crate::state::{AppState, UiMessage};

const STEPS: [(ClassStep, &str, &str); 4] = [
    (
        ClassStep::StopService,
        "停止根服务",
        "停止 MMPC 根服务，释放被占用的屏幕文件。",
    ),
    (
        ClassStep::UnlockNetwork,
        "解锁网络",
        "启动后台守护并停止网络管控，不可逆。",
    ),
    (
        ClassStep::ReplaceScreenRender,
        "替换 ScreenRender",
        "用拦截程序替换屏幕渲染组件，需要先停止根服务。",
    ),
    (
        ClassStep::SuspendStudent,
        "挂起学生端",
        "暂停学生端进程，下课时自动恢复。",
    ),
];

pub fn primary_label(state: &AppState) -> &'static str {
    if state.end_step_failed() {
        return "重试结束上课";
    }
    if state.end_run.is_some() {
        return "正在结束…";
    }
    if state.class_step_failed() {
        return "重试开始上课";
    }
    if state.class_running() {
        return "正在执行…";
    }
    if state.class_active {
        "结束上课"
    } else {
        "开始上课"
    }
}

pub fn class_status_label(state: &AppState) -> &'static str {
    if state.end_step_failed() {
        return "已暂停";
    }
    if state.end_run.is_some() {
        return "正在结束";
    }
    if state.class_step_failed() {
        return "已暂停";
    }
    if state.class_running() {
        return "进行中";
    }
    if state.class_active {
        "已上课"
    } else {
        "未开始"
    }
}

pub fn step_state_label(state: StepState) -> &'static str {
    match state {
        StepState::Pending => "待执行",
        StepState::Running => "进行中",
        StepState::Done => "完成",
        StepState::Failed => "失败",
    }
}

pub fn step_state(state: &AppState, step: ClassStep) -> StepState {
    if let Some(run) = &state.class_run {
        return run.state(step);
    }
    if state.class_active && state.class_options.enabled(step) {
        StepState::Done
    } else {
        StepState::Pending
    }
}

fn primary_press(state: &AppState) -> Option<UiMessage> {
    if state.end_step_failed() {
        return Some(UiMessage::EndClass);
    }
    if state.class_step_failed() {
        return Some(UiMessage::StartClass);
    }
    if state.class_running() || state.end_run.is_some() {
        return None;
    }
    if !state.class_active && !state.class_options.any() {
        return None;
    }
    Some(if state.class_active {
        UiMessage::EndClass
    } else {
        UiMessage::StartClass
    })
}

/// Available after a failed start so a teacher can undo the steps that did
/// run instead of being stuck retrying a step that cannot succeed.
fn abort_press(state: &AppState) -> Option<UiMessage> {
    (state.class_step_failed() && state.end_run.is_none()).then_some(UiMessage::EndClass)
}

fn options_locked(state: &AppState) -> bool {
    state.class_active || state.class_run.is_some() || state.end_run.is_some()
}

fn selected_count(options: ClassOptions) -> usize {
    STEPS
        .iter()
        .filter(|(step, _, _)| options.enabled(*step))
        .count()
}

pub fn view(state: &AppState) -> Element<'_, UiMessage> {
    let mut status_lines = column![
        text("上课状态").size(14),
        text(class_status_label(state)).size(24),
        text(format!(
            "已选择 {} / 4 个步骤",
            selected_count(state.class_options)
        ))
        .size(12),
    ]
    .spacing(4);
    if let Some(error) = &state.class_error {
        status_lines = status_lines.push(text(format!("错误：{error}")).size(12));
    }
    let status = container(status_lines)
        .padding(12)
        .width(Length::Fill)
        .style(container::rounded_box);

    let primary = button(text(primary_label(state)).size(18))
        .on_press_maybe(primary_press(state))
        .style(button::primary)
        .width(Length::Fill)
        .padding(12);

    let abort = abort_press(state).map(|message| {
        button("放弃并恢复")
            .on_press(message)
            .style(button::secondary)
            .width(Length::Fill)
            .padding(10)
    });

    let locked = options_locked(state);
    let rows: Vec<Element<'_, UiMessage>> = STEPS
        .iter()
        .map(|(step, title, hint)| {
            let enabled = state.class_options.enabled(*step);
            let current = step_state(state, *step);
            let mut cells: Vec<Element<'_, UiMessage>> = vec![
                button(if enabled { "☑" } else { "☐" })
                    .on_press_maybe(
                        (!locked).then_some(UiMessage::ToggleClassOption(*step, !enabled)),
                    )
                    .into(),
                column![text(*title), text(*hint).size(12)]
                    .width(Length::Fill)
                    .into(),
                text(step_state_label(current)).into(),
            ];
            if current == StepState::Failed && state.end_run.is_none() {
                cells.push(button("重试").on_press(UiMessage::StartClass).into());
            }
            row(cells).spacing(8).align_y(Alignment::Center).into()
        })
        .collect();

    let mut hints: Vec<Element<'_, UiMessage>> = Vec::new();
    if state.class_options.unlock_network {
        hints.push(
            text("解锁网络不可逆：会停止网络管控服务并启动后台守护。")
                .size(12)
                .into(),
        );
    }
    if state.class_options.replace_screenrender {
        hints.push(
            text("替换 ScreenRender 依赖根服务已停止；只勾选此项时请先手动停止根服务。")
                .size(12)
                .into(),
        );
    }

    let mut content = column![text("一键上课").size(20), status, primary];
    if let Some(abort) = abort {
        content = content.push(abort);
    }
    if !state.class_active && !state.class_options.any() {
        content = content.push(text("请至少勾选一个步骤后再开始上课").size(12));
    }
    content = content.push(text("本节课的步骤").size(14));
    content = content.push(Column::with_children(rows).spacing(6));

    if !hints.is_empty() {
        content = content.push(
            container(Column::with_children(hints).spacing(4))
                .padding(10)
                .width(Length::Fill)
                .style(container::rounded_box),
        );
    }

    content.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{AppState, ViewMode};
    use toolbox_core::{ClassOptions, ClassRun, ClassStep, EndRun, EndStep, StepState};

    fn state() -> AppState {
        AppState::new(vec![], &toolbox_core::Config::default())
    }

    #[test]
    fn primary_label_switches_between_start_end_and_running() {
        let mut app = state();
        assert_eq!(primary_label(&app), "开始上课");
        app.class_active = true;
        assert_eq!(primary_label(&app), "结束上课");
        app.class_run = Some(ClassRun::new(vec![ClassStep::StopService]));
        assert_eq!(primary_label(&app), "正在执行…");
    }

    #[test]
    fn primary_label_offers_retry_after_a_failed_end_step() {
        let mut app = state();
        app.class_active = true;
        app.class_run = None;
        app.end_run = Some(EndRun::new(vec![EndStep::RestoreStudent]));
        if let Some(run) = app.end_run.as_mut() {
            run.begin_current();
            run.fail_current();
        }
        assert_eq!(primary_label(&app), "重试结束上课");
    }

    #[test]
    fn primary_label_offers_retry_after_a_failed_start_step() {
        let mut app = state();
        app.class_run = Some(ClassRun::new(vec![ClassStep::StopService]));
        if let Some(run) = app.class_run.as_mut() {
            run.begin_current();
            run.fail_current();
        }
        assert_eq!(primary_label(&app), "重试开始上课");
        assert_eq!(class_status_label(&app), "已暂停");
        assert!(matches!(primary_press(&app), Some(UiMessage::StartClass)));
    }

    #[test]
    fn status_label_covers_idle_running_and_active() {
        let mut app = state();
        assert_eq!(class_status_label(&app), "未开始");
        app.class_run = Some(ClassRun::new(vec![ClassStep::StopService]));
        assert_eq!(class_status_label(&app), "进行中");
        app.class_run = None;
        app.class_active = true;
        assert_eq!(class_status_label(&app), "已上课");
    }

    #[test]
    fn step_state_falls_back_to_done_for_an_activated_session() {
        let mut app = state();
        app.class_options = ClassOptions::default();
        app.class_active = true;
        assert_eq!(step_state(&app, ClassStep::StopService), StepState::Done);
        app.class_options.set(ClassStep::UnlockNetwork, false);
        assert_eq!(
            step_state(&app, ClassStep::UnlockNetwork),
            StepState::Pending
        );
    }

    #[test]
    fn state_labels_cover_every_step_state() {
        assert_eq!(step_state_label(StepState::Pending), "待执行");
        assert_eq!(step_state_label(StepState::Running), "进行中");
        assert_eq!(step_state_label(StepState::Done), "完成");
        assert_eq!(step_state_label(StepState::Failed), "失败");
    }

    #[test]
    fn view_mode_defaults_to_home() {
        assert_eq!(state().view, ViewMode::Home);
    }

    #[test]
    fn no_selected_step_disables_the_start_button() {
        let mut app = state();
        app.class_options = ClassOptions {
            stop_service: false,
            unlock_network: false,
            replace_screenrender: false,
            suspend_student: false,
        };
        assert_eq!(primary_label(&app), "开始上课");
        assert!(primary_press(&app).is_none());
    }

    #[test]
    fn failed_start_offers_a_rollback_until_the_end_run_starts() {
        let mut app = state();
        app.class_run = Some(ClassRun::new(vec![ClassStep::StopService]));
        if let Some(run) = app.class_run.as_mut() {
            run.begin_current();
            run.fail_current();
        }
        assert!(matches!(abort_press(&app), Some(UiMessage::EndClass)));
        app.end_run = Some(EndRun::new(vec![EndStep::RestoreStudent]));
        assert!(abort_press(&app).is_none());
    }

    #[test]
    fn failed_end_run_shows_paused_and_offers_a_retry() {
        let mut app = state();
        app.class_active = true;
        app.end_run = Some(EndRun::new(vec![EndStep::RestoreStudent]));
        if let Some(run) = app.end_run.as_mut() {
            run.begin_current();
            run.fail_current();
        }
        assert_eq!(class_status_label(&app), "已暂停");
        assert_eq!(primary_label(&app), "重试结束上课");
        assert!(matches!(primary_press(&app), Some(UiMessage::EndClass)));
    }

    #[test]
    fn end_retry_wins_when_both_runs_have_a_failed_step() {
        let mut app = state();
        app.class_run = Some(ClassRun::new(vec![ClassStep::StopService]));
        if let Some(run) = app.class_run.as_mut() {
            run.begin_current();
            run.fail_current();
        }
        app.end_run = Some(EndRun::new(vec![EndStep::RestoreStudent]));
        if let Some(run) = app.end_run.as_mut() {
            run.begin_current();
            run.fail_current();
        }
        assert_eq!(primary_label(&app), "重试结束上课");
        assert!(matches!(primary_press(&app), Some(UiMessage::EndClass)));
    }
}
