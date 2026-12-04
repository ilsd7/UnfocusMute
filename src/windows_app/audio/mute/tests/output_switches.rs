use super::*;

fn leave_game_between_scans(app: &mut Monitor) {
    let other = u32::MAX;
    let mut names = ProcessNameResolver::default();
    names.name_with(other, |_| Some("other.exe".into()), || true, || None);
    app.recovery
        .observe_intermediate_foregrounds(&[other], &mut names);
}

#[test]
fn a_replacement_waits_for_the_original_to_disappear_on_any_output() {
    for (output, unplug) in [("speakers", false), ("headset", false), ("headset", true)] {
        for (present_in_background, late_in_front) in [(true, false), (false, false), (false, true)]
        {
            if unplug && late_in_front {
                continue;
            }
            for candidate_first in [false, true] {
                let (mut app, [a, b, c]) = playback_case([("A", false), ("B", true), ("C", true)]);
                let original = ("speakers", &a);
                let candidate = (output, &b);
                let mut both = [original, candidate];
                if candidate_first {
                    both.reverse();
                }
                let at_focus_loss = if present_in_background {
                    &both[..]
                } else {
                    &[original]
                };
                app.outputs(Mode::Background, at_focus_loss);
                assert!(a.muted() && b.muted());
                if late_in_front {
                    app.outputs(Mode::Foreground, &[original]);
                    assert!(!a.muted());
                }
                app.outputs(
                    if unplug {
                        Mode::Background
                    } else {
                        Mode::Foreground
                    },
                    &both,
                );
                assert_eq!(a.muted(), unplug);
                assert!(b.muted());
                if unplug {
                    app.on_device(Mode::Background, output, &[&b]);
                    assert!(b.muted());
                } else {
                    a.expire();
                }
                let same_b = b.fresh_handle("B");
                let candidate = (output, &same_b);
                app.outputs(Mode::Foreground, &[candidate]);
                assert_eq!(b.muted(), present_in_background);
                let mut current = [candidate, ("usb", &c)];
                if !candidate_first {
                    current.reverse();
                }
                app.outputs(Mode::Foreground, &current);
                let (replacement, independent) = if present_in_background {
                    (&c, &b)
                } else {
                    (&b, &c)
                };
                assert!(!replacement.muted() && independent.muted());
                if unplug {
                    continue;
                }
                let returned_a = audio_session("A", true);
                let restored = [("speakers", &returned_a), candidate, ("usb", &c)];
                app.outputs(Mode::Foreground, &restored);
                assert!(returned_a.muted() && independent.muted() && !replacement.muted());
                replacement.set_muted(true);
                for rows in [&restored[1..], &restored[..]] {
                    app.outputs(Mode::Foreground, rows);
                    assert!(replacement.muted() && returned_a.muted() && independent.muted());
                }
            }
        }
    }
    for unplugged in [false, true] {
        let (mut app, [a, b, c]) = playback_case([("A", false), ("B", true), ("C", true)]);
        let both = [("speakers", &a), ("headset", &b)];
        app.outputs(Mode::Background, &both[..1]);
        app.outputs(Mode::Foreground, &both);
        assert!(!a.muted() && b.muted());
        if unplugged {
            for mode in [Mode::Foreground, Mode::Background] {
                app.on_device(mode, "speakers", &[&a]);
            }
        } else {
            app.outputs(Mode::Foreground, &both[..1]);
            b.state.fail_read.set(true);
            app.outputs(Mode::Background, &both);
            b.state.fail_read.set(false);
        }
        a.expire();
        app.outputs(Mode::Foreground, &[both[1], ("usb", &c)]);
        assert!(b.muted() && !c.muted());
    }
}

#[test]
fn only_the_process_actually_muted_in_the_background_can_get_a_replacement() {
    for pid_only in [false, true] {
        for initially_muted in [false, true] {
            let (mut app, [a, b, mut sibling]) = playback_case([
                ("A", initially_muted),
                ("B", true),
                ("other instance", true),
            ]);
            sibling.control.pid = u32::MAX;
            let other = audio_session("other game", true).with_process("other.exe", u32::MAX - 1);
            app.use_game_pid(pid_only.then_some(a.control.pid));
            expire_muted_speakers(&mut app, &a);
            app.at_output(Mode::Foreground, "headset", &[&sibling, &other, &b]);
            assert_eq!(b.muted(), initially_muted);
            assert!(sibling.muted() && other.muted());
        }
    }
}

#[test]
fn a_missing_session_waits_through_empty_and_partial_foreground_scans() {
    let (mut app, [a, b]) = playback_case([("A", false), ("B", true)]);
    expire_muted_speakers(&mut app, &a);
    app.scan(&[], Mode::Background);
    assert!(app.config.has_mute_recovery() && app.recovery.confirmed_count() == 0);
    for partial in [false, true, false] {
        app.inventory(
            Mode::Foreground,
            &[],
            partial.then_some("enumeration failed"),
        );
        assert!(app.config.has_mute_recovery());
    }
    let audible = audio_session("X", false);
    let current = [("headset", &b), ("headset", &audible)];
    app.outputs(Mode::UnidentifiedForeground, &current);
    assert!(b.muted() && !audible.muted());
    assert!(app.config.has_mute_recovery());
    app.outputs(Mode::Foreground, &current);
    assert!(!b.muted() && !audible.muted());
    assert!(!app.config.has_mute_recovery());
}

#[test]
fn batched_foreground_changes_end_only_a_return_that_the_game_left() {
    const RELATED: u32 = u32::MAX;
    const OTHER: u32 = u32::MAX - 1;
    const UNKNOWN: u32 = u32::MAX - 2;
    for (already_returned, earlier, should_restore) in [
        (true, &[RELATED][..], true),
        (true, &[UNKNOWN][..], true),
        (true, &[OTHER][..], false),
        (false, &[OTHER, RELATED][..], true),
        (false, &[RELATED, OTHER][..], false),
    ] {
        let (mut app, [old]) = playback_case([("old", false)]);
        app.at_output(Mode::Background, "speakers", &[&old]);
        old.expire();
        app.scan(&[], Mode::Background);
        if already_returned {
            app.scan(&[], Mode::Foreground);
        }

        let mut names = ProcessNameResolver::default();
        for (pid, name) in [
            (RELATED, Some("game.exe")),
            (OTHER, Some("other.exe")),
            (UNKNOWN, None),
        ] {
            names.name_with(pid, |_| name.map(str::to_owned), || true, || None);
        }
        app.recovery
            .observe_intermediate_foregrounds(earlier, &mut names);
        let late = audio_session("late session", true);
        app.at_output(Mode::Foreground, "headset", &[&late]);
        assert_eq!(!late.muted(), should_restore);
    }
}

#[test]
fn failed_unmute_survives_focus_changes_until_the_new_game_audio_appears() {
    let (mut app, [old, voice]) = playback_case([("old game audio", false), ("voice", true)]);
    app.scan(&[&old, &voice], Mode::Foreground);
    app.scan(&[&old, &voice], Mode::Background);
    old.state.fail_write.set(true);
    assert!(app.scan(&[&old, &voice], Mode::Foreground).is_some());
    old.expire();
    app.scan(&[&voice], Mode::Background);
    assert!(app.config.has_mute_recovery());
    app.scan(&[&voice], Mode::Foreground);
    let next = audio_session("new game audio", true);
    app.scan(&[&voice, &next], Mode::Foreground);
    assert!(!next.muted() && voice.muted() && !app.config.has_mute_recovery());
}

#[test]
fn a_failed_release_does_not_carry_other_sessions_into_the_next_cycle() {
    let (mut app, [a, x], [c]) = two_audible_sources(["C"]);
    let both = [("speakers", &a), ("usb", &x)];
    app.outputs(Mode::Background, &both);
    x.state.fail_write.set(true);
    assert!(app.outputs(Mode::Foreground, &both).is_some());
    assert!(!a.muted() && x.muted());

    app.on_device(Mode::Background, "usb", &[&x]);
    x.state.fail_write.set(false);
    app.on_device(Mode::Foreground, "usb", &[&x, &c]);
    assert!(!x.muted() && c.muted() && !app.config.has_mute_recovery());
}

#[test]
fn intermediate_focus_loss_keeps_failed_handles_and_known_manual_streams() {
    for unplugged in [false, true] {
        let (mut app, [source, independent]) =
            playback_case([("source", false), ("independent", true)]);
        let rows = [("speakers", &source), ("headset", &independent)];
        app.outputs(Mode::Background, &rows);
        source.state.fail_write.set(true);
        assert!(app.outputs(Mode::Foreground, &rows).is_some());

        leave_game_between_scans(&mut app);
        assert!(!app.live.is_empty());
        assert!(source.muted() && independent.muted());
        if unplugged {
            let next = audio_session("replacement", true);
            app.on_device(Mode::Foreground, "headset", &[&independent, &next]);
            assert!(!next.muted() && independent.muted() && !app.config.has_mute_recovery());
            continue;
        }
        source.state.fail_write.set(false);
        independent.state.inactive.set(true);
        app.outputs(Mode::Foreground, &rows);
        assert!(!source.muted() && app.live.is_empty());
        app.outputs(Mode::Background, &rows);
        independent.state.inactive.set(false);
        app.outputs(Mode::Foreground, &rows);
        assert!(independent.muted());
    }
}

#[test]
fn each_missing_member_of_the_background_group_can_be_replaced_again() {
    let (mut app, [a, b], [c, d, e]) = two_audible_sources(["C", "D", "E"]);
    let unmanaged = audio_session("0", false);
    let speaker = ("speakers", &a);
    let headset = ("headset", &b);
    let replacement = ("headset", &c);
    let usb = ("usb", &d);
    let next_speaker = ("speakers", &e);
    let manual = ("headset", &unmanaged);

    app.outputs(Mode::Background, &[speaker]);
    app.outputs(Mode::Background, &[speaker, headset]);
    assert!(a.muted() && b.muted());
    app.outputs(Mode::Foreground, &[manual, headset, speaker]);
    assert!(!a.muted() && !b.muted());
    unmanaged.set_muted(true);
    app.outputs(Mode::Foreground, &[manual, speaker, headset]);

    a.expire();
    app.outputs(Mode::Foreground, &[manual, replacement, headset]);
    assert!(!c.muted());
    app.outputs(Mode::Foreground, &[usb, replacement, headset, manual]);
    assert!(d.muted());

    c.expire();
    let fresh_c = c.fresh_handle("C");
    b.expire();
    app.outputs(Mode::Foreground, &[("headset", &fresh_c), usb, manual]);
    assert!(!c.muted() && !d.muted());
    app.outputs(
        Mode::Foreground,
        &[next_speaker, usb, ("headset", &fresh_c), manual],
    );
    assert!(e.muted());

    fresh_c.state.expired.set(true);
    app.outputs(Mode::Foreground, &[manual, next_speaker, usb]);
    assert!(!e.muted() && !d.muted());
    assert!(unmanaged.muted());
}

#[test]
fn simultaneous_candidates_only_fill_missing_members_across_outputs() {
    for lost in [1, 2] {
        for second_output in ["headset", "usb"] {
            for reverse in [false, true] {
                let (mut app, [a, b], [c, d, e]) = two_audible_sources(["C", "D", "E"]);
                let originals = [("speakers", &a), ("headset", &b)];
                app.outputs(Mode::Background, &originals[..lost]);
                assert!(a.muted());
                assert_eq!(b.muted(), lost == 2);
                a.expire();
                b.expire();

                let mut candidates = [("headset", &c), (second_output, &d), (second_output, &e)];
                if reverse {
                    candidates.reverse();
                }
                let current_mutes = || [&c, &d, &e].map(NamedSession::muted);
                app.outputs(Mode::Foreground, &candidates);
                let first = current_mutes();
                assert_eq!(first.iter().filter(|&&muted| !muted).count(), lost);
                candidates.reverse();
                app.outputs(Mode::Foreground, &candidates);
                assert_eq!(current_mutes(), first);
            }
        }
    }
}

#[test]
fn a_fresh_control_for_the_original_instance_takes_precedence_over_a_candidate() {
    for (candidate_first, delayed_id) in [(false, false), (true, false), (true, true)] {
        let (mut app, [a, b]) = playback_case([("A", false), ("B", true)]);
        a.state.hidden_id.set(delayed_id);
        observe_muted_speakers(&mut app, &a);
        if delayed_id {
            a.state.hidden_id.set(false);
            app.at_output(Mode::Foreground, "speakers", &[&a]);
            assert!(!a.muted());
        }
        a.expire();
        let same_a = a.fresh_handle("A");
        let mut current = [("speakers", &same_a), ("headset", &b)];
        if candidate_first {
            current.reverse();
        }
        for _ in 0..2 {
            app.outputs(Mode::Foreground, &current);
            assert!(!a.muted() && b.muted());
            current.reverse();
        }
    }

    for original_missing in [false, true] {
        let (mut app, [b, a]) = playback_case([("B", true), ("A", false)]);
        a.state.hidden_id.set(original_missing);
        let alias = a.fresh_handle("A");
        alias.state.hidden_id.set(!original_missing);
        app.at_output(Mode::Background, "speakers", &[&a]);
        let current = [("speakers", &alias), ("headset", &b)];
        app.outputs(Mode::Foreground, &current);
        assert!(!a.muted() && b.muted());
        if !original_missing {
            a.expire();
            app.outputs(Mode::Foreground, &current[..1]);
            app.outputs(Mode::Foreground, &current);
            assert!(!alias.muted() && b.muted());
            a.set_muted(true);
        }
        a.state.hidden_id.set(false);
        alias.state.hidden_id.set(false);
        a.expire();
        app.outputs(Mode::Foreground, &current);
        assert_eq!(a.muted(), !original_missing);
        assert!(b.muted());
    }
}

#[test]
fn unidentified_handles_only_reserve_originals_they_could_have_replaced() {
    for (count, manual_expires) in [
        (1, None),
        (2, None),
        (2, Some(false)),
        (2, Some(true)),
        (3, None),
    ] {
        let (mut app, [a, b, d]) = playback_case([("A", false), ("B", false), ("D", false)]);
        b.state.hidden_id.set(manual_expires == Some(true));
        let originals = [&a, &b, &d];
        for mode in [Mode::Background, Mode::Foreground] {
            app.on_device(mode, "speakers", &originals[..count]);
        }
        if let Some(expires) = manual_expires {
            b.set_muted(true);
            app.on_device(Mode::Foreground, "speakers", &originals[..count]);
            if expires {
                b.expire();
                app.on_device(Mode::Foreground, "speakers", &[&a]);
            }
        }
        let [x, y, z] = sessions([("X", false), ("Y", false), ("Z", false)]);
        let unknowns = &[&x, &y, &z][..count];
        for s in unknowns {
            s.state.hidden_id.set(true);
        }
        app.on_device(Mode::Foreground, "aux", unknowns);
        let outputs = ["speakers", "aux", "headset"];
        let seen_together: &[_] = match count {
            1 => &[(&a, &x)],
            2 => &[(&a, &x), (&a, &y)],
            _ => &[(&a, &z), (&b, &x), (&b, &y), (&d, &x), (&d, &y)],
        };
        for &(original, unknown) in seen_together {
            app.foreground_on(&outputs, &[("speakers", original), ("aux", unknown)]);
        }
        let candidates = sessions([("C1", true), ("C2", true), ("C3", true)]);
        let candidates = &candidates[..count];
        let rows: Vec<_> = unknowns
            .iter()
            .map(|&s| ("aux", s))
            .chain(candidates.iter().map(|s| ("headset", s)))
            .collect();
        app.foreground_on(&outputs[1..], &rows);
        assert_eq!(candidates.iter().filter(|s| !s.muted()).count(), 1);
        assert_eq!(b.muted(), manual_expires.is_some());
    }
}

#[test]
fn simultaneous_outputs_stay_distinct_across_focus_changes() {
    for mode in [Mode::Background, Mode::UnidentifiedForeground] {
        let (mut app, [a, x, c]) = playback_case([("A", false), ("X", true), ("C", true)]);
        x.state.hidden_id.set(true);
        app.on_device(Mode::UnidentifiedForeground, "speakers", &[&a]);
        assert!(!a.muted());
        app.on_device(Mode::Background, "speakers", &[&a]);
        if matches!(mode, Mode::UnidentifiedForeground) {
            app.on_device(Mode::Foreground, "speakers", &[&a]);
            x.set_muted(false);
        }
        let before = (a.muted(), x.muted());
        app.on_outputs(mode, &["speakers", "aux"], &[("speakers", &a), ("aux", &x)]);
        assert_eq!((a.muted(), x.muted()), before);
        x.set_muted(false);
        app.foreground_on(&["aux", "headset"], &[("aux", &x), ("headset", &c)]);
        assert!(!x.muted() && !c.muted());
    }
}

#[test]
fn an_audible_return_cannot_claim_a_later_independent_loss() {
    for already_replaced in [false, true] {
        for (late_id, focus) in [
            (false, Mode::Foreground),
            (true, Mode::Foreground),
            (false, Mode::UnidentifiedForeground),
            (true, Mode::UnidentifiedForeground),
        ] {
            let (mut app, [a, d, b, c]) =
                playback_case([("A", false), ("D", false), ("B", true), ("C", true)]);
            let devices = ["speakers", "second", "usb"];
            let original = [("speakers", &a), ("second", &d)];
            for mode in [Mode::Background, Mode::Foreground] {
                app.on_outputs(mode, &devices, &original);
            }
            if already_replaced {
                app.foreground_on(&devices[1..], &[("second", &d), ("usb", &b)]);
                assert!(!b.muted());
            }
            let back = a.fresh_handle("A");
            back.state.hidden_id.set(late_id);
            let stable = if already_replaced {
                ("usb", &b)
            } else {
                ("speakers", &a)
            };
            app.on_outputs(
                focus,
                &devices,
                &[stable, ("speakers", &back), ("second", &d)],
            );
            let mut rows = vec![("speakers", &back), ("usb", &c)];
            if already_replaced {
                rows.push(stable);
            }
            for hidden in [late_id, false] {
                back.state.hidden_id.set(hidden);
                app.foreground_on(&["speakers", "usb"], &rows);
                assert!(!back.muted() && !c.muted());
            }
        }
    }
}

#[test]
fn an_audible_handle_waiting_for_its_id_preserves_other_mutes() {
    for replacement in [false, true] {
        for (old_id_delayed, new_id_delayed, failed_read) in [
            (false, true, false),
            (false, true, true),
            (true, false, false),
            (true, true, true),
        ] {
            let (mut app, [a, b, c]) = playback_case([("A", false), ("B", true), ("C", true)]);
            let restored = if replacement { &b } else { &a };
            restored.state.hidden_id.set(old_id_delayed);
            app.on_device(Mode::Background, "speakers", &[&a]);
            app.on_device(Mode::Foreground, "speakers", &[&a]);
            let (output, id) = if replacement {
                app.on_device(Mode::Foreground, "headset", &[&b]);
                ("headset", "B")
            } else {
                ("speakers", "A")
            };
            assert!(!restored.muted());
            let back = restored.fresh_handle(id);
            back.state.hidden_id.set(new_id_delayed);
            back.state.fail_next_read.set(failed_read);
            app.on_device(Mode::Foreground, output, &[&back]);
            restored.expire();
            let again = restored.fresh_handle(id);
            let back = if old_id_delayed && !new_id_delayed {
                app.outputs(Mode::Foreground, &[("usb", &c), (output, &back)]);
                assert!(!back.muted() && c.muted());
                back.expire();
                app.on_device(Mode::Foreground, "other", &[]);
                &again
            } else {
                &back
            };
            for hidden in [true, false] {
                restored.state.hidden_id.set(hidden && old_id_delayed);
                back.state.hidden_id.set(hidden && new_id_delayed);
                app.outputs(Mode::Foreground, &[("usb", &c), (output, back)]);
                assert!(
                    !back.muted() && c.muted(),
                    "replacement={replacement} old_id_delayed={old_id_delayed} new_id_delayed={new_id_delayed}"
                );
            }
        }
    }
}

#[test]
fn one_handle_cannot_reserve_both_an_original_and_a_replacement() {
    let (mut app, originals, [b, c, d]) = two_audible_sources(["B1", "C", "D"]);
    for mode in [Mode::Background, Mode::Foreground] {
        app.on_device(mode, "speakers", &[&originals[0], &originals[1]]);
    }
    app.on_device(Mode::Foreground, "headset", &[&b]);
    let back = b.fresh_handle("B1");
    back.state.hidden_id.set(true);
    b.expire();
    let rows = [("headset", &back), ("usb", &c), ("usb", &d)];
    for hidden in [true, false] {
        back.state.hidden_id.set(hidden);
        app.foreground_on(&["headset", "usb"], &rows);
        assert!(!back.muted());
        assert_ne!(c.muted(), d.muted());
    }
}

#[test]
fn two_handles_for_one_unmute_leave_room_for_a_second_session() {
    for restored in [true, false] {
        let (mut app, [a, x], [c]) = two_audible_sources(["C"]);
        app.on_device(Mode::Background, "speakers", &[&a, &x]);
        if restored {
            app.on_device(Mode::Foreground, "speakers", &[&a, &x]);
        }
        app.on_device(Mode::Foreground, "usb", &[]);
        let back = a.fresh_handle("A");
        let alias = a.fresh_handle("A");
        back.set_muted(true);
        alias.state.hidden_id.set(true);
        let rows = [("speakers", &back), ("speakers", &alias), ("usb", &c)];
        app.foreground_on(&["speakers", "usb"], &rows);
        assert_eq!(back.muted(), restored);
        if restored {
            assert!(!c.muted());
        }
        alias.state.hidden_id.set(false);
        app.foreground_on(&["speakers", "usb"], &rows);
        assert_eq!((back.muted(), c.muted()), (restored, false));
    }
}

#[test]
fn an_idle_session_or_an_incomplete_inventory_does_not_open_another_stream() {
    let (mut app, [a, b]) = playback_case([("A", false), ("B", true)]);
    app.at_output(Mode::Background, "speakers", &[&a]);
    a.state.inactive.set(true);
    let both = [("headset", &b), ("speakers", &a)];
    app.outputs(Mode::Foreground, &both);
    assert!(!a.muted() && b.muted());

    let only_b = [("headset", &b)];
    app.foreground_on(&["headset", "speakers"], &only_b);
    assert!(b.muted());
    assert!(
        app.inventory(
            Mode::Foreground,
            &[("headset", b.visit())],
            Some("enumeration failed")
        )
        .is_some()
    );
    assert!(b.muted());
    a.state.inactive.set(false);
    app.outputs(Mode::Foreground, &both);
    assert!(!a.muted() && b.muted());

    for failed_output in ["speakers", "unrelated"] {
        let (mut app, [a, b]) = playback_case([("A", false), ("B", true)]);
        app.at_output(Mode::Background, "speakers", &[&a]);
        app.at_output(Mode::Foreground, "speakers", &[&a]);
        a.expire();
        app.inventory(
            Mode::Foreground,
            &[
                ("headset", b.visit()),
                (failed_output, unreadable("session query failed")),
            ],
            None,
        );
        assert_eq!(b.muted(), failed_output == "speakers");
        if failed_output == "speakers" {
            let same_a = a.fresh_handle("A");
            app.outputs(Mode::Foreground, &[("headset", &b), ("speakers", &same_a)]);
            assert!(!a.muted() && b.muted());
        }
    }
}

#[test]
fn confirmed_device_removal_releases_one_replacement_even_if_the_old_handle_is_unresponsive() {
    use windows::Win32::Media::Audio::{
        AUDCLNT_E_DEVICE_INVALIDATED, AUDCLNT_E_SERVICE_NOT_RUNNING,
    };
    for (unresponsive, error) in [
        (false, AUDCLNT_E_SERVICE_NOT_RUNNING),
        (true, AUDCLNT_E_SERVICE_NOT_RUNNING),
        (true, AUDCLNT_E_DEVICE_INVALIDATED),
    ] {
        let mut app = Monitor::new(false);
        let a = disconnectable_session("A", error);
        let b = audio_session("B", true);
        let c = audio_session("C", true);
        observe_muted_speakers(&mut app, &a);
        a.state.disconnected.set(unresponsive);

        let candidate = [("headset", &b)];
        let until_removal = error != AUDCLNT_E_DEVICE_INVALIDATED;
        for (snapshot, muted) in [
            (
                Outputs::named(&candidate).with_devices(&["headset", "speakers"]),
                until_removal,
            ),
            (
                Outputs::new([("headset", b.visit())], Some("enumeration failed")),
                until_removal,
            ),
            (Outputs::named(&candidate).with_devices(&["headset"]), false),
        ] {
            app.scan_source(Mode::Foreground, snapshot);
            assert_eq!(b.muted(), muted);
        }
        let both = [("headset", &c), ("headset", &b)];
        app.foreground_on(&["headset"], &both);
        assert!(!b.muted() && c.muted());
    }
    for unresponsive in [false, true] {
        let mut app = Monitor::new(false);
        let a = disconnectable_session("A", AUDCLNT_E_SERVICE_NOT_RUNNING);
        let b = audio_session("B", true);
        let c = audio_session("C", true);
        app.on_device(Mode::Background, "usb", &[&a]);
        a.state.disconnected.set(unresponsive);
        let rows = [("usb", &b), ("usb", &c)];
        for current in [&rows[..1], &rows[..]] {
            let reconnect = Outputs::named(current)
                .with_devices(&["usb"])
                .after_reconnect("usb");
            app.scan_source(Mode::Foreground, reconnect);
            assert!(!b.muted() && c.muted());
        }
    }
}

#[test]
fn speaker_headset_speaker_recovers_the_game_on_the_first_foreground_return() {
    for (foreground_on_headset, remute_headset, observe_remute_first) in [
        (false, false, false),
        (true, false, false),
        (true, true, true),
        (true, true, false),
    ] {
        for same_instance in [false, true] {
            let (mut app, [speaker, headset]) =
                playback_case([("speaker A", false), ("headset B", true)]);
            let returned = if same_instance {
                speaker.fresh_handle("speaker A")
            } else {
                audio_session("speaker C", true)
            };
            let late = audio_session("D", true);
            for (device, session) in [("speakers", &speaker), ("headset", &headset)] {
                app.on_device(Mode::Background, device, &[session]);
                assert!(session.muted());
            }
            if foreground_on_headset {
                app.on_device(Mode::Foreground, "headset", &[&headset]);
                assert!(!headset.muted());
                if remute_headset {
                    headset.set_muted(true);
                }
                if observe_remute_first {
                    app.on_device(Mode::Foreground, "headset", &[&headset]);
                }
                if same_instance {
                    let both = [
                        ("speakers", &returned),
                        ("headset", &headset),
                        ("speakers", &late),
                    ];
                    let snapshot = Outputs::named(&both)
                        .with_devices(&["headset", "speakers"])
                        .after_reconnect("headset");
                    app.scan_source(Mode::Foreground, snapshot);
                    assert!(!speaker.muted() && headset.muted() == remute_headset && late.muted());
                }
            } else {
                app.on_device(Mode::Background, "speakers", &[&returned]);
                assert!(returned.muted());
            }

            let speakers = [&late, &returned];
            app.on_device(
                Mode::Foreground,
                "speakers",
                &speakers[usize::from(!same_instance)..],
            );
            let still_muted = remute_headset && !same_instance;
            assert_eq!(returned.muted(), still_muted);
            assert_eq!(headset.muted(), !foreground_on_headset || remute_headset);
            app.on_device(Mode::Foreground, "speakers", &speakers);
            assert_eq!(returned.muted(), still_muted);
            assert_eq!(
                late.muted(),
                !same_instance || !foreground_on_headset || remute_headset
            );
            if remute_headset {
                let next = audio_session("new output", true);
                app.on_device(Mode::Foreground, "usb", &[&next]);
                assert!(next.muted() && headset.muted());
            }
        }
    }
}

#[test]
fn a_failed_unmute_keeps_its_idle_replacement_across_focus_changes() {
    for (unplugged, between_scans) in [(true, false), (true, true), (false, true), (false, false)] {
        let (mut app, [speaker, headset]) = playback_case([("A", false), ("B", true)]);
        app.on_device(Mode::Background, "speakers", &[&speaker]);
        headset.state.inactive.set(true);
        speaker.state.fail_write.set(!unplugged);
        let scan = |app: &mut Monitor, mode| {
            if unplugged {
                app.on_device(mode, "headset", &[&headset]);
            } else {
                app.outputs(mode, &[("speakers", &speaker), ("headset", &headset)]);
            }
        };
        scan(&mut app, Mode::Foreground);
        assert!(headset.muted() && app.config.has_mute_recovery());
        if between_scans {
            leave_game_between_scans(&mut app);
        } else {
            scan(&mut app, Mode::Background);
        }
        headset.state.inactive.set(false);
        app.on_device(Mode::Foreground, "headset", &[&headset]);
        assert!(!headset.muted() && !app.config.has_mute_recovery());
    }
}

#[test]
fn a_new_replacement_waits_until_playback_starts() {
    for (idle_first, headset_starts) in [(false, false), (true, false), (true, true)] {
        let outputs = ["headset", "speakers"];
        let (mut app, [a, b, c]) = playback_case([("A", false), ("B", true), ("C", true)]);
        app.on_outputs(Mode::Background, &outputs, &[("speakers", &a)]);
        assert!(a.muted());
        a.expire();
        app.on_outputs(Mode::Background, &outputs, &[("headset", &b)]);
        b.state.inactive.set(true);
        let current = [("headset", &b), ("speakers", &c)];
        app.on_outputs(Mode::Background, &outputs, &current);
        assert!(b.muted() && c.muted());
        if idle_first {
            app.foreground_on(&outputs, &current[..1]);
            assert!(b.muted());
        }
        if headset_starts {
            b.state.inactive.set(false);
            app.foreground_on(&outputs, &current[..1]);
            assert!(!b.muted());
        }
        app.foreground_on(&outputs, &current);
        assert_eq!((b.muted(), c.muted()), (!headset_starts, headset_starts));
    }
}

#[test]
fn a_returning_original_does_not_displace_its_audible_replacement() {
    for already_restored in [false, true] {
        for overlap in [false, true] {
            let (mut app, [a, b, c, d]) =
                playback_case([("A", false), ("B", true), ("C", true), ("D", true)]);
            app.on_device(Mode::Background, "speakers", &[&a]);
            if already_restored {
                app.on_device(Mode::Foreground, "speakers", &[&a]);
            }
            app.on_device(Mode::Foreground, "headset", &[&b]);
            assert!(!b.muted());
            let back = a.fresh_handle("A");
            back.state.inactive.set(true);
            let all = ["speakers", "headset", "usb"];
            if overlap {
                app.foreground_on(&all, &[("headset", &b), ("speakers", &back)]);
                assert!(!back.muted());
            }
            b.expire();
            let mut rows = [("usb", &c), ("speakers", &back), ("usb", &d)];
            app.foreground_on(&all, &rows[..2]);
            assert!(!back.muted() && !c.muted());
            rows.reverse();
            app.foreground_on(&all, &rows);
            assert!(!c.muted() && d.muted());
            back.expire();
            c.expire();
            let next = audio_session("E", true);
            app.foreground_on(&all, &[("usb", &d), ("usb", &next)]);
            assert_ne!(d.muted(), next.muted());
        }
    }
}

#[test]
fn simultaneous_returns_cannot_cover_a_later_loss_on_another_output() {
    for (delayed, remuted) in [(false, false), (true, false), (false, true), (true, true)] {
        let (mut app, [a, x, d]) = playback_case([("A", false), ("X", false), ("D", false)]);
        let [b, c] = sessions([("B", true), ("C", true)]);
        let originals = [("speakers", &a), ("speakers", &x), ("usb", &d)];
        for mode in [Mode::Background, Mode::Foreground] {
            app.outputs(mode, &originals);
        }
        app.foreground_on(&["headset", "usb"], &[("headset", &b), ("usb", &d)]);
        assert!(!b.muted());
        let back = a.fresh_handle("A");
        let rows = [
            ("speakers", &back),
            ("speakers", &x),
            ("headset", &b),
            ("usb", &d),
        ];
        for hidden in [delayed, false] {
            back.state.hidden_id.set(hidden);
            app.outputs(Mode::Foreground, &rows);
        }
        b.set_muted(remuted);
        let next = [rows[0], rows[1], rows[2], ("usb", &c)];
        app.outputs(Mode::Foreground, &next);
        assert!(c.muted());
        d.expire();
        app.outputs(Mode::Foreground, &next);
        assert_eq!((c.muted(), b.muted()), (false, remuted));
    }
}

#[test]
fn a_late_instance_id_only_continues_a_real_replacement() {
    for played_on_headset in [false, true] {
        let (mut app, [a, b, c]) = playback_case([("A", false), ("B", true), ("C", true)]);
        app.on_device(Mode::Background, "speakers", &[&a]);
        let headset = [&b];
        app.on_device(
            Mode::Foreground,
            "headset",
            &headset[..usize::from(played_on_headset)],
        );
        assert_eq!(b.muted(), !played_on_headset);
        let back = a.fresh_handle("A");
        back.state.hidden_id.set(true);
        for _ in 0..2 {
            app.on_device(Mode::Foreground, "speakers", &[&back]);
            assert!(!back.muted());
        }
        back.state.hidden_id.set(false);
        app.on_device(Mode::Foreground, "speakers", &[&back, &c]);
        assert_eq!(c.muted(), !played_on_headset);
    }
}

#[test]
fn reconnecting_both_original_outputs_preserves_an_independent_headset_mute() {
    let outputs = ["headset", "speakers"];
    let (mut app, [a, b], [independent]) = two_audible_sources(["C"]);
    let speakers = ("speakers", &a);
    let headset = ("headset", &b);
    app.on_outputs(Mode::Background, &["speakers"], &[speakers]);
    app.on_outputs(Mode::Background, &["headset"], &[headset]);
    assert!(a.muted() && b.muted());
    app.foreground_on(&outputs, &[("headset", &independent), headset, speakers]);
    assert!(!a.muted() && !b.muted());
    assert!(independent.muted());
}

#[test]
fn a_held_process_identifies_its_headset_when_the_name_lookup_fails() {
    let (mut app, [speaker, headset]) = playback_case([("speaker", false), ("headset", true)]);
    app.at_output(Mode::Background, "speakers", &[&speaker]);
    speaker.expire();
    app.scan(&[], Mode::Background);
    assert!(app.live.is_empty());
    app.inventory(Mode::Foreground, &[("headset", headset.unresolved())], None);
    assert!(!headset.muted());
}

#[test]
fn a_failed_replacement_attempt_cannot_eventually_unmute_two_candidates() {
    for read_fails in [false, true] {
        let (mut app, [a, b]) = playback_case([("A", false), ("B", true)]);
        b.state.fail_read.set(read_fails);
        b.state.fail_write.set(!read_fails);
        let c = audio_session("C", true);

        app.at_output(Mode::Background, "speakers", &[&a]);
        app.at_output(Mode::Foreground, "speakers", &[&a]);
        assert!(!a.muted());
        a.expire();
        app.at_output(Mode::Foreground, "headset", &[&b]);
        assert!(b.muted());
        let mut both = [("usb", &c), ("headset", &b)];
        app.outputs(Mode::Foreground, &both);

        b.state.fail_read.set(false);
        b.state.fail_write.set(false);
        both.reverse();
        app.outputs(Mode::Foreground, &both);
        let first = (b.muted(), c.muted());
        assert_ne!(first.0, first.1);
        both.reverse();
        app.outputs(Mode::Foreground, &both);
        assert_eq!((b.muted(), c.muted()), first);
    }
}

#[test]
fn a_failed_replacement_keeps_only_the_recovery_it_inherited() {
    for (headset_was_restored, left_again) in [(false, false), (true, false), (true, true)] {
        let (mut app, [a, b, c, d]) =
            playback_case([("A", false), ("B", true), ("C", true), ("D", true)]);
        app.on_device(Mode::Background, "speakers", &[&a]);
        if headset_was_restored {
            app.on_device(Mode::Foreground, "headset", &[&b]);
            assert!(!b.muted());
        }
        c.state.fail_write.set(true);
        assert!(app.on_device(Mode::Foreground, "usb", &[&c]).is_some());
        let back = a.fresh_handle("A");
        let all = ["speakers", "usb"];
        let current = [("speakers", &back), ("usb", &c), ("usb", &d)];
        app.foreground_on(&all, &current);
        assert!(!back.muted() && c.muted() && d.muted());
        if left_again {
            leave_game_between_scans(&mut app);
        }
        c.expire();
        app.foreground_on(&all, &[current[0], current[2]]);
        assert_eq!(d.muted(), !headset_was_restored || left_again);
    }
}
