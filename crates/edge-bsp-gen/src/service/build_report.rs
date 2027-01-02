use std::cell::{Cell, RefCell};

use log::{debug, info, warn};

/// Counts warnings, and remembers which limits a level exceeded.
#[derive(Default)]
pub(super) struct BuildReport {
    total_big_warn: Cell<u32>,
    total_small_warn: Cell<u32>,
    soft_limits: RefCell<Vec<(String, &'static str)>>,
    hard_limits: RefCell<Vec<(String, &'static str)>>,
    v5_switches: RefCell<Vec<(String, &'static str)>>,
}

impl BuildReport {
    /// `PrintWarn`
    pub(super) fn warn(&self, message: &str) {
        warn!("GLBSP: {message}");
        self.total_big_warn.set(self.total_big_warn.get() + 1);
    }

    /// `PrintMiniWarn`.  EDGE did not show these messages, only their number.
    pub(super) fn mini_warn(&self, message: &str) {
        debug!("GLBSP: Warning: {message}");
        self.total_small_warn.set(self.total_small_warn.get() + 1);
    }

    /// A problem for old ports only (`MarkSoftFailure`).
    pub(super) fn mark_soft_failure(&self, level: &str, problem: &'static str) {
        mark(&self.soft_limits, level, problem);
    }

    /// A problem for all ports (`MarkHardFailure`).
    pub(super) fn mark_hard_failure(&self, level: &str, problem: &'static str) {
        mark(&self.hard_limits, level, problem);
    }

    /// The level is too large for V2 (`MarkV5Switch`).
    pub(super) fn mark_v5_switch(&self, level: &str, problem: &'static str) {
        mark(&self.v5_switches, level, problem);
    }

    /// Alert the user if any levels failed to build properly (`ReportFailedLevels`).
    pub(super) fn show(&self) {
        info!("GLBSP: Total serious warnings: {}", self.total_big_warn.get());
        info!("GLBSP: Total minor warnings: {}", self.total_small_warn.get());

        let soft = self.soft_limits.borrow();
        let v5 = self.v5_switches.borrow();
        let hard = self.hard_limits.borrow();
        if soft.is_empty() && v5.is_empty() && hard.is_empty() {
            info!("GLBSP: All levels were built successfully.");
            return;
        }

        info!("GLBSP: *** Problem Report ***");
        show_problems(
            &soft,
            "POTENTIAL FAILURES.  The following levels should work in a\n\
             modern Doom port, but may fail (or even crash) in older ports.",
        );
        show_problems(
            &v5,
            "V5 FORMAT UPGRADES.  The following levels require a Doom port\n\
             which supports V5 GL-Nodes, otherwise they will fail (or crash).",
        );
        show_problems(
            &hard,
            "ERRORS.  The following levels failed to be built, and won't\n\
             work in any Doom port (and may even crash it).",
        );
        info!("GLBSP: End of problem report.");
    }
}

/// Each problem of a level is reported only once.
fn mark(
    problems: &RefCell<Vec<(String, &'static str)>>,
    level: &str,
    problem: &'static str,
) {
    let mut problems = problems.borrow_mut();
    if !problems.iter().any(|(l, p)| l == level && *p == problem) {
        problems.push((level.to_owned(), problem));
    }
}

fn show_problems(problems: &[(String, &'static str)], heading: &str) {
    if problems.is_empty() {
        return;
    }
    info!("GLBSP: {heading}");
    for (level, problem) in problems {
        info!("GLBSP: {level:<8}: {problem}");
    }
}
