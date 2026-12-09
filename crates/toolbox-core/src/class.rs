use serde::{Deserialize, Serialize};

/// The steps a teacher can include in the one-click class start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassOptions {
    #[serde(rename = "stopService")]
    pub stop_service: bool,
    #[serde(rename = "unlockNetwork")]
    pub unlock_network: bool,
    #[serde(rename = "replaceScreenrender")]
    pub replace_screenrender: bool,
    #[serde(rename = "suspendStudent")]
    pub suspend_student: bool,
}

impl Default for ClassOptions {
    fn default() -> Self {
        Self {
            stop_service: true,
            unlock_network: true,
            replace_screenrender: true,
            suspend_student: true,
        }
    }
}

impl ClassOptions {
    pub fn enabled(&self, step: ClassStep) -> bool {
        match step {
            ClassStep::StopService => self.stop_service,
            ClassStep::UnlockNetwork => self.unlock_network,
            ClassStep::ReplaceScreenRender => self.replace_screenrender,
            ClassStep::SuspendStudent => self.suspend_student,
        }
    }

    pub fn set(&mut self, step: ClassStep, value: bool) {
        match step {
            ClassStep::StopService => self.stop_service = value,
            ClassStep::UnlockNetwork => self.unlock_network = value,
            ClassStep::ReplaceScreenRender => self.replace_screenrender = value,
            ClassStep::SuspendStudent => self.suspend_student = value,
        }
    }

    pub fn any(&self) -> bool {
        self.stop_service
            || self.unlock_network
            || self.replace_screenrender
            || self.suspend_student
    }
}

/// Start steps, in execution order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassStep {
    StopService,
    UnlockNetwork,
    ReplaceScreenRender,
    SuspendStudent,
}

/// End steps, in execution order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndStep {
    StopNetworkGuard,
    RestoreScreenRender,
    StartService,
    RestoreStudent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    Pending,
    Running,
    Done,
    Failed,
}

/// The machine state observed just before a class ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClassSnapshot {
    pub net_guard_active: bool,
    pub screenrender_replaced: bool,
    pub service_running: bool,
}

pub fn start_steps(options: ClassOptions) -> Vec<ClassStep> {
    [
        ClassStep::StopService,
        ClassStep::UnlockNetwork,
        ClassStep::ReplaceScreenRender,
        ClassStep::SuspendStudent,
    ]
    .into_iter()
    .filter(|step| options.enabled(*step))
    .collect()
}

/// Builds the end plan from what is actually running or replaced, so steps
/// whose preconditions are gone are skipped instead of failing.
pub fn end_steps(snapshot: ClassSnapshot) -> Vec<EndStep> {
    let mut steps = Vec::new();
    if snapshot.net_guard_active {
        steps.push(EndStep::StopNetworkGuard);
    }
    if snapshot.screenrender_replaced {
        steps.push(EndStep::RestoreScreenRender);
    }
    if !snapshot.service_running {
        steps.push(EndStep::StartService);
    }
    steps.push(EndStep::RestoreStudent);
    steps
}

/// Progress through an ordered list of steps. It only tracks state; the
/// caller executes each step and reports success or failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run<T> {
    steps: Vec<T>,
    states: Vec<StepState>,
    current: Option<usize>,
}

pub type ClassRun = Run<ClassStep>;
pub type EndRun = Run<EndStep>;

impl<T: Copy + PartialEq> Run<T> {
    pub fn new(steps: Vec<T>) -> Self {
        let current = (!steps.is_empty()).then_some(0);
        let states = vec![StepState::Pending; steps.len()];
        Self {
            steps,
            states,
            current,
        }
    }

    pub fn begin_current(&mut self) -> Option<T> {
        let index = self.current?;
        *self.states.get_mut(index)? = StepState::Running;
        self.steps.get(index).copied()
    }

    pub fn complete_current(&mut self) {
        let Some(index) = self.current else {
            return;
        };
        if let Some(state) = self.states.get_mut(index) {
            *state = StepState::Done;
        }
        self.current = self
            .states
            .iter()
            .position(|state| *state != StepState::Done);
    }

    pub fn fail_current(&mut self) {
        let Some(index) = self.current else {
            return;
        };
        if let Some(state) = self.states.get_mut(index) {
            *state = StepState::Failed;
        }
    }

    pub fn retry_current(&mut self) -> Option<T> {
        let index = self.current?;
        if self.states.get(index) == Some(&StepState::Failed) {
            self.begin_current()
        } else {
            None
        }
    }

    pub fn current(&self) -> Option<T> {
        self.current
            .and_then(|index| self.steps.get(index))
            .copied()
    }

    pub fn state(&self, step: T) -> StepState {
        self.steps
            .iter()
            .position(|candidate| *candidate == step)
            .and_then(|index| self.states.get(index).copied())
            .unwrap_or(StepState::Pending)
    }

    pub fn finished(&self) -> bool {
        self.states.iter().all(|state| *state == StepState::Done)
    }

    pub fn failed_step(&self) -> Option<T> {
        self.states
            .iter()
            .position(|state| *state == StepState::Failed)
            .and_then(|index| self.steps.get(index).copied())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_options() -> ClassOptions {
        ClassOptions::default()
    }

    #[test]
    fn start_steps_follow_the_fixed_order_and_honor_options() {
        let options = ClassOptions {
            stop_service: true,
            unlock_network: false,
            replace_screenrender: true,
            suspend_student: true,
        };
        assert_eq!(
            start_steps(options),
            vec![
                ClassStep::StopService,
                ClassStep::ReplaceScreenRender,
                ClassStep::SuspendStudent,
            ]
        );
    }

    #[test]
    fn all_options_off_produce_an_empty_plan() {
        let options = ClassOptions {
            stop_service: false,
            unlock_network: false,
            replace_screenrender: false,
            suspend_student: false,
        };
        assert!(!options.any());
        assert!(start_steps(options).is_empty());
        assert!(ClassRun::new(start_steps(options)).finished());
    }

    #[test]
    fn run_advances_on_success_and_stays_on_failure() {
        let mut run = ClassRun::new(start_steps(all_options()));
        assert_eq!(run.current(), Some(ClassStep::StopService));
        assert_eq!(run.begin_current(), Some(ClassStep::StopService));
        assert_eq!(run.state(ClassStep::StopService), StepState::Running);
        run.complete_current();
        assert_eq!(run.state(ClassStep::StopService), StepState::Done);
        assert_eq!(run.current(), Some(ClassStep::UnlockNetwork));

        run.begin_current();
        run.fail_current();
        assert_eq!(run.state(ClassStep::UnlockNetwork), StepState::Failed);
        assert_eq!(run.current(), Some(ClassStep::UnlockNetwork));
        assert_eq!(run.failed_step(), Some(ClassStep::UnlockNetwork));
        assert!(!run.finished());
    }

    #[test]
    fn retry_reruns_only_the_failed_step() {
        let mut run = ClassRun::new(start_steps(all_options()));
        run.begin_current();
        run.fail_current();
        assert_eq!(run.retry_current(), Some(ClassStep::StopService));
        assert_eq!(run.state(ClassStep::StopService), StepState::Running);
        assert_eq!(run.state(ClassStep::UnlockNetwork), StepState::Pending);
    }

    #[test]
    fn end_steps_filter_by_observed_state_and_keep_order() {
        let snapshot = ClassSnapshot {
            net_guard_active: true,
            screenrender_replaced: false,
            service_running: false,
        };
        assert_eq!(
            end_steps(snapshot),
            vec![
                EndStep::StopNetworkGuard,
                EndStep::StartService,
                EndStep::RestoreStudent
            ]
        );

        let idle = ClassSnapshot {
            net_guard_active: false,
            screenrender_replaced: true,
            service_running: true,
        };
        assert_eq!(
            end_steps(idle),
            vec![EndStep::RestoreScreenRender, EndStep::RestoreStudent]
        );
    }

    #[test]
    fn options_report_and_toggle_each_step() {
        let mut options = all_options();
        assert!(options.enabled(ClassStep::UnlockNetwork));
        options.set(ClassStep::UnlockNetwork, false);
        assert!(!options.enabled(ClassStep::UnlockNetwork));
        assert!(options.any());
    }
}
