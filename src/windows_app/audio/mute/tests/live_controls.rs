use super::*;

#[test]
fn stable_polls_reuse_the_snapshot_and_read_each_session_state_once() {
    use std::sync::atomic::Ordering::Relaxed;
    let (mut app, [game]) = playback_case([("owned", false)]);
    app.scan(Background, &[&game]);
    let snapshot = app.live.snapshot();
    game.state.state_reads.store(0, Relaxed);
    for _ in 0..100 {
        app.scan(Background, &[&game]);
    }
    assert_eq!(game.state.state_reads.load(Relaxed), 100);
    assert_eq!(game.state.id_reads.load(Relaxed), 1);
    assert!(game.muted());
    assert!(std::rc::Rc::ptr_eq(&snapshot, &app.live.snapshot()));
    game.expire();
    let alias = game.fresh_handle();
    app.scan(Background, &[&alias]);
    assert_eq!(alias.state.state_reads.load(Relaxed), 1);
    assert_eq!(alias.state.id_reads.load(Relaxed), 1);
    app.scan(Foreground, &[&alias]);
    assert!(app.live.snapshot().is_empty());
    assert_eq!(snapshot.len(), 1);
    assert!(!game.muted());
}

#[test]
fn reordering_and_refreshing_handles_keeps_the_manual_mute() {
    let (mut app, [b, a, manual]) = playback_case([("B", false), ("A", false), ("C", true)]);
    let same_a = a.fresh_handle();
    for rows in [[&b, &a, &manual], [&manual, &b, &a], [&same_a, &manual, &b]] {
        assert!(app.scan(Background, &rows).is_none());
        assert!(a.muted() && b.muted() && manual.muted());
        assert_eq!(app.live.snapshot().len(), 2);
    }
    assert!(app.scan(Foreground, &[&manual, &same_a, &b]).is_none());
    assert!(!a.muted() && !b.muted() && manual.muted());
    assert!(app.live.is_empty());
}

#[test]
fn overlapping_registrations_mark_enabled_rules_and_keep_failed_releases() {
    let mut app = Monitor::new(false);
    app.config.add_pid_target("game.exe", std::process::id());
    let session = audio_session("A", false);
    for name_enabled in [false, true, false] {
        app.config.set_target_enabled_at(0, name_enabled);
        assert!(app.scan(Background, &[&session]).is_none());
        assert_eq!(app.config.targets[0].managed_muted, name_enabled);
        assert!(app.config.targets[1].managed_muted && session.muted());
        assert_eq!(
            app.recovery.confirmed().len(),
            1 + usize::from(name_enabled)
        );
    }

    app.config.set_target_enabled_at(1, false);
    app.config.targets_mut()[1].managed_muted = false;
    assert!(app.recovery.reload(&mut app.config, &app.live));
    session.state.fail_write.set(true);
    assert!(app.scan(Paused, &[]).is_some());
    assert!(!app.config.targets[0].managed_muted && app.config.targets[1].managed_muted);
    session.state.fail_write.set(false);
    assert!(app.scan(Paused, &[]).is_none());
    assert!(!app.config.has_mute_recovery() && !session.muted());
}

#[test]
fn only_failed_controls_are_retried_after_a_device_disappears() {
    let (mut app, [a, b, manual]) = playback_case([("", false), ("", false), ("", true)]);
    app.scan(Background, &[&a, &b, &manual]);
    b.state.fail_write.set(true);
    assert!(app.scan(Paused, &[]).is_some());
    assert!(!a.muted() && b.muted());
    a.set_muted(true);
    b.state.fail_write.set(false);
    app.scan(Paused, &[]);
    assert!(a.muted() && !b.muted() && manual.muted());
    assert!(app.live.is_empty() && !app.config.targets[0].managed_muted);
}

#[test]
fn a_failed_background_mute_rechecks_the_other_handle_before_writing() {
    use std::sync::atomic::Ordering::Relaxed;
    for (muted, readable) in [(false, true), (true, true), (false, false)] {
        let (mut app, [old]) = playback_case([("owned", false)]);
        app.scan(Background, &[&old]);
        old.set_muted(false);
        old.state.fail_write.set(true);
        let other = audio_session("owned", muted);
        other.state.fail_read.set(!readable);
        let pair = old.control.clone().with_alternate(other.control.clone());
        let error = app.scan_events(
            Background,
            &[SessionVisit::Session(pair, Some("game.exe"))],
            None,
        );
        let claimed = readable && !muted;
        assert_eq!(old.state.mute_writes.load(Relaxed), 2);
        assert_eq!(other.state.mute_writes.load(Relaxed), usize::from(claimed));
        assert_eq!(app.config.has_mute_recovery(), claimed);
        assert_eq!(error.is_some(), !readable);
        if let Some(error) = error {
            assert!(error.contains("GetMute"), "{error}");
        }
        assert_eq!(other.muted(), muted || claimed);
        app.scan(Foreground, &[&other]);
        assert_eq!(other.muted(), muted);
    }
}

#[test]
fn the_last_scan_releases_a_session_if_either_handle_works() {
    use std::sync::atomic::Ordering::Relaxed;
    for fail_read in [false, true] {
        for (first_fails, second_fails) in [(true, false), (false, true), (true, true)] {
            let (mut app, a, [b]) = switching(["B"]);
            app.on_device(Background, "speakers", &[&a]);
            let second = b.fresh_handle();
            for (s, fails) in [(&b, first_fails), (&second, second_fails)] {
                if fail_read {
                    s.state.fail_read.set(fails);
                } else {
                    s.state.fail_write.set(fails);
                }
            }
            a.state.disconnected.set(true);
            app.live.end_session();
            app.live.release_all();
            let handles = b.control.clone().with_alternate(second.control.clone());
            assert!(handles.state().is_ok());
            assert_eq!(second.state.state_reads.load(Relaxed), 0);
            b.state.disconnected.set(true);
            assert!(handles.state().is_ok());
            b.state.disconnected.set(false);
            if !first_fails {
                second.state.fail_next_read.set(true);
            }
            let row = ("headset", SessionVisit::Session(handles, Some("game.exe")));
            let err = app.scan_source(Exit, Outputs::new([row], None).with_devices(&["headset"]));
            let pending = first_fails && second_fails;
            if !first_fails {
                assert!(second.state.fail_next_read.get());
                assert_eq!(b.state.mute_writes.load(Relaxed), 1);
                assert_eq!(second.state.mute_writes.load(Relaxed), 0);
            }
            assert_eq!(b.muted(), pending);
            assert_eq!(err.is_some(), pending);
            assert_eq!(app.config.has_mute_recovery(), pending);
        }
    }
}

#[test]
fn failed_restore_uses_a_new_control_only_for_the_owned_instance() {
    let (mut app, [old]) = playback_case([("owned", false)]);
    old.state.hidden_id.set(true);
    let manual = audio_session("manual", true);
    app.scan(Background, &[&old, &manual]);
    old.state.fail_write.set(true);
    app.config.set_target_enabled_at(0, false);

    let error = app.scan(Background, &[]).unwrap();
    assert_eq!(
        error,
        "ISimpleAudioVolume::SetMute(false): HRESULT 0xFFFFFFFF"
    );
    assert!(app.scan(Paused, &[&manual]).is_some());
    assert!(app.config.has_mute_recovery() && app.recovery.is_empty());

    old.state.hidden_id.set(false);
    let replacement = old.fresh_handle();
    assert!(app.scan(Paused, &[&manual, &replacement]).is_none());
    assert!(!old.muted() && manual.muted());
    assert!(app.live.is_empty() && !app.config.has_mute_recovery());
}

#[test]
fn replacement_handles_restore_their_sessions_across_pids() {
    let (mut app, [a, b]) = playback_case([("last", false), ("first", false)]);
    let name = "player.exe";
    app.config = crate::fixtures::config(&[name]);
    let a = a.with_process(name, std::process::id());
    let b = b.with_process(name, u32::MAX);
    assert!(app.scan(Background, &[&a, &b]).is_none());
    assert!(a.muted() && b.muted());

    a.state.fail_write.set(true);
    b.state.fail_write.set(true);
    let first = a.fresh_handle();
    let second = b.fresh_handle();
    assert_eq!(second.process_name, name);
    assert!(app.scan(Paused, &[&second, &first]).is_none());
    assert!(app.live.is_empty());
    assert!(!a.muted() && !b.muted());
}

#[test]
fn the_writable_control_restores_a_shared_session() {
    for (old_writes, new_reads, new_writes) in [
        (true, false, false),
        (true, true, false),
        (false, false, true),
        (false, true, false),
    ] {
        let (mut app, [original]) = playback_case([("shared", false)]);
        app.scan(Background, &[&original]);
        assert!(original.muted() && app.config.has_mute_recovery());
        original.state.fail_write.set(!old_writes);
        let replacement = original.fresh_handle();
        replacement.state.fail_read.set(!new_reads);
        replacement.state.fail_write.set(!new_writes);
        app.scan(Background, &[&replacement]);
        replacement.state.hidden_id.set(!old_writes);
        let error = app.scan(Paused, &[&replacement]);
        assert_eq!(error.is_some(), !old_writes && !new_writes);
        if error.is_some() {
            assert!(original.muted() && app.config.has_mute_recovery());
            original.state.fail_write.set(false);
            assert!(app.scan(Paused, &[&replacement]).is_none());
        }
        assert!(!original.muted() && !app.config.has_mute_recovery());
    }
}

#[test]
fn failed_unmute_is_retired_only_after_confirmed_expiry() {
    let (mut app, [old]) = playback_case([("old", false)]);
    app.scan(Background, &[&old]);
    old.state.fail_write.set(true);
    assert!(app.live.release_all().is_some());
    assert!(!app.live.is_empty());

    old.state.expired.set(true);
    assert!(app.scan(Background, &[]).is_none());
    assert!(app.live.is_empty() && app.config.has_mute_recovery());
    assert_eq!(app.recovery.confirmed().len(), 0);
}

#[test]
fn unresolved_sessions_warn_only_for_live_targets_that_need_audio() {
    let session = audio_session("unresolved", true);
    let pid = session.control.pid;
    for (registered, marked, mode) in [
        (Some(pid), false, Background),
        (Some(pid), true, Paused),
        (None, true, Paused),
        (Some(u32::MAX), true, Paused),
    ] {
        let mut app = Monitor::new(false);
        app.use_game_pid(registered);
        app.config.set_mute_markers(|_| marked);
        app.restart_recovery();
        for expired in [false, true] {
            session.state.expired.set(expired);
            let error = app.scan_events(mode, &[session.unresolved()], None);
            assert_eq!(
                error.is_some(),
                !expired && registered.is_none_or(|p| p == pid)
            );
            assert!(session.muted() && app.live.is_empty());
        }
    }
}

#[test]
fn confirmation_releases_live_controls_and_late_scans_cannot_reacquire_them() {
    let (mut app, a, [b]) = switching(["B"]);
    app.scan(Background, &[&a, &b]);
    assert!(app.live.end_session());
    assert!(!app.live.end_session());
    assert!(!a.muted() && b.muted());
    app.scan(Background, &[&a, &b]);
    assert!(!a.muted() && b.muted());
}

#[test]
fn expired_independent_controls_are_released_while_the_process_is_running() {
    for returned in [false, true] {
        let (mut app, [held]) = playback_case([("held", false)]);
        if returned {
            app.scan(Background, &[&held]);
            app.scan(Foreground, &[&held]);
        }
        for id in ["A", "B", "C"] {
            let session = audio_session(id, false);
            let volume = session.state.muted.clone();
            app.scan(Foreground, &[&held, &session]);
            session.expire();
            drop(session);
            app.scan(Foreground, &[&held]);
            assert_eq!(std::sync::Arc::strong_count(&volume), 1);
        }
    }
}
