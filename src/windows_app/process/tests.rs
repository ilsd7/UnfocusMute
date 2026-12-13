use super::*;

#[test]
fn current_process_lifetime_is_active() {
    let lifetime = ProcessLifetime::open(std::process::id())
        .expect("the current process must be open for synchronization");

    assert!(!lifetime.has_exited());
    assert!(lifetime.is_running());
}

#[test]
fn process_lifetime_detects_exit_without_pid_reuse() {
    let lifetime = crate::fixtures::before_process_exit(|pid| {
        let lifetime = ProcessLifetime::open(pid).unwrap();
        assert!(lifetime.is_running());
        lifetime
    });
    assert!(lifetime.has_exited());
    assert!(!lifetime.is_running());
}

#[test]
fn snapshot_names_accept_process_files_and_skip_system_entries() {
    for (name, expected) in [
        ("Game.BIN", Some("game.bin")),
        ("System", None),
        ("NUL.EXE", None),
    ] {
        let wide = crate::wide::to_wide(name);
        assert_eq!(
            normalize_supported_process_name_utf16(&wide).as_deref(),
            expected,
            "{name}"
        );
    }
}

fn cached_name(resolver: &mut ProcessNameResolver, pid: u32) -> Option<&str> {
    resolver.name_with(
        pid,
        |_| unreachable!(),
        || unreachable!(),
        || unreachable!(),
    )
}

#[test]
fn repeated_process_lookups_keep_the_first_verified_name() {
    let mut resolver = ProcessNameResolver::default();
    let names = [
        (30, "third.exe"),
        (10, "first.exe"),
        (20, "second.exe"),
        (40, "fourth.exe"),
    ];
    for (pid, name) in names {
        assert_eq!(
            resolver.name_with(
                pid,
                |_| Some(name.into()),
                || unreachable!(),
                || unreachable!()
            ),
            Some(name)
        );
    }
    for (pid, name) in names.into_iter().rev() {
        assert_eq!(cached_name(&mut resolver, pid), Some(name));
    }
}

fn process(pid: u32, name: &str) -> ProcessInfo {
    ProcessInfo {
        pid,
        name: name.into(),
    }
}

#[test]
fn refresh_sorts_deduplicates_and_discards_unconfirmed_rows_on_failure() {
    let mut list = ProcessList::default();
    assert_eq!(list.refresh(|_| Ok(true)), (false, None));
    assert_eq!(list.scratch.capacity(), 0);
    let a = process(10, "alpha.exe");
    let b = process(20, "alpha.exe");
    let z = process(30, "zeta.exe");
    for (input, complete, changed) in [
        (vec![z.clone(), b.clone(), a.clone(), b.clone()], true, true),
        (vec![b.clone(), a.clone(), z.clone()], false, false),
        (vec![a.clone(), b.clone(), z.clone()], true, false),
    ] {
        assert_eq!(
            list.refresh(|rows| {
                rows.extend(input);
                Ok(complete)
            }),
            (changed, None)
        );
        assert!(list.rows.iter().eq([&a, &b, &z]));
        assert_eq!(
            list.coverage,
            if complete {
                ListCoverage::Complete
            } else {
                ListCoverage::Partial
            }
        );
    }
    for changed in [true, false] {
        let result = list.refresh(|rows| {
            rows.push(process(40, "unfinished.exe"));
            Err("snapshot interrupted".into())
        });
        assert_eq!(result, (changed, Some("snapshot interrupted".into())));
        assert_eq!(list.coverage, ListCoverage::Failed);
        assert!(list.rows.is_empty() && list.scratch.is_empty());
    }
}

#[test]
fn process_name_snapshot_indexes_the_first_name_for_each_pid() {
    let entries = [
        (30, "third.exe"),
        (10, "first.exe"),
        (20, "second.exe"),
        (10, "duplicate.exe"),
    ];
    let mut names = ProcessNames::default();
    for (pid, name) in entries {
        names.push(pid, &crate::wide::to_wide(name));
    }
    assert_eq!(names.resolve(10).as_deref(), Some("first.exe"));
    assert_eq!(names.resolve(20).as_deref(), Some("second.exe"));
    assert_eq!(names.resolve(99), None);
}

#[test]
fn process_name_resolver_caches_direct_first_lookup_failures() {
    let mut names = ProcessNameResolver::default();
    assert_eq!(
        names.name_with(42, |_| None, || true, || Some(ProcessNames::default())),
        None
    );
    assert_eq!(cached_name(&mut names, 42), None);
}

#[test]
fn process_name_resolver_does_not_retry_failed_snapshot_load() {
    let mut names = ProcessNameResolver::default();
    let mut attempts = 0;
    let mut missing = |_| {
        attempts += 1;
        None
    };
    assert_eq!(names.name_with(42, &mut missing, || true, || None), None);
    assert_eq!(
        names.name_with(7, &mut missing, || unreachable!(), || unreachable!()),
        None
    );
    assert_eq!(attempts, 2);
}

#[test]
fn expired_session_skips_snapshot_and_a_live_sibling_can_still_resolve_its_pid() {
    let mut names = ProcessNameResolver::default();
    let snapshot = || {
        let mut names = ProcessNames::default();
        names.push(42, &crate::wide::to_wide("game.exe"));
        Some(names)
    };
    assert_eq!(
        names.name_with(42, |_| None, || false, || unreachable!()),
        None
    );
    assert_eq!(
        names.name_with(42, |_| None, || true, snapshot),
        Some("game.exe")
    );
    assert_eq!(cached_name(&mut names, 42), Some("game.exe"));
}
