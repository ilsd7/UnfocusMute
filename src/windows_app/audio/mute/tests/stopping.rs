use super::*;

fn pause_game(app: &mut Monitor, global: bool, source: Outputs<'_>) -> (Mode, Option<String>) {
    if global {
        (Mode::Paused, app.scan_source(Mode::Paused, source))
    } else {
        (Mode::Background, app.stop_target(0, false, source))
    }
}

pub(super) fn expire_during_pause(app: &mut Monitor, old: &NamedSession, global: bool) -> Mode {
    app.scan(&[old], Mode::Background);
    old.state.fail_write.set(true);
    let (mode, error) = pause_game(app, global, Outputs::at("test", &[old]));
    assert!(error.is_some());
    old.expire();
    mode
}

#[test]
fn pause_waits_for_the_first_matching_audio_and_retries_a_failed_control() {
    for present in [false, true] {
        let (mut app, [a, late]) = muted_recovery(["original", "later"]);
        a.state.fail_write.set(true);
        let speakers = [("speakers", &a)];
        let available = &speakers[..usize::from(present)];
        app.outputs(Mode::Background, available);
        assert_eq!(app.outputs(Mode::Paused, available).is_some(), present);
        assert_eq!(app.recovery.is_empty(), present);
        a.state.fail_write.set(false);
        for mode in [Mode::Paused, Mode::Background, Mode::Foreground] {
            app.outputs(mode, &[("headset", &late)]);
        }
        assert_eq!(a.muted(), !present);
        assert_eq!(late.muted(), present);
        assert!(!app.config.has_mute_recovery());
    }
}

#[test]
fn removing_a_registration_between_partial_scans_restores_the_held_session() {
    let (mut app, [game]) = muted_recovery(["known"]);
    let muted = game.state.muted.clone();
    app.inventory(
        Mode::Background,
        &[("test", game.visit())],
        Some("another output is unavailable"),
    );
    drop(game);
    assert!(muted.get() && app.config.has_mute_recovery());

    app.config.remove_target_at(0);
    app.recovery.reload(&mut app.config, &app.live);
    app.inventory(Mode::Paused, &[], Some("game output unavailable"));
    assert!(!muted.get() && app.live.is_empty());
    muted.set(true);
    app.scan(&[], Mode::Paused);
    assert!(muted.get());
}

#[test]
fn removal_keeps_shared_sessions_and_reports_only_real_restore_failures() {
    for (fail, expired) in [(false, false), (true, false), (true, true)] {
        let (mut app, [shared, mut exclusive]) =
            playback_case([("shared", false), ("exclusive", false)]);
        exclusive.control.pid = u32::MAX;
        app.config.add_pid_target("game.exe", shared.control.pid);
        app.scan(&[&shared, &exclusive], Mode::Background);
        exclusive.state.fail_write.set(fail);
        if expired {
            exclusive.expire();
        }
        let rows = [("test", shared.visit()), ("test", exclusive.visit())];
        let unrelated = (!expired).then(|| ("unrelated", unreadable("another output unavailable")));
        let detail = app.stop_target(
            0,
            true,
            Outputs::new(rows.into_iter().chain(unrelated), None),
        );
        assert_eq!(detail.is_some(), fail);
        assert_eq!(exclusive.muted(), fail);
        assert!(shared.muted() && app.config.targets.len() == 1 && app.live.snapshot().len() == 1);
        exclusive.state.fail_write.set(false);
        app.scan(&[&shared, &exclusive], Mode::Foreground);
        assert!(!shared.muted());
        assert_eq!(exclusive.muted(), fail);
    }
}

#[test]
fn stopping_from_background_restores_the_current_replacement_and_ends_discovery() {
    for remove in [false, true] {
        for fails in [false, true] {
            let (mut app, [a, b, mut sibling]) =
                playback_case([("A", false), ("B", true), ("other PID", true)]);
            b.state.fail_write.set(fails);
            sibling.control.pid = u32::MAX;
            expire_muted_speakers(&mut app, &a);
            let current = [("headset", &b), ("headset", &sibling)];
            assert_eq!(
                app.stop_target(0, remove, Outputs::named(&current))
                    .is_some(),
                fails
            );
            assert_eq!(b.muted(), fails);
            assert_eq!(app.live.is_empty(), remove || !fails);

            let late = audio_session("C", true);
            let fresh_b = b.fresh_handle("B");
            app.outputs(Mode::Background, &[("usb", &late), ("headset", &fresh_b)]);
            assert_eq!(b.muted(), remove && fails);
            assert!(sibling.muted() && late.muted());
            assert!(app.live.is_empty());
        }
    }
    for remove in [false, true] {
        let (mut app, [original, headset]) = playback_case([("A", false), ("B", true)]);
        app.on_device(Mode::Background, "speakers", &[&original]);
        let rows = [("headset", &headset)];
        let reconnected = Outputs::named(&rows).with_devices(&["headset"]);
        assert!(app.stop_target(0, remove, reconnected).is_none());
        assert!(!headset.muted());
    }
    for global in [false, true] {
        let (mut app, [a]) = playback_case([("A", false)]);
        app.on_device(Mode::Background, "usb", &[&a]);
        app.on_outputs(Mode::Background, &[], &[]);
        let returned = a.fresh_handle("A");
        returned.state.fail_read.set(true);
        let rows = [("usb", &returned)];
        if global {
            app.on_outputs(Mode::Paused, &["usb"], &rows);
        } else {
            app.stop_target(0, false, Outputs::named(&rows));
        }
        assert!(a.muted() && !app.live.is_empty());
        returned.state.fail_read.set(false);
        app.scan(&[], Mode::Paused);
        assert!(!a.muted() && app.live.is_empty());
    }
}

#[test]
fn pausing_completes_an_outstanding_return_but_removal_ends_it() {
    enum End {
        FocusLoss,
        GlobalPause,
        TargetPause,
        Removal,
    }
    use End::*;
    for end in [FocusLoss, GlobalPause, TargetPause, Removal] {
        let (mut app, [a, b, c]) = playback_case([("A", false), ("B", true), ("C", true)]);
        expire_muted_speakers(&mut app, &a);
        app.scan(&[], Mode::Foreground);

        let at_boundary = [("headset", &b)];
        match end {
            FocusLoss => {
                app.outputs(Mode::Background, &at_boundary);
            }
            GlobalPause => {
                app.outputs(Mode::Paused, &at_boundary);
            }
            TargetPause => {
                app.stop_target(0, false, Outputs::named(&at_boundary));
                app.config.set_target_enabled_at(0, true);
            }
            Removal => {
                app.stop_target(0, true, Outputs::named(&at_boundary));
                app.config.add_target("game.exe");
            }
        }
        let restored_on_pause = matches!(end, GlobalPause | TargetPause);
        assert_eq!(b.muted(), !restored_on_pause);
        app.outputs(Mode::Foreground, &[at_boundary[0], ("usb", &c)]);
        assert_eq!(b.muted(), !restored_on_pause);
        assert!(c.muted());
    }
}

#[test]
fn stopping_a_target_applies_observed_focus_loss_before_its_final_restore() {
    for remove in [false, true] {
        let (mut app, [mut source, mut late]) =
            playback_case([("held", false), ("new output", true)]);
        source.control.pid = u32::MAX;
        late.control.pid = source.control.pid;
        app.outputs(Mode::Background, &[("speakers", &source)]);
        source.state.fail_write.set(true);
        assert!(app.outputs(Mode::Foreground, &[]).is_some());

        let target = app.stop_registration(0, remove);
        source.state.fail_write.set(false);
        let current = [("headset", &late)];
        let mut scanned = false;
        let detail = app.recovery.release_targets(
            &app.live,
            &[target],
            &app.config.targets,
            !remove,
            &[std::process::id()],
            || {
                scanned = true;
                Ok(Outputs::named(&current))
            },
        );
        assert!(detail.is_none() && !scanned && app.live.is_empty());
        assert!(!source.muted() && late.muted());
    }
}

#[test]
fn both_pauses_restore_only_the_first_matching_batch_after_startup_or_expiry() {
    #[derive(Clone, Copy)]
    enum Origin {
        Startup,
        ExpiredBeforePause,
        ExpiredDuringPause,
    }
    use Origin::*;
    for global in [false, true] {
        for by_pid in [false, true] {
            for (origin, together) in [
                (Startup, true),
                (Startup, false),
                (ExpiredBeforePause, true),
                (ExpiredBeforePause, false),
                (ExpiredDuringPause, true),
            ] {
                let mut app = Monitor::new(false);
                let old = audio_session("old", false);
                app.use_game_pid(by_pid.then_some(old.control.pid));
                app.config.add_target("other.exe");
                let mode = match origin {
                    ExpiredDuringPause => expire_during_pause(&mut app, &old, global),
                    _ => {
                        if matches!(origin, Startup) {
                            app.config.targets_mut()[0].managed_muted = true;
                            app.recovery = MuteRecovery::new(&app.config);
                        } else {
                            app.scan(&[&old], Mode::Background);
                            old.state.fail_write.set(true);
                            old.expire();
                            app.scan(&[], Mode::Background);
                        }
                        let (mode, error) = pause_game(&mut app, global, Outputs::default());
                        assert!(error.is_none());
                        mode
                    }
                };
                app.scan(&[], mode);
                assert!(app.config.has_mute_recovery());
                let [first, late, sibling] =
                    ["first", "late", "sibling"].map(|id| audio_session(id, true));
                let sibling = sibling.with_process("game.exe", u32::MAX);
                let other = audio_session("other", false).with_process("other.exe", u32::MAX - 1);
                let rows = [
                    ("usb", &first),
                    ("usb", &sibling),
                    ("speakers", &other),
                    ("speakers", &late),
                ];
                app.on_outputs(
                    mode,
                    &["usb", "speakers"],
                    if together { &rows } else { &rows[..3] },
                );
                assert!(
                    !first.muted() && !app.config.targets[0].managed_muted,
                    "global={global} pid={by_pid}"
                );
                assert_eq!((sibling.muted(), other.muted()), (by_pid, !global));
                assert_eq!(late.muted(), !together);
                first.set_muted(true);
                app.outputs(mode, &rows);
                assert_eq!((first.muted(), late.muted()), (true, !together));
            }
        }
    }
}

#[test]
fn a_writable_alias_settles_the_retry_before_other_paused_audio_is_adopted() {
    for alias_first in [true, false] {
        let (mut app, [old, manual]) = playback_case([("original", false), ("manual", true)]);
        expire_during_pause(&mut app, &old, true);
        let alias = old.fresh_handle("original");
        let mut batch = [&manual, &alias];
        if alias_first {
            batch.reverse();
        }
        app.scan(&batch, Mode::Paused);
        assert!(!old.muted() && manual.muted() && !app.config.has_mute_recovery());
    }
}

#[test]
fn pausing_during_an_output_switch_restores_the_new_stream_once() {
    for (global, initially_together) in [(true, true), (false, true), (true, false), (false, false)]
    {
        let (mut app, [a, b, c]) = playback_case([("A", false), ("B", true), ("C", true)]);
        app.config.add_target("other.exe");
        b.state.hidden_id.set(true);
        if initially_together {
            app.outputs(Mode::Background, &[("usb", &a), ("speakers", &b)]);
        } else {
            app.on_device(Mode::Foreground, "speakers", &[&b]);
            app.on_device(Mode::Background, "usb", &[&a]);
        }
        app.on_device(Mode::Background, "speakers", &[&b]);
        let (mode, error) = pause_game(&mut app, global, Outputs::at("speakers", &[&b]));
        assert!(error.is_none() && b.muted());
        app.on_device(mode, "speakers", &[&b]);
        assert!(b.muted() && app.config.has_mute_recovery());
        b.state.hidden_id.set(false);
        let same_b = b.fresh_handle("B");
        app.on_device(mode, "speakers", &[&same_b]);
        assert!(b.muted() && app.config.has_mute_recovery());
        app.on_device(mode, "speakers", &[&same_b, &c]);
        assert!(b.muted() && !c.muted() && !app.config.has_mute_recovery());
        c.set_muted(true);
        app.on_device(mode, "speakers", &[&same_b, &c]);
        assert!(b.muted() && c.muted());
    }
}

#[test]
fn both_pauses_preserve_manual_streams_on_resume_and_release_the_handles_on_removal() {
    for global in [false, true] {
        for returned in [false, true] {
            for (startup, a_id, b_id) in [
                (false, "A", "B"),
                (true, "A", "B"),
                (true, "", ""),
                (true, "", "B"),
                (true, "A", ""),
            ] {
                let mut app = Monitor::new(startup);
                app.config.add_target("player.exe");
                let [a, b] = sessions([(a_id, startup), (b_id, true)]);
                let rows = [("speakers", &a), ("headset", &b)];
                app.outputs(Mode::Background, &[]);
                assert_eq!(app.config.has_mute_recovery(), startup);
                app.outputs(Mode::Background, &rows);
                assert!(a.muted() && b.muted());
                if returned {
                    app.outputs(Mode::Foreground, &rows);
                    assert_eq!((a.muted(), b.muted()), (false, !startup));
                }
                let audio = if startup {
                    Outputs::named(&rows)
                } else {
                    Outputs::default()
                };
                let (paused, error) = pause_game(&mut app, global, audio);
                assert!(error.is_none() && app.live.is_empty() && app.recovery.is_empty());
                assert_eq!((a.muted(), b.muted()), (false, !startup));
                let late = audio_session("late", true);
                app.at_output(paused, "usb", &[&late]);
                assert!(late.muted());
                app.config.set_target_enabled_at(0, true);
                b.set_muted(true);
                app.outputs(Mode::Background, &rows);
                assert!(a.muted() && b.muted() && app.live.snapshot().len() == 1);
                let restored = || assert!(!a.muted() && b.muted());
                app.scan_source(
                    Mode::Foreground,
                    Outputs::named(&rows).before_read(&restored),
                );
                restored();
                assert!(!app.config.has_mute_recovery());
                let next = audio_session("new output", false);
                a.set_muted(true);
                a.state.inactive.set(true);
                b.state.inactive.set(true);
                let resumed = [rows[0], rows[1], ("hdmi", &next)];
                app.outputs(Mode::Background, &resumed);
                assert!(next.muted());
                app.outputs(Mode::Foreground, &resumed);
                assert!(a.muted() && b.muted() && !next.muted());
                let muted = b.state.muted.clone();
                app.stop_target(0, true, Outputs::default());
                drop(b);
                assert_eq!(std::sync::Arc::strong_count(&muted), 1);
            }
        }
    }
}

#[test]
fn deleting_one_of_two_paused_registrations_preserves_the_pending_unmute() {
    for removed in [0, 1] {
        for (shared, replace) in [(true, false), (true, true), (false, false)] {
            let (mut app, [game]) = playback_case([("game", false)]);
            app.config.add_pid_target("game.exe", game.control.pid);
            app.config.set_target_enabled_at(1 - removed, shared);
            let sessions = [&game];
            app.scan(&sessions, Mode::Background);
            assert!(game.muted());
            game.state.fail_write.set(true);
            app.stop_all(true, Outputs::at("test", &sessions));
            app.scan(&sessions, Mode::Foreground);
            assert_eq!(app.config.targets[1 - removed].managed_muted, shared);
            let warning = app.stop_target(removed, true, Outputs::at("test", &sessions));
            assert_eq!(warning.is_none(), shared);
            assert_eq!(app.config.has_mute_recovery(), shared);
            let replacement = audio_session("replacement", true);
            let next = if replace {
                game.expire();
                &replacement
            } else {
                game.state.fail_write.set(false);
                &game
            };
            app.scan(&[next], Mode::Foreground);
            assert_eq!(next.muted(), !shared);
            assert!(!app.config.has_mute_recovery());
        }
    }
}

#[test]
fn a_filename_registration_inherits_the_pid_waiting_for_its_first_session() {
    for pause_together in [true, false] {
        let (mut app, [late, mut other]) = muted_recovery(["late", "other"]);
        other.control.pid += 1;
        app.config.add_pid_target("game.exe", late.control.pid);
        app.config.set_mute_markers(|i| i == 1);
        app.recovery = MuteRecovery::new(&app.config);
        app.scan(&[], Mode::Foreground);
        if pause_together {
            app.stop_all(true, Outputs::default());
        }
        let unavailable = Outputs::new([], Some("devices temporarily unavailable"));
        assert!(app.stop_target(1, true, unavailable).is_none());
        app.scan(&[&other], Mode::Foreground);
        assert!(other.muted() && app.config.has_mute_recovery());
        app.scan(&[&late], Mode::Foreground);
        assert!(!late.muted() && !app.config.has_mute_recovery());
    }
}

#[test]
fn removing_a_filename_hands_off_an_unidentified_session_without_adopting_its_siblings() {
    for name in ["game.exe", "other.exe"] {
        let (mut app, [mut held, mut sibling]) = muted_recovery(["held", "manual"]);
        app.config.add_pid_target("game.exe", held.control.pid);
        app.scan_events(Mode::Foreground, &[held.unresolved()], None);
        assert!(app.recovery.pending_detail().is_some());
        assert!(app.stop_target(0, true, Outputs::default()).is_none());
        assert!(app.config.has_mute_recovery());

        held.process_name = name;
        sibling.process_name = name;
        app.scan(&[&sibling, &held], Mode::Foreground);
        assert_eq!(held.muted(), name != "game.exe");
        assert!(sibling.muted() && !app.config.has_mute_recovery());
    }
}

#[test]
fn bulk_pause_and_removal_use_one_output_inventory() {
    for pause in [true, false] {
        let mut app = Monitor::new(false);
        app.config.targets_mut().clear();
        let games: Vec<_> = (0..10)
            .map(|i| {
                let pid = u32::MAX - i;
                app.config.add_pid_target("game.exe", pid);
                audio_session("stream", false).with_process("game.exe", pid)
            })
            .collect();
        let rows: Vec<_> = games.iter().map(|s| ("test", s)).collect();
        app.outputs(Mode::Background, &rows);
        assert!(games.iter().all(NamedSession::muted));
        let scans = std::cell::Cell::new(0);
        let count = || scans.set(scans.get() + 1);
        let result = app.stop_all(pause, Outputs::named(&rows).before_read(&count));
        assert!(result.is_none() && games.iter().all(|s| !s.muted()));
        assert_eq!(scans.get(), 1);
    }
}

#[test]
fn deletion_transfers_only_the_overlapping_pid_and_preserves_completed_sessions() {
    for (owner, overlap) in [(0, true), (1, true), (0, false)] {
        for expired in [false, true] {
            let (mut app, [known, old, next, mut other]) =
                muted_recovery(["known", "old", "next", "other"]);
            other.control.pid = u32::MAX;
            let pid = if overlap {
                old.control.pid
            } else {
                other.control.pid
            };
            app.config.add_pid_target("game.exe", pid);
            app.config.set_mute_markers(|i| i == owner);
            app.recovery = MuteRecovery::new(&app.config);
            old.state.fail_write.set(true);
            app.scan(&[&known, &old], Mode::Foreground);
            assert!(!known.muted() && old.muted());
            known.set_muted(true);
            let source = if expired {
                old.expire();
                app.scan(&[], Mode::Foreground);
                Outputs::new([], Some("device offline"))
            } else {
                Outputs::at("test", &[&known, &old])
            };
            assert_eq!(app.stop_target(owner, true, source).is_none(), overlap);
            old.expire();
            app.scan(&[&known, &other], Mode::Foreground);
            assert!(known.muted() && other.muted());
            assert_eq!(app.config.has_mute_recovery(), overlap);
            app.scan(&[&next, &known], Mode::Foreground);
            assert_eq!(next.muted(), !overlap);
            assert!(known.muted() && !app.config.has_mute_recovery());
        }
    }
}

#[test]
fn removing_a_marked_rule_transfers_only_its_own_muted_sessions_to_overlapping_rules() {
    for marked in [false, true] {
        for remove_pid in [false, true] {
            let (mut app, [shared, audible, mut other]) =
                playback_case([("shared", true), ("audible", false), ("other PID", true)]);
            other.control.pid = u32::MAX;
            app.config.add_pid_target("game.exe", shared.control.pid);
            let index = usize::from(remove_pid);
            app.config.targets_mut()[index].managed_muted = marked;
            app.recovery = MuteRecovery::new(&app.config);
            let rows = [("test", &shared), ("test", &audible), ("test", &other)];

            assert!(
                app.stop_target(index, true, Outputs::named(&rows))
                    .is_none()
            );
            assert!(shared.muted() && !audible.muted());
            assert_eq!(app.config.has_mute_recovery(), marked);
            app.outputs(Mode::Foreground, &rows);
            assert_eq!(shared.muted(), !marked);
            assert_eq!(other.muted(), !marked || remove_pid);
        }
    }
}

#[test]
fn removal_reports_only_still_unidentified_sessions_after_the_first_matching_scan() {
    for found in [false, true] {
        let (mut app, [held, mut known]) = muted_recovery(["unidentified", "known"]);
        let muted = held.state.muted.clone();
        known.control.pid = u32::MAX;
        app.scan_events(Mode::Foreground, &[known.visit(), held.unresolved()], None);
        drop(known);
        let rows = [
            ("unrelated", unreadable("another output failed")),
            ("test", held.visit()),
        ];
        let detail = app.stop_target(
            0,
            true,
            Outputs::new(rows.into_iter().take(1 + usize::from(found)), None),
        );
        drop(held);
        assert_eq!(
            detail
                .as_deref()
                .is_some_and(|s| s.contains("pending muted session") && !s.contains("game.exe")),
            !found
        );
        assert_eq!(detail.is_none(), found);
        assert_eq!(muted.get(), !found);
    }
}

#[test]
fn removing_a_startup_record_consumes_partial_results_once() {
    for api_error in [false, true] {
        let (mut app, [seen, later]) = muted_recovery(["seen", "later"]);
        let detail = app.stop_target(
            0,
            true,
            Outputs::new(
                [("test", seen.visit())],
                api_error.then_some("enumeration failed"),
            ),
        );
        assert_eq!(detail.is_some(), api_error);
        assert!(!seen.muted() && app.config.targets.is_empty() && app.recovery.is_empty());
        app.scan(&[&later], Mode::Foreground);
        assert!(later.muted());
    }
}

#[test]
fn removing_an_unseen_registration_cancels_only_its_own_recovery() {
    let pid = std::process::id();
    let mut app = Monitor::new(true);
    app.config.add_pid_target("game.exe", pid);
    app.config.targets_mut()[1].managed_muted = true;
    app.recovery = MuteRecovery::new(&app.config);
    app.config.remove_target_at(0);
    app.recovery.sync_registrations(&app.config.targets);
    assert!(!app.recovery.may_match_pid(pid + 1));
    assert!(app.recovery.may_match_pid(pid));

    app.config.targets_mut().clear();
    app.recovery.reload(&mut app.config, &app.live);
    app.config.add_target("game.exe");
    let manual = audio_session("new", true);
    app.scan(&[&manual], Mode::Foreground);
    assert!(manual.muted() && !app.config.has_mute_recovery());
}

#[test]
fn reloading_a_stale_marker_while_paused_preserves_manual_mutes() {
    let (mut app, [a, b]) = playback_case([("A", false), ("B", true)]);
    app.scan(&[&a, &b], Mode::Background);
    let mut saved = app.config.clone();
    app.scan(&[&a, &b], Mode::Paused);
    saved.targets_mut()[0].note = Some("edited".into());
    assert!(app.recovery.reload(&mut saved, &app.live));
    assert!(!saved.targets[0].managed_muted);
    assert_eq!(saved.targets[0].note.as_deref(), Some("edited"));
    assert!(!app.recovery.reload(&mut saved, &app.live));
    app.config = saved;
    assert!(!a.muted() && b.muted());
    app.scan(&[&a, &b], Mode::Background);
    app.scan(&[&a, &b], Mode::Foreground);
    assert!(!a.muted() && b.muted());
}
