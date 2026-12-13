use super::keep_available;
use super::session::{PROCESS_NAME_UNAVAILABLE, SessionSource, SessionVisit};
use super::{AppError, AudioController, Context, Result};
use crate::windows_app::process::{ProcessInfo, ProcessNameResolver};

impl AudioController {
    pub(in crate::windows_app) fn session_processes(
        &self,
        processes: &mut Vec<ProcessInfo>,
    ) -> Result<bool> {
        collect_session_processes(self, processes)
    }
}

fn collect_session_processes<S: SessionSource>(
    source: S,
    processes: &mut Vec<ProcessInfo>,
) -> Result<bool> {
    let mut failure = None;
    let mut names = ProcessNameResolver::default();
    let enumeration = source.visit_controls(true, &mut |_, visit| {
        let (control, name) = match visit {
            SessionVisit::Session(control, name) => (control, name),
            SessionVisit::ScannedOutput => return,
            SessionVisit::Unreadable(error) => {
                failure.get_or_insert(error);
                return;
            }
        };
        if control.pid == 0 {
            return;
        }
        let expired = control.expired().context("IAudioSessionControl::GetState");
        if keep_available(expired, &mut failure) == Some(true) {
            return;
        }
        if S::session_name(&mut names, &control, name).is_none() {
            failure.get_or_insert(AppError::from(PROCESS_NAME_UNAVAILABLE));
        }
    });
    names.append_resolved(processes);
    match failure.or(enumeration.err()) {
        Some(error) if processes.is_empty() => Err(error),
        Some(_) => Ok(false),
        None => Ok(true),
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_session::{NamedSession, Outputs, session};
    use super::*;
    use crate::windows_app::process::{ListCoverage, ProcessList};

    fn picker_session(pid: u32, expired: bool) -> NamedSession {
        let mut session = session("picker", false);
        session.state.expired.set(expired);
        session.control.pid = pid;
        session
    }

    #[test]
    fn picker_excludes_a_pid_only_after_all_its_sessions_expire() {
        let mut list = ProcessList::default();
        let rows = [(10, true), (20, true), (20, false), (20, false)]
            .map(|(pid, expired)| ("test", picker_session(pid, expired).visit()));
        let events = rows
            .into_iter()
            .chain([("test", picker_session(30, true).unresolved())]);
        let result =
            list.refresh(|next| collect_session_processes(Outputs::new(events, None), next));
        assert_eq!(result, (true, None));
        assert_eq!(list.coverage, ListCoverage::Complete);
        assert_eq!(
            list.rows,
            [ProcessInfo {
                pid: 20,
                name: "game.exe".into()
            }]
        );
    }

    #[test]
    fn a_partial_audio_list_preserves_the_pids_available_for_selection() {
        let mut rows = Vec::new();
        let partial = Outputs::new(
            [("test", picker_session(10, false).visit())],
            Some("second output is unavailable"),
        );
        assert!(!collect_session_processes(partial, &mut rows).unwrap());
        assert_eq!(rows[0].pid, 10);
        rows.clear();
        let failure = SessionVisit::Unreadable("GetSession failed".into());
        let error = collect_session_processes(Outputs::new([("test", failure)], None), &mut rows)
            .unwrap_err();
        assert_eq!(error, "GetSession failed");
        assert!(rows.is_empty());
    }

    #[test]
    fn empty_picker_distinguishes_unreadable_outputs_and_pids_from_a_healthy_empty_scan() {
        let scan = |error, expired| {
            let source = Outputs::new([("test", picker_session(42, expired).unresolved())], error);
            collect_session_processes(source, &mut Vec::new())
        };
        assert!(scan(None, true).unwrap());
        let detail = "output activation failed";
        assert_eq!(scan(Some(detail), true).unwrap_err(), detail);
        let error = scan(None, false).unwrap_err();
        assert!(error.contains("process name") && !error.contains("42"));
    }
}
