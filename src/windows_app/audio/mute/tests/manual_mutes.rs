use super::*;
use std::sync::atomic::Ordering::Relaxed;

#[test]
fn a_missed_first_read_does_not_turn_a_manual_mute_into_a_replacement() {
    for mode in [Mode::Foreground, Mode::Paused, Mode::Exit] {
        for manual_first in [false, true] {
            let (mut app, [game, manual]) = playback_case([("game", false), ("manual", true)]);
            let mut rows = [&game, &manual];
            if manual_first {
                rows.reverse();
            }
            manual.state.fail_next_read.set(true);
            assert!(app.scan(&rows, Mode::Background).is_some());
            assert!(game.muted() && manual.muted());
            assert!(app.scan(&rows, Mode::Background).is_none());

            game.expire();
            if matches!(mode, Mode::Exit) {
                app.live.release_all();
            }
            assert!(app.scan(&[&manual], mode).is_none());
            assert!(manual.muted());
            if matches!(mode, Mode::Foreground) {
                let replacement = audio_session("replacement", true);
                app.scan(&[&manual, &replacement], mode);
                assert!(manual.muted() && !replacement.muted());
            }
        }
    }
}

#[test]
fn monitoring_resumes_when_an_initially_unreadable_session_becomes_audible() {
    for initially_muted in [false, true] {
        let (mut app, [game]) = playback_case([("game", initially_muted)]);
        game.state.fail_next_read.set(true);
        assert!(app.scan(&[&game], Mode::Background).is_some());
        assert_eq!(game.muted(), initially_muted);
        assert!(!app.config.has_mute_recovery());

        game.set_muted(false);
        assert!(app.scan(&[&game], Mode::Background).is_none());
        assert!(game.muted() && app.config.has_mute_recovery());
        assert!(app.scan(&[&game], Mode::Foreground).is_none());
        assert!(!game.muted() && !app.config.has_mute_recovery());
    }
}

#[test]
fn a_live_manual_mute_survives_a_new_handle_while_its_id_is_unavailable() {
    for mode in [Mode::Foreground, Mode::Paused] {
        for first_read_fails in [false, true] {
            let (mut app, [game, manual, next]) =
                playback_case([("game", false), ("manual", true), ("next", true)]);
            manual.state.hidden_id.set(true);
            manual.state.fail_next_read.set(first_read_fails);
            app.config.add_target("other.exe");
            let other = audio_session("other", false).with_process("other.exe", u32::MAX);
            app.at_output(Mode::Background, "speakers", &[&game, &manual, &other]);
            game.expire();
            other.expire();
            let alias = manual.fresh_handle("manual");
            for _ in 0..2 {
                app.at_output(mode, "speakers", &[&alias]);
                assert!(manual.muted());
            }
            let error = app.outputs(mode, &[("speakers", &alias), ("usb", &next)]);
            assert!(error.is_none() && manual.muted() && !next.muted());
        }
    }
}

#[test]
fn an_unreadable_manual_mute_is_not_a_replacement() {
    for mode in [Mode::Foreground, Mode::Paused] {
        for old_id_hidden in [true, false] {
            let (mut app, [game, manual, next]) =
                playback_case([("game", false), ("manual", true), ("next", true)]);
            manual.state.hidden_id.set(old_id_hidden);
            app.scan(&[&game, &manual], Mode::Background);
            game.expire();
            if matches!(mode, Mode::Paused) {
                app.scan(&[], mode);
                let audible = audio_session("audible", false);
                audible.state.hidden_id.set(true);
                assert!(app.scan(&[&audible], mode).is_none());
            }
            let alias = manual.fresh_handle("manual");
            alias.state.hidden_id.set(!old_id_hidden);
            next.state.hidden_id.set(!old_id_hidden);
            manual.state.fail_next_read.set(true);
            manual.state.state_reads.store(0, Relaxed);
            manual.state.id_reads.store(0, Relaxed);
            let rows = [&alias, &next];
            let detail = app.scan(&rows, mode).unwrap();
            assert!(manual.muted() && next.muted());
            assert!(detail.contains("GetMute") && detail.contains("0xFFFFFFFF"));
            assert_eq!(manual.state.state_reads.load(Relaxed), 1);
            assert_eq!(
                manual.state.id_reads.load(Relaxed),
                usize::from(old_id_hidden)
            );
            assert_eq!(next.state.id_reads.load(Relaxed), 1);

            manual.state.hidden_id.set(false);
            alias.state.hidden_id.set(false);
            next.state.hidden_id.set(false);
            assert!(app.scan(&rows, mode).is_none());
            assert!(manual.muted() && !next.muted());
        }
    }
}

#[test]
fn an_audible_session_cannot_be_the_muted_candidate_even_without_an_id() {
    for listed in [false, true] {
        let (mut app, [game, manual, next]) =
            playback_case([("game", false), ("manual", true), ("next", true)]);
        manual.state.hidden_id.set(true);
        app.scan(&[&game, &manual], Mode::Background);
        game.expire();
        let rows = [&next, &manual];
        let visible = &rows[..1 + usize::from(listed)];
        assert!(app.scan(visible, Mode::Foreground).is_some());
        assert!(manual.muted() && next.muted());

        manual.set_muted(false);
        assert!(app.scan(visible, Mode::Foreground).is_none());
        assert!(!next.muted() && !manual.muted());
        assert_eq!(next.state.id_reads.load(Relaxed), 1);
    }
}

#[test]
fn a_distinct_stream_on_the_same_output_can_replace_the_missing_game() {
    for expired in [false, true] {
        let (mut app, [game, manual, next]) =
            playback_case([("game", false), ("manual", true), ("next", true)]);
        manual.state.hidden_id.set(true);
        app.scan(&[&game, &manual], Mode::Background);
        game.expire();
        let blocked = app.scan(&[&next], Mode::Foreground).unwrap();
        assert!(blocked.contains("GetSessionInstanceIdentifier") && next.muted());
        if expired {
            manual.expire();
        } else {
            manual.state.hidden_id.set(false);
        }
        assert!(app.scan(&[&next], Mode::Foreground).is_none());
        assert!(manual.muted() && !next.muted());
    }
}

#[test]
fn a_manual_foreground_session_stays_muted_if_it_stops_playing_on_the_first_focus_loss() {
    let (mut app, [game, independent]) = playback_case([("game", false), ("independent", true)]);
    let rows = [("speakers", &game), ("headset", &independent)];

    app.outputs(Mode::Foreground, &rows);
    assert!(app.live.is_empty() && !app.config.has_mute_recovery());
    assert!(!game.muted() && independent.muted());

    app.assert_manual_mute_on_resume(&rows, &game, &independent);
    assert!(app.live.is_empty() && !app.config.has_mute_recovery());

    let (mut app, [a, manual, b]) = playback_case([("A", false), ("M", false), ("B", true)]);
    app.on_device(Mode::Foreground, "headset", &[&manual]);
    manual.set_muted(true);
    app.on_device(Mode::Foreground, "speakers", &[]);
    app.on_device(Mode::Background, "speakers", &[&a]);
    a.expire();
    app.on_device(Mode::Foreground, "headset", &[&manual]);
    assert!(manual.muted());
    app.on_device(Mode::Foreground, "headset", &[&b, &manual]);
    assert!(!b.muted() && manual.muted());
}

#[test]
fn a_manually_muted_session_stays_muted_when_playback_resumes() {
    for (game_started, second_already_muted) in [(true, true), (true, false), (false, true)] {
        let (mut app, [game, second]) =
            playback_case([("game", false), ("second", second_already_muted)]);
        let rows = [("speakers", &game), ("headset", &second)];

        if game_started {
            app.outputs(Mode::Background, &rows);
            app.outputs(Mode::Foreground, &rows);
            assert!(!game.muted());
            assert_eq!(second.muted(), second_already_muted);
            second.set_muted(true);
        } else {
            app.outputs(Mode::Background, &rows[1..]);
            assert!(!app.config.has_mute_recovery());
        }
        app.assert_manual_mute_on_resume(&rows, &game, &second);
    }
}

#[test]
fn a_restored_speaker_returning_muted_preserves_the_headsets_own_recovery() {
    for (used_headset, kept_headset) in [(false, false), (true, true), (true, false)] {
        let (mut app, [a, b, c]) = playback_case([("A", false), ("B", true), ("C", true)]);
        for mode in [Mode::Background, Mode::Foreground] {
            app.on_device(mode, "speakers", &[&a]);
        }
        assert!(!a.muted());
        if used_headset {
            app.on_device(Mode::Foreground, "headset", &[&b]);
            assert!(!b.muted());
        } else {
            app.on_device(Mode::Foreground, "headset", &[]);
        }
        let back = a.fresh_handle("A");
        back.set_muted(true);
        if !used_headset {
            back.state.hidden_id.set(true);
            for mode in [Mode::UnidentifiedForeground, Mode::Foreground] {
                app.at_output(mode, "speakers", &[&back, &c]);
                assert!(back.muted() && c.muted());
            }
            back.state.hidden_id.set(false);
        }
        if kept_headset {
            app.outputs(
                Mode::Foreground,
                &[("speakers", &back), ("speakers", &c), ("headset", &b)],
            );
        } else {
            app.on_device(Mode::Foreground, "speakers", &[&back, &c]);
        }
        assert!(back.muted());
        assert_eq!(c.muted(), !used_headset || kept_headset);
    }
}

#[test]
fn returning_to_the_speaker_does_not_require_a_readable_session_id() {
    let (mut app, [a, b, c]) = playback_case([("A", false), ("B", true), ("C", true)]);
    for mode in [Mode::Background, Mode::Foreground] {
        app.on_device(mode, "speakers", &[&a]);
    }
    app.on_device(Mode::Foreground, "headset", &[&b]);
    assert!(!a.muted() && !b.muted());
    c.state.hidden_id.set(true);
    app.on_device(Mode::Foreground, "speakers", &[&c]);
    app.on_device(Mode::Foreground, "speakers", &[]);
    let next = c.fresh_handle("C");
    next.state.hidden_id.set(true);
    app.on_device(Mode::Foreground, "speakers", &[&next]);
    assert!(!c.muted() && !app.config.has_mute_recovery());
}

#[test]
fn a_user_can_mute_a_restored_session_while_it_is_missing_from_the_list() {
    for intermediate in [
        None,
        Some(Mode::Foreground),
        Some(Mode::UnidentifiedForeground),
    ] {
        let (mut app, [game]) = playback_case([("A", false)]);
        observe_muted_speakers(&mut app, &game);
        app.scan(&[], Mode::Foreground);
        assert!(!game.muted());
        game.set_muted(true);
        if let Some(mode) = intermediate {
            app.inventory(
                mode,
                &[("speakers", unreadable("session query failed"))],
                None,
            );
            game.state.disconnected.set(true);
        }
        game.expire();
        let b = audio_session("B", true);
        app.at_output(Mode::Foreground, "headset", &[&b]);
        assert!(b.muted());
        let same_a = game.fresh_handle("A");
        app.outputs(Mode::Foreground, &[("speakers", &same_a), ("headset", &b)]);
        assert!(game.muted() && b.muted());
    }
}

#[test]
fn user_muting_one_returned_member_preserves_manual_audio_and_other_missing_members() {
    let (mut app, [a, b], [manual, c, d]) = two_audible_sources(["M", "C", "D"]);
    let original = [("speakers", &a), ("headset", &b), ("headset", &manual)];

    app.outputs(Mode::Foreground, &original);
    for (mode, muted) in [(Mode::Background, true), (Mode::Foreground, false)] {
        app.outputs(mode, &original);
        assert_eq!((a.muted(), b.muted()), (muted, muted));
    }
    a.set_muted(true);
    app.outputs(Mode::Foreground, &original);
    assert!(a.muted() && manual.muted());

    a.expire();
    app.at_output(Mode::Foreground, "headset", &[&b, &manual]);
    b.expire();
    let same_a = a.fresh_handle("A");
    app.outputs(
        Mode::Foreground,
        &[("speakers", &same_a), ("headset", &manual)],
    );
    assert!(a.muted());
    app.at_output(Mode::Foreground, "headset", &[&manual, &c]);
    assert!(manual.muted() && !c.muted());
    app.outputs(
        Mode::Foreground,
        &[("usb", &d), ("headset", &c), ("headset", &manual)],
    );
    assert!(a.muted() && manual.muted());
    assert!(!c.muted() && d.muted());
}

#[test]
fn manual_mutes_preserve_the_other_source_when_an_original_and_its_replacement_overlap() {
    for mute_stable in [false, true] {
        let (mut app, [a, b], [c, d, e]) = two_audible_sources(["C", "D", "E"]);
        let old = ("old", &a);
        let stable = ("stable", &b);
        let replacement = ("headset", &c);
        app.on_outputs(Mode::Background, &["old", "stable"], &[old, stable]);
        assert!(a.muted() && b.muted());
        app.foreground_on(&["stable", "headset"], &[stable, replacement]);
        assert!(a.muted() && !b.muted() && !c.muted());
        let connected = ["old", "stable", "headset"];
        app.foreground_on(&connected, &[old, stable, replacement]);
        assert!(!a.muted() && !b.muted() && !c.muted());
        a.set_muted(!mute_stable);
        b.set_muted(mute_stable);
        c.set_muted(!mute_stable);
        app.foreground_on(&connected, &[old, stable, replacement]);
        let (connected, sessions): (&[_], &[_]) = if mute_stable {
            (&["stable", "next"], &[stable, ("next", &d), ("next", &e)])
        } else {
            (
                &["old", "headset", "next"],
                &[old, replacement, ("next", &d), ("next", &e)],
            )
        };
        app.foreground_on(connected, sessions);
        assert_eq!(
            (a.muted(), b.muted(), c.muted()),
            (!mute_stable, mute_stable, !mute_stable)
        );
        assert_ne!(d.muted(), e.muted());
    }
}

fn one_of_two_originals_replaced(a: &'static str, x: &'static str) -> (Monitor, [NamedSession; 3]) {
    let (mut app, [first, second, b]) = playback_case([(a, false), (x, false), ("B", true)]);
    for mode in [Mode::Background, Mode::Foreground] {
        app.on_device(mode, "speakers", &[&first, &second]);
        let muted = matches!(mode, Mode::Background);
        assert_eq!((first.muted(), second.muted()), (muted, muted));
    }
    app.on_device(Mode::Foreground, "headset", &[&b]);
    assert!(!b.muted());
    (app, [first.fresh_handle(a), second.fresh_handle(x), b])
}

#[test]
fn a_returning_original_fills_the_remaining_gap_regardless_of_its_id() {
    for (a_id, x_id) in [("01", "02"), ("02", "01")] {
        for (rows_before_mute, late_id) in [(2, false), (3, false), (3, true)] {
            let (mut app, [back, _, b]) = one_of_two_originals_replaced(a_id, x_id);
            let c = audio_session("C", true);
            let devices = ["speakers", "headset"];
            let rows = [("speakers", &back), ("headset", &b), ("headset", &c)];
            if late_id {
                back.state.hidden_id.set(true);
                app.foreground_on(&devices, &rows);
                assert!(c.muted());
                app.foreground_on(&devices, &rows[1..]);
                assert!(c.muted());
                back.state.fail_read.set(true);
                app.foreground_on(&devices, &rows);
                assert!(c.muted());
                back.state.fail_read.set(false);
                back.state.hidden_id.set(false);
            }
            app.foreground_on(&devices, &rows[..rows_before_mute]);
            assert!(!back.muted() && !b.muted() && c.muted());
            b.set_muted(true);
            app.foreground_on(&devices, &rows);
            assert!(!back.muted() && b.muted());
            assert!(c.muted(), "{a_id}, {rows_before_mute}");
        }
    }
}

#[test]
fn returning_originals_share_the_remaining_slot_regardless_of_id_order() {
    for (a, x, delayed) in [("A", "X", false), ("X", "A", false), ("X", "A", true)] {
        let (mut app, [back, audible, b]) = one_of_two_originals_replaced(a, x);
        let [c, d] = sessions([("C", true), ("D", true)]);
        back.set_muted(true);
        let rows = [("speakers", &back), ("speakers", &audible), ("headset", &b)];
        for hidden in [delayed, false] {
            audible.state.hidden_id.set(hidden);
            app.outputs(Mode::Foreground, &rows);
            assert!(back.muted() && !audible.muted() && !b.muted());
        }

        app.on_device(Mode::Foreground, "headset", &[&b, &c]);
        assert!(!c.muted());
        b.expire();
        app.on_device(Mode::Foreground, "headset", &[&c, &d]);
        assert!(!c.muted() && !d.muted());
    }
}

fn restored_original_and_replacement(
    manual: Option<&NamedSession>,
) -> (Monitor, NamedSession, NamedSession) {
    let (mut app, [a, b]) = playback_case([("A", false), ("B", true)]);
    let mut initial = vec![("speakers", &a)];
    if let Some(manual) = manual {
        initial.push(("usb", manual));
    }
    app.on_outputs(Mode::Background, &["speakers", "usb"], &initial);
    app.foreground_on(&["headset", "usb"], &[("headset", &b)]);
    assert!(a.muted() && !b.muted());
    let back = a.fresh_handle("A");
    app.outputs(Mode::Foreground, &[("speakers", &back), ("headset", &b)]);
    assert!(!back.muted() && !b.muted());
    (app, back, b)
}

#[test]
fn muting_the_replacement_keeps_the_restored_originals_recovery() {
    for known_manual in [false, true] {
        let [c, d] = sessions([("C", true), ("D", true)]);
        let (mut app, back, b) = restored_original_and_replacement(known_manual.then_some(&c));
        let both = [("speakers", &back), ("headset", &b)];
        let all = ["speakers", "headset", "usb"];
        b.set_muted(true);
        app.foreground_on(&all, &both);
        assert!(!back.muted() && b.muted());
        back.expire();
        b.expire();
        app.foreground_on(&all, &[]);
        let new = [("usb", &c), ("usb", &d)];
        app.foreground_on(&all, &new[..1]);
        assert_eq!(c.muted(), known_manual);
        app.foreground_on(&all, &new);
        assert_eq!((c.muted(), d.muted()), (known_manual, !known_manual));
    }
}

#[test]
fn losing_one_return_before_the_other_is_muted_keeps_one_successor() {
    for mute_original in [false, true] {
        for poll_after_loss in [false, true] {
            let (mut app, a, b) = restored_original_and_replacement(None);
            let [c, d] = sessions([("C", true), ("D", true)]);
            let devices = ["speakers", "headset", "usb"];
            let original = ("speakers", &a);
            let replacement = ("headset", &b);
            let (lost, remaining) = if mute_original {
                (replacement, original)
            } else {
                (original, replacement)
            };
            lost.1.expire();
            if poll_after_loss {
                app.foreground_on(&devices, &[remaining]);
            }
            remaining.1.set_muted(true);
            app.foreground_on(&devices, &[remaining]);
            remaining.1.expire();
            app.foreground_on(&devices, &[]);
            let next = [("usb", &c), ("usb", &d)];
            app.foreground_on(&devices, &next[..1]);
            app.foreground_on(&devices, &next);
            assert!(remaining.1.muted() && !c.muted() && d.muted());
            c.set_muted(true);
            c.expire();
            app.foreground_on(&devices, &next[1..]);
            assert!(c.muted() && d.muted());
        }
    }
}

#[test]
fn a_returning_substitute_fills_the_same_gap_even_if_its_id_arrives_late() {
    for late_id in [false, true] {
        let (mut app, a, b) = restored_original_and_replacement(None);
        a.expire();
        b.expire();
        app.scan(&[], Mode::Foreground);
        let back = b.fresh_handle("B");
        back.state.hidden_id.set(late_id);
        app.at_output(Mode::Foreground, "headset", &[&back]);
        back.state.hidden_id.set(false);
        app.at_output(Mode::Foreground, "headset", &[&back]);
        assert!(!back.muted());
        back.set_muted(true);
        app.at_output(Mode::Foreground, "headset", &[&back]);
        back.expire();
        let next = audio_session("C", true);
        app.at_output(Mode::Foreground, "usb", &[&next]);
        assert!(back.muted() && next.muted());
    }
}

#[test]
fn a_failed_mute_of_an_audible_session_cannot_claim_a_later_manual_mute() {
    for user_muted_game in [true, false] {
        let (mut app, [game, independent]) =
            playback_case([("game", false), ("independent", true)]);
        let rows = [("speakers", &game), ("headset", &independent)];
        app.outputs(Mode::Foreground, &rows);
        app.outputs(Mode::Background, &rows);
        game.set_muted(false);
        game.state.fail_write.set(true);
        let detail = app.outputs(Mode::Background, &rows).unwrap();
        assert!(
            detail.contains("ISimpleAudioVolume::SetMute(true)"),
            "{detail}"
        );
        assert!(app.live.is_empty());
        game.state.fail_write.set(false);
        if user_muted_game {
            game.set_muted(true);
        } else {
            independent.state.inactive.set(true);
            app.outputs(Mode::Background, &rows);
            assert!(game.muted());
            independent.state.inactive.set(false);
        }
        app.outputs(Mode::Foreground, &rows);
        assert_eq!(game.muted(), user_muted_game);
        assert!(independent.muted());
    }
    let (mut app, [a, b]) = playback_case([("A", false), ("B", false)]);
    b.state.fail_write.set(true);
    app.scan(&[&a], Mode::Background);
    assert!(app.scan(&[&a, &b], Mode::Background).is_some());
    assert!(!b.muted());
    b.set_muted(true);
    a.expire();
    assert!(app.scan(&[&b], Mode::Foreground).is_none());
    assert!(b.muted());
}
