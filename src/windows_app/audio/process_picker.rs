use super::keep_available;
use super::session::{SessionSource, SessionVisit, SessionVisitor, unavailable_process_name};
use super::{AppError, AudioController, Context, Result};
use crate::windows_app::process::{ProcessInfo, ProcessNameResolver};

impl AudioController {
    pub(in crate::windows_app) fn session_processes(
        &self,
        processes: &mut Vec<ProcessInfo>,
    ) -> Result<bool> {
        collect_session_processes(processes, |visit| {
            self.visit_sessions(Some(&mut ProcessNameResolver::default()), None, visit)
        })
    }
}

fn collect_session_processes(
    processes: &mut Vec<ProcessInfo>,
    enumerate: impl FnOnce(&mut SessionVisitor<'_>) -> Result<()>,
) -> Result<bool> {
    let mut failure = None;
    let enumeration = enumerate(&mut |_, visit| {
        let (control, name) = match visit {
            SessionVisit::Session(control, name) => (control, name),
            SessionVisit::ScannedOutput => return,
            SessionVisit::Unreadable(error) => {
                failure.get_or_insert(error);
                return;
            }
        };
        let expired = control.expired().context("IAudioSessionControl::GetState");
        if keep_available(expired, &mut failure) == Some(true) {
            return;
        }
        if let Some(name) = name {
            processes.push(ProcessInfo {
                pid: control.pid,
                name: name.to_owned(),
            });
        } else {
            failure.get_or_insert_with(|| AppError::from(unavailable_process_name(control.pid)));
        }
    });
    match failure.or(enumeration.err()) {
        Some(error) if processes.is_empty() => Err(error),
        Some(_) => Ok(false),
        None => Ok(true),
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_session::{NamedSession, session};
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
        let result = list.refresh(|next| {
            collect_session_processes(next, |visit| {
                for (pid, expired) in [(10, true), (20, true), (20, false), (20, false)] {
                    visit("test", picker_session(pid, expired).visit());
                }
                visit("test", picker_session(30, true).unresolved());
                Ok(())
            })
        });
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
        let complete = collect_session_processes(&mut rows, |visit| {
            visit("test", picker_session(10, false).visit());
            Err(AppError::from("second output is unavailable"))
        })
        .unwrap();
        assert!(!complete);
        assert_eq!(rows[0].pid, 10);

        rows.clear();
        let error = collect_session_processes(&mut rows, |visit| {
            visit(
                "test",
                SessionVisit::Unreadable(AppError::from("GetSession failed")),
            );
            Ok(())
        })
        .unwrap_err();
        assert_eq!(error.to_string(), "GetSession failed");
        assert!(rows.is_empty());
    }

    #[test]
    fn empty_picker_distinguishes_unreadable_outputs_and_pids_from_a_healthy_empty_scan() {
        let mut rows = Vec::new();
        let scan = |rows: &mut Vec<_>, enumeration, expired| {
            collect_session_processes(rows, |visit| {
                visit("test", picker_session(42, expired).unresolved());
                enumeration
            })
        };
        assert!(scan(&mut rows, Ok(()), true).unwrap());
        let unavailable = Err(AppError::from("output activation failed"));
        assert_eq!(
            scan(&mut rows, unavailable, true).unwrap_err().to_string(),
            "output activation failed"
        );
        assert!(
            scan(&mut rows, Ok(()), false)
                .unwrap_err()
                .to_string()
                .contains("PID 42")
        );
    }
}
