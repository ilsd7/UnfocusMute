use super::*;

#[test]
fn another_instance_cannot_finish_a_registered_pids_retry() {
    for marked in [[true, false], [false, true], [true, true]] {
        let (mut app, [old, replacement]) = muted_recovery(["old", "replacement"]);
        app.config.add_pid_target("game.exe", old.control.pid);
        app.config.set_mute_markers(|i| marked[i]);
        app.recovery = MuteRecovery::new(&app.config);
        old.state.fail_write.set(true);
        assert!(app.scan(&[&old], Mode::Foreground).is_some());
        old.expire();
        app.scan(&[], Mode::Foreground);
        let other = audio_session("other", false).with_process("game.exe", u32::MAX);
        app.scan(&[&other], Mode::Foreground);
        assert!(app.config.has_mute_recovery(), "{marked:?}");
        other.set_muted(true);
        app.scan(&[&other, &replacement], Mode::Foreground);
        assert!(other.muted() && !replacement.muted() && !app.config.has_mute_recovery());
    }
}

#[test]
fn overlapping_pids_finish_independently_and_the_filename_survives_a_process_exit() {
    let (mut app, [first, replacement]) = muted_recovery(["first", "replacement"]);
    crate::fixtures::before_process_exit(|pid| {
        let second = audio_session("second", true).with_process("game.exe", pid);
        app.config.add_pid_target("game.exe", first.control.pid);
        for session in [&first, &second] {
            session.state.fail_write.set(true);
        }
        app.scan(&[&first, &second], Mode::Foreground);
        first.expire();
        second.expire();
        app.scan(&[], Mode::Foreground);
        app.config.add_pid_target("game.exe", pid);
        app.scan(&[&replacement], Mode::Foreground);
        assert!(!replacement.muted() && app.config.has_mute_recovery());
    });
    let relaunched = audio_session("relaunched", true).with_process("game.exe", u32::MAX);
    app.scan(&[&relaunched], Mode::Foreground);
    assert!(!relaunched.muted() && !app.config.has_mute_recovery());
}

#[test]
fn an_expired_retry_skips_a_sibling_the_user_muted_again() {
    for (marked, fail_read, separate) in [
        (&[true][..], false, false),
        (&[true, false], true, true),
        (&[false, true], false, true),
        (&[true, true], true, false),
    ] {
        let (mut app, [done, old, next]) = muted_recovery(["done", "old", "next"]);
        if marked.len() == 2 {
            app.config.add_pid_target("game.exe", old.control.pid);
        }
        app.config.set_mute_markers(|i| marked[i]);
        app.recovery = MuteRecovery::new(&app.config);
        old.state.fail_read.set(fail_read);
        old.state.fail_write.set(!fail_read);
        done.state.hidden_id.set(true);
        app.scan(&[&old, &done], Mode::Paused);
        assert!(!done.muted() && old.muted());
        done.set_muted(true);
        done.state.hidden_id.set(false);
        let alias = done.fresh_handle("done");
        old.expire();
        if separate {
            app.scan(&[&alias], Mode::Paused);
            assert!(
                app.config
                    .targets
                    .iter()
                    .map(|t| t.managed_muted)
                    .eq(marked.iter().copied())
            );
        }
        let rows = if separate {
            [&next, &alias]
        } else {
            [&alias, &next]
        };
        app.scan(&rows, Mode::Paused);
        assert!(done.muted() && !next.muted() && !app.config.has_mute_recovery());
    }
}

#[test]
fn a_failed_foreground_restore_survives_expiry_and_restart() {
    for fail_read in [false, true] {
        let (mut app, [old, next]) = muted_recovery(["old", "next"]);
        old.state.fail_read.set(fail_read);
        old.state.fail_write.set(!fail_read);
        app.scan(&[&old], Mode::Foreground);
        old.expire();
        app.scan(&[], Mode::Foreground);
        app.scan(&[], Mode::Exit);
        assert!(app.config.has_mute_recovery());
        app.recovery = MuteRecovery::new(&app.config);
        app.scan(&[&next], Mode::Foreground);
        assert!(!next.muted() && !app.config.has_mute_recovery());
    }
}

#[test]
fn exit_preserves_a_background_mute_after_unplugging_its_output() {
    let (mut app, [old, next]) = playback_case([("usb", false), ("next run", true)]);
    app.on_device(Mode::Background, "usb", &[&old]);
    app.on_outputs(Mode::Background, &[], &[]);
    app.on_outputs(Mode::Exit, &[], &[]);
    assert!(old.muted() && app.config.has_mute_recovery());
    app.recovery = MuteRecovery::new(&app.config);
    app.on_device(Mode::Foreground, "usb", &[&next]);
    assert!(!next.muted() && !app.config.has_mute_recovery());
}

#[test]
fn an_unrestored_game_keeps_its_record_when_its_output_disappears_at_exit() {
    for unplug_first in [true, false] {
        let mut app = Monitor::new(false);
        let old = crate::fixtures::before_process_exit(|pid| {
            let old = audio_session("old", false).with_process("game.exe", pid);
            app.on_device(Mode::Background, "usb", &[&old]);
            assert!(old.muted());
            old.state.fail_write.set(true);
            assert!(app.on_device(Mode::Foreground, "usb", &[&old]).is_some());
            if unplug_first {
                app.on_outputs(Mode::Background, &[], &[]);
            }
            old
        });
        old.expire();
        app.on_outputs(Mode::Background, &[], &[]);
        assert!(app.config.has_mute_recovery());
        let relaunched = audio_session("relaunched", true);
        app.on_device(Mode::Foreground, "usb", &[&relaunched]);
        assert!(!relaunched.muted() && !app.config.has_mute_recovery());
    }
}

#[test]
fn a_game_that_exits_muted_recovers_on_relaunch_only_if_unmute_failed() {
    for (manual, fail_unmute) in [(false, true), (false, false), (true, true)] {
        for (pid_only, session_expires_first) in
            [(false, false), (false, true), (true, false), (true, true)]
        {
            let mut app = Monitor::new(false);
            let old = crate::fixtures::before_process_exit(|pid| {
                app.use_game_pid(pid_only.then_some(pid));
                let old = audio_session("original", manual).with_process("game.exe", pid);
                app.scan(&[&old], Mode::Background);
                assert!(old.muted());
                old.state.fail_write.set(fail_unmute);
                if session_expires_first {
                    old.expire();
                    app.scan(&[], Mode::Background);
                    assert!(!app.recovery.may_match_pid(std::process::id()));
                }
                old
            });

            old.expire();
            assert!(app.scan(&[], Mode::Background).is_none());
            let recover = fail_unmute && !manual && !pid_only;
            assert!(app.live.is_empty());
            assert_eq!(app.config.has_mute_recovery(), recover);
            if session_expires_first {
                app.scan(&[], Mode::Exit);
                app.recovery = MuteRecovery::new(&app.config);
            }
            let relaunched = audio_session("new instance", true);
            app.scan(&[&relaunched], Mode::Background);
            assert!(relaunched.muted());
            app.scan(&[&relaunched], Mode::Foreground);
            assert_eq!(relaunched.muted(), !recover);
            assert!(!app.config.has_mute_recovery());
        }
    }
}

#[test]
fn monitor_exit_preserves_only_an_unresolved_unmute_for_a_running_game() {
    let running = std::process::id();
    for (failed, replacement_at_exit, pid) in [
        (false, false, None),
        (true, true, None),
        (true, false, None),
        (true, false, Some(running)),
        (true, false, Some(u32::MAX)),
    ] {
        let (mut app, [mut old, replacement, next]) =
            playback_case([("old", false), ("replacement", true), ("next run", true)]);
        old.control.pid = pid.unwrap_or(running);
        app.use_game_pid(pid);
        app.on_device(Mode::Background, "usb", &[&old]);
        old.state.fail_write.set(failed);
        assert_eq!(
            app.on_device(Mode::Foreground, "usb", &[&old]).is_some(),
            failed
        );
        app.on_device(Mode::Foreground, "speakers", &[]);
        let at_exit = [&replacement];
        app.on_device(
            Mode::Exit,
            "speakers",
            if replacement_at_exit { &at_exit } else { &[] },
        );
        let pending = failed && !replacement_at_exit && pid.is_none_or(|p| p == running);
        assert_eq!(app.config.has_mute_recovery(), pending);
        assert_eq!(replacement.muted(), !replacement_at_exit);
        app.recovery = MuteRecovery::new(&app.config);
        let sibling = audio_session("other instance", true).with_process("game.exe", u32::MAX);
        app.on_device(Mode::Foreground, "speakers", &[&sibling, &next]);
        assert_eq!(next.muted(), !pending);
        assert_eq!(sibling.muted(), !pending || pid.is_some());
        assert!(!app.config.has_mute_recovery());
    }
}

#[test]
fn monitor_exit_keeps_a_pending_pid_only_while_the_registered_game_is_present() {
    let pid = std::process::id();
    for running_name in ["game.exe", "other.exe"] {
        let mut app = Monitor::new(false);
        app.use_game_pid(Some(pid));
        app.config.targets_mut()[0].managed_muted = true;
        app.recovery = MuteRecovery::new(&app.config);
        let expired = audio_session("expired", true).with_process(running_name, pid);
        expired.expire();
        app.scan(&[&expired], Mode::Exit);
        assert_eq!(app.config.has_mute_recovery(), running_name == "game.exe");
    }
}

#[test]
fn exit_preserves_unseen_games_and_finishes_verified_outputs() {
    for complete in [true, false] {
        let mut app = Monitor::new(true);
        app.config.add_target("other.exe");
        app.config.targets_mut()[1].managed_muted = true;
        app.recovery = MuteRecovery::new(&app.config);
        let speaker = audio_session("game on speakers", true);

        app.scan_events(
            Mode::Foreground,
            &[speaker.visit(), Scanned],
            Some("another output is unavailable"),
        );
        assert!(!speaker.muted());
        assert!(app.config.targets.iter().all(|target| target.managed_muted));
        let failure = app.scan_events(
            Mode::Exit,
            &[speaker.visit()],
            (!complete).then_some("output unavailable"),
        );
        drop(speaker);
        assert_eq!(failure.is_none(), complete);
        assert!(app.config.targets[1].managed_muted);
        assert_eq!(app.config.targets[0].managed_muted, !complete);

        app.recovery = MuteRecovery::new(&app.config);
        let game = audio_session("game on headset", true);
        app.at_output(Mode::Foreground, "headset", &[&game]);
        assert_eq!(game.muted(), complete);
        let other = audio_session("other game", true).with_process("other.exe", u32::MAX);
        app.scan(&[&other], Mode::Exit);
        assert!(!other.muted());
        assert!(!app.config.has_mute_recovery());
    }
}

#[test]
fn restart_waits_for_the_first_matching_sessions_on_any_output() {
    for first in [Mode::Background, Mode::Foreground] {
        let mut app = Monitor::new(true);
        app.inventory(
            Mode::Background,
            &[("speakers", unreadable("speaker unavailable"))],
            None,
        );
        app.scan(&[], Mode::Background);
        assert!(app.config.has_mute_recovery() && app.recovery.confirmed_count() == 0);
        assert!(app.recovery.pending_detail().is_none());
        let [a, b, later] = sessions([("A", true), ("B", true), ("later headset session", true)]);
        app.at_output(first, "headset", &[&a, &b]);
        assert_eq!(a.muted(), matches!(first, Mode::Background));
        assert_eq!(b.muted(), matches!(first, Mode::Background));
        app.at_output(Mode::Foreground, "headset", &[&a, &b, &later]);
        assert!(!a.muted() && !b.muted() && later.muted());
    }
}

#[test]
fn a_final_scan_preserves_only_the_game_with_an_unreadable_replacement() {
    let mut app = Monitor::new(false);
    app.config.add_target("other.exe");
    let a = audio_session("A", false);
    let other = audio_session("other", false).with_process("other.exe", u32::MAX);
    let b = audio_session("B", true);
    b.state.fail_read.set(true);
    app.scan(&[&a, &other], Mode::Background);
    a.expire();
    other.expire();
    assert!(app.scan(&[&b], Mode::Exit).is_some());
    assert!(b.muted() && app.config.targets[0].managed_muted);
    assert!(!app.config.targets[1].managed_muted);
    app.recovery = MuteRecovery::new(&app.config);
    b.state.fail_read.set(false);
    app.scan(&[&b], Mode::Foreground);
    assert!(!b.muted() && !app.config.has_mute_recovery());
}

#[test]
fn a_mute_inherited_in_the_background_follows_the_game_to_its_new_output() {
    for first_read_fails in [false, true] {
        let (mut app, [speaker, headset]) = muted_recovery(["old game", "moved game"]);
        speaker.state.fail_read.set(first_read_fails);
        let old = [("speakers", &speaker)];
        assert_eq!(
            app.outputs(Mode::Background, &old).is_some(),
            first_read_fails
        );
        assert_eq!(app.recovery.is_confirmed(0), !first_read_fails);
        speaker.state.fail_read.set(false);
        app.outputs(Mode::Background, &old);
        assert!(app.recovery.is_confirmed(0));
        speaker.state.expired.set(true);
        app.scan(&[], Mode::Foreground);
        app.at_output(Mode::Foreground, "headset", &[&headset]);
        assert!(!headset.muted());
        headset.set_muted(true);
        app.at_output(Mode::Foreground, "headset", &[&headset]);
        assert!(headset.muted());
    }
}

#[test]
fn a_startup_session_restored_in_front_respects_the_next_manual_mute() {
    for delayed_name in [false, true] {
        let (mut app, [headset, speaker]) = recovery_case([("headset", true), ("speakers", false)]);
        if delayed_name {
            let mut known = audio_session("another instance", false);
            known.control.pid = u32::MAX;
            app.inventory(
                Mode::Foreground,
                &[
                    ("headset", headset.unresolved()),
                    ("speakers", known.visit()),
                ],
                None,
            );
            assert!(headset.muted() && app.config.has_mute_recovery());
            // 다른 세션에서 이름을 확인하고 목록에서 빠진 원래 핸들을 복구
            app.at_output(Mode::Foreground, "speakers", &[&speaker]);
        } else {
            app.at_output(Mode::Foreground, "headset", &[&headset]);
        }
        assert!(!headset.muted() && !app.config.has_mute_recovery());

        headset.set_muted(true);
        let current = [("headset", &headset), ("speakers", &speaker)];
        app.assert_manual_mute_on_resume(&current, &speaker, &headset);
    }
}

#[test]
fn a_session_already_audible_on_startup_is_not_a_replacement() {
    let (mut app, [a, b]) = recovery_case([("A", true), ("B", false)]);
    let both = [("speakers", &a), ("headset", &b)];
    app.outputs(Mode::Foreground, &both);
    assert!(!a.muted() && !b.muted());
    b.set_muted(true);
    app.outputs(Mode::Background, &both);
    assert!(a.muted() && b.muted());
    a.expire();
    app.at_output(Mode::Foreground, "headset", &[&b]);
    assert!(b.muted());
}

#[test]
fn startup_retries_failed_outputs_without_recovering_a_session_twice() {
    for (mode, hand_off) in [
        (Mode::Foreground, false),
        (Mode::Foreground, true),
        (Mode::Paused, false),
    ] {
        let paused = matches!(mode, Mode::Paused);
        let mut app = Monitor::new(!paused);
        let [a, b, missing, manual] =
            ["A", "B", "missing", "manual"].map(|id| audio_session(id, true));
        if hand_off {
            app.config.add_pid_target("game.exe", a.control.pid);
        }
        if paused {
            let old = audio_session("old", false);
            super::stopping::expire_during_pause(&mut app, &old, true);
        }
        let partial = [
            ("speakers", a.visit()),
            ("headset", unreadable("unavailable")),
        ];
        app.inventory(mode, &partial, None);
        assert!(!a.muted() && app.config.has_mute_recovery());
        a.set_muted(true);
        if hand_off {
            app.stop_target(0, true, Outputs::new(partial, None));
        }
        app.inventory(mode, &[], Some("device list unavailable"));
        assert!(app.config.has_mute_recovery());
        let partial = [
            ("headset", b.visit()),
            ("headset", unreadable("unavailable")),
            ("speakers", a.visit()),
            ("speakers", manual.visit()),
            ("usb", manual.visit()),
        ];
        app.inventory(mode, &partial, None);
        assert!(!b.muted() && app.config.has_mute_recovery());
        assert!(a.muted() && manual.muted());
        b.set_muted(true);
        b.expire();
        let alias = b.fresh_handle("B");
        let ready = [("headset", &alias), ("headset", &missing), ("speakers", &a)];
        app.outputs(mode, &ready);
        assert!(b.muted() && a.muted() && !missing.muted() && !app.config.has_mute_recovery());
        app.at_output(mode, "headset", &[&manual]);
        assert!(manual.muted());
    }
}

#[test]
fn startup_recovers_unseen_outputs_after_an_incomplete_device_list() {
    let (mut app, [speaker]) = recovery_case([("speaker", false)]);
    speaker.state.inactive.set(true);
    let known = audio_session("known USB stream", true);
    let headset = audio_session("missing headset", true);
    let usb = audio_session("missing USB stream", true);
    let independent = audio_session("later speaker session", true);
    let line_out = audio_session("later line out", true);

    app.inventory(
        Mode::Foreground,
        &[
            ("speakers", speaker.visit()),
            ("speakers", Scanned),
            ("line out", Scanned),
            ("usb", known.visit()),
            ("usb", unreadable("one USB session is unreadable")),
        ],
        Some("could not read all output IDs"),
    );
    assert!(!speaker.muted() && !known.muted());
    assert!(app.config.has_mute_recovery());
    speaker.set_muted(true);
    known.set_muted(true);

    app.outputs(
        Mode::Foreground,
        &[
            ("speakers", &speaker),
            ("speakers", &independent),
            ("line out", &line_out),
            ("usb", &known),
            ("usb", &usb),
            ("headset", &headset),
        ],
    );
    assert!(speaker.muted() && independent.muted());
    assert!(known.muted() && line_out.muted());
    assert!(!headset.muted() && !usb.muted());
    assert!(!app.config.has_mute_recovery());
}

#[test]
fn a_failed_startup_output_keeps_only_sessions_found_while_focus_is_unknown() {
    for (unknown_output, present) in [(true, false), (false, false), (true, true), (false, true)] {
        let (mut app, [a, later, manual]) = muted_recovery(["A", "later", "manual"]);
        let rows = [
            ("speakers", a.visit()),
            ("headset", unreadable("headset unavailable")),
        ];
        app.inventory(
            Mode::Foreground,
            &rows[..2 - usize::from(unknown_output)],
            unknown_output.then_some("incomplete device list"),
        );
        assert!(!a.muted() && app.config.has_mute_recovery());
        let observed = [("headset", if present { later.visit() } else { Scanned })];
        app.inventory(Mode::UnidentifiedForeground, &observed, None);
        assert!(later.muted());
        assert_eq!(
            later
                .state
                .mute_writes
                .load(std::sync::atomic::Ordering::Relaxed),
            0
        );
        assert_eq!(app.config.has_mute_recovery(), present);
        app.at_output(Mode::Foreground, "headset", &[&later, &manual]);
        assert_eq!(later.muted(), !present);
        assert!(manual.muted() && !app.config.has_mute_recovery());
    }
}

#[test]
fn an_unresolved_process_keeps_its_pid_rule_pending_without_blocking_other_names() {
    let (mut app, [known, unknown]) = muted_recovery(["known", "unknown"]);
    let pid = unknown.control.pid + 1;
    let unknown = unknown.with_process("chat.exe", pid);
    app.config.add_pid_target("helper.exe", pid);
    app.config.targets_mut()[1].managed_muted = true;
    app.recovery = MuteRecovery::new(&app.config);
    assert!({
        let events = [known.visit(), unknown.unresolved()];
        app.scan_events(Mode::Foreground, &events, None).is_some()
    });
    assert!(!known.muted());
    assert!(!app.recovery.may_match_pid(known.control.pid));
    assert!(app.recovery.may_match_pid(pid));
    app.scan(&[&known, &unknown], Mode::Foreground);
    assert!(unknown.muted());
    assert!(!app.config.targets[0].managed_muted && app.config.targets[1].managed_muted);
}

#[test]
fn a_late_process_name_recovers_only_the_original_muted_session() {
    for mode in [Mode::Foreground, Mode::Paused, Mode::Background] {
        let (mut app, [mut a, b, later, audible]) = recovery_case([
            ("A", true),
            ("B", true),
            ("later", true),
            ("audible", false),
        ]);
        a.control.pid += 1;
        let unresolved = [b.unresolved(), audible.unresolved(), a.visit()];
        app.scan_events(Mode::Foreground, &unresolved, None);
        assert!(!a.muted() && b.muted());
        assert!(app.config.has_mute_recovery());
        a.set_muted(true);
        audible.set_muted(true);
        app.scan_events(Mode::Foreground, &[later.unresolved()], None);
        assert!(app.config.has_mute_recovery() && later.muted());
        let no_id = audio_session("", true);
        app.scan_events(Mode::Foreground, &[no_id.unresolved()], None);
        drop(no_id);
        assert!(app.config.has_mute_recovery());
        app.scan_events(Mode::Foreground, &unresolved, None);
        let sessions = [&later, &b, &audible, &a];
        app.scan_events(
            mode,
            &sessions.map(NamedSession::visit),
            Some("another output unavailable"),
        );
        assert_eq!(b.muted(), matches!(mode, Mode::Background));
        app.scan(&sessions, mode);
        if matches!(mode, Mode::Background) {
            assert!(b.muted());
            app.scan(&sessions, Mode::Paused);
        }
        assert!(!b.muted());
        assert!(a.muted() && later.muted());
        assert!(audible.muted());
        assert!(!app.config.has_mute_recovery());
    }
}

#[test]
fn a_named_sibling_identifies_a_missing_handle_without_adopting_its_mute() {
    for (name, found_other_pid) in [("game.exe", false), ("game.exe", true), ("chat.exe", true)] {
        for partial in [false, true] {
            let (mut app, [held, mut known, mut sibling]) =
                muted_recovery(["held", "known", "sibling"]);
            known.control.pid = u32::MAX;
            let events = [held.unresolved(), known.visit(), Scanned];
            let first = if found_other_pid {
                &events[..]
            } else {
                &events[..1]
            };
            app.scan_events(Mode::Foreground, first, partial.then_some("unavailable"));
            let muted = held.state.muted.clone();
            drop(held);
            assert!(
                muted.get()
                    && app.config.has_mute_recovery()
                    && app.recovery.pending_detail().is_some()
            );
            sibling.process_name = name;
            sibling.set_muted(found_other_pid);
            app.scan(&[&sibling], Mode::Foreground);
            assert_eq!(muted.get(), name != "game.exe");
            assert_eq!(sibling.muted(), found_other_pid);
            assert!(!app.config.has_mute_recovery() && app.recovery.pending_detail().is_none());
        }
    }
}

#[test]
fn first_recovery_read_failure_retries_only_that_live_session() {
    let a = audio_session("A", true);
    let [b, ending, unmarked] = ["B", "old", "unmarked"].map(|id| audio_session(id, true));
    for session in [&b, &ending, &unmarked] {
        session.state.fail_read.set(true);
    }
    let pid = std::process::id();
    let unmarked = unmarked.with_process("other.exe", pid + 1);
    let unregistered = audio_session("unregistered", true).with_process("chat.exe", pid + 2);

    let mut app = Monitor::new(true);
    app.config.add_target("other.exe");
    let initial = [&a, &b, &ending, &unmarked, &unregistered];
    let detail = app.scan(&initial, Mode::Foreground).unwrap();
    assert!(detail.contains("ISimpleAudioVolume::GetMute"), "{detail}");
    assert!(!a.muted() && b.muted());
    assert!(app.recovery.is_empty() && app.config.targets[0].managed_muted);
    assert_eq!(app.live.snapshot().len(), 2);

    a.set_muted(true);
    ending.state.expired.set(true);
    let new_sibling = audio_session("C", true);
    let reused = audio_session("old", true);
    let unreadable_wrapper = b.fresh_handle("B");
    unreadable_wrapper.state.fail_read.set(true);
    let later = [
        &a,
        &new_sibling,
        &reused,
        &unreadable_wrapper,
        &unmarked,
        &unregistered,
    ];
    assert!(app.scan(&later, Mode::Paused).is_some());
    assert_eq!(app.live.snapshot().len(), 1);
    assert!(b.muted());
    assert!(ending.muted() && reused.muted());

    for session in [&b, &ending, &unmarked, &unreadable_wrapper] {
        session.state.fail_read.set(false);
    }
    b.state.fail_write.set(true);
    assert!(app.scan(&[], Mode::Paused).is_some());
    b.state.fail_write.set(false);
    assert!(app.scan(&[], Mode::Paused).is_none());
    assert!(!b.muted() && !app.config.has_mute_recovery());
    assert!(a.muted() && new_sibling.muted());
    assert!(unmarked.muted() && unregistered.muted());
}
