use super::running::{registered_index, resolve};
use super::*;
use crate::config::normalize_supported_process_name_utf16;

#[test]
fn snapshot_filter_uses_the_same_filename_rules_as_registration() {
    let mut registered = crate::fixtures::config(&["game.exe", "게임.exe", "οσ.exe", "🎧.bin"]);
    registered.add_pid_target("game.exe", 7);
    let mut catalog = AppCatalog::default();
    catalog.sync_targets(&[], &registered.targets);
    let mut scratch = [0; 32];
    for input in [
        "OTHER.EXE",
        "GAME.EXE",
        r"C:\A\Game.EXE",
        "게임.exe",
        "ΟΣ.EXE",
        "🎧.BIN",
        " Game.exe",
        "Game.exe.bak",
        "game.exe\0unused",
    ] {
        let wide: Vec<_> = input.encode_utf16().collect();
        let expected = normalize_supported_process_name_utf16(&wide).and_then(|name| {
            registered
                .targets
                .iter()
                .position(|t| t.name.as_ref() == name)
        });
        assert_eq!(
            registered_index(&catalog.entries, &wide, &mut scratch),
            expected,
            "{input}"
        );
    }
    assert_eq!(
        registered_index(&catalog.entries, &[0xd800], &mut scratch),
        None
    );
}

fn request(pid: Option<u32>) -> Request {
    Request {
        name: "game.exe".into(),
        pid,
        app: known(1),
    }
}

fn known(id: u16) -> Option<Arc<AppInfo>> {
    let source = Source {
        path: vec![id],
        size: ICON_SIZE,
    };
    info(source, None).map(Arc::new)
}

fn info(source: Source, _: Option<&AppInfo>) -> Option<AppInfo> {
    Some(AppInfo {
        source,
        name: Some("Game".into()),
        icon: None,
    })
}

#[test]
fn only_unknown_stopped_apps_need_installation_lookup() {
    let mut requests = [None, Some(10), Some(30)].map(request);
    requests[0].app = None;
    requests[2].app = None;
    let paths = |_, _: &str| Some(vec![9]);
    let mut stopped = resolve(&mut requests, &RUNNING, ICON_SIZE, true, paths, info);
    assert_eq!(stopped.len(), 1);
    assert_eq!(stopped[0].pid, Some(30));
    stopped[0].app = known(8);
    assert_eq!(requests.each_ref().map(|r| updated(r).path[0]), [9, 9, 8]);
    assert!(resolve(&mut requests, &[], ICON_SIZE, false, paths, info).is_empty());
}

fn updated(request: &Request) -> &Source {
    &request.app.as_ref().unwrap().source
}

const RUNNING: [(usize, u32); 2] = [(0, 10), (0, 20)];

#[test]
fn exact_pid_and_distinct_paths_do_not_share_an_arbitrary_icon() {
    let paths = |pid, _: &str| Some(vec![pid as u16]);
    let mut pending = [None, Some(20), Some(30), Some(40)].map(request);
    pending[3].name = "other.exe".into();
    let running = [(0, 10), (0, 20), (3, 40)];
    resolve(&mut pending, &running, ICON_SIZE, false, paths, info);
    assert!(pending[0].app.is_none());
    assert_eq!(updated(&pending[1]).path, [20]);
    assert_eq!(updated(&pending[2]).path, [1]);
    assert_eq!(updated(&pending[3]).path, [40]);
}

#[test]
fn overlapping_registrations_share_paths_and_icons() {
    let mut pending = [None, Some(10), Some(20)].map(request);
    let mut paths = [r"C:\Games\Game.exe", r"c:\games\game.exe"].into_iter();
    let lookup = |_, _: &str| Some(win32::to_wide(paths.next().unwrap()));
    let mut reads = 0;
    let read = |src, old: Option<&AppInfo>| {
        reads += 1;
        info(src, old)
    };
    resolve(&mut pending, &RUNNING, ICON_SIZE, false, lookup, read);
    assert_eq!((paths.len(), reads), (0, 1));
    for r in &pending[1..] {
        assert!(std::ptr::eq(updated(r), updated(&pending[0])));
    }
}

#[test]
fn app_details_survive_retries_and_failed_icon_resizes() {
    let now = Instant::now();
    let catalog = AppCatalog {
        next: Some((now + REFRESH_INTERVAL, ICON_SIZE)),
        retry_at: Some(now + RETRY_INTERVAL),
        ..Default::default()
    };
    let mut pending = [request(None)];
    let app = pending[0].app.as_mut().unwrap();
    Arc::get_mut(app).unwrap().name = None;
    let path = |_, _: &str| Some(vec![1]);
    assert!(!catalog.retry_due(now + REFRESH_INTERVAL));
    let retry = catalog.retry_due(now + RETRY_INTERVAL);
    resolve(&mut pending, &[], ICON_SIZE, retry, path, info);
    let old = pending[0].app.clone().unwrap();
    assert_eq!(old.name.as_deref(), Some("Game"));
    resolve(&mut pending, &RUNNING, ICON_SIZE, true, path, info);
    assert!(Arc::ptr_eq(pending[0].app.as_ref().unwrap(), &old));

    for rows in [&RUNNING[..], &[]] {
        let mut items = pending.clone();
        let reject = |_, _: Option<&AppInfo>| panic!("unexpected resource read");
        resolve(&mut items, rows, ICON_SIZE, false, path, reject);
        resolve(&mut items, rows, ICON_SIZE, false, |_, _| None, reject);
        resolve(&mut items, rows, 36, false, path, |_, _| None);
        assert!(Arc::ptr_eq(items[0].app.as_ref().unwrap(), &old));
        resolve(&mut items, rows, 36, false, path, info);
        assert_eq!(updated(&items[0]).size, 36);
    }
}

impl AppCatalog {
    fn game_update(&mut self, indices: impl IntoIterator<Item = usize>) -> Vec<Request> {
        self.next = Some((Instant::now(), ICON_SIZE));
        let mut requests = self.entries.clone();
        for i in indices {
            requests[i].app = known(1);
        }
        requests
    }
}

impl AppWindow {
    pub fn supply_app_names(&mut self, indices: impl IntoIterator<Item = usize>) {
        let apps = &mut self.target_list.apps;
        let update = apps.game_update(indices);
        assert!(apps.apply(update));
        self.display_target_apps();
    }
}

#[test]
fn replacing_a_registration_discards_pending_results_even_at_the_same_index() {
    let mut catalog = AppCatalog::default();
    let old = crate::fixtures::config(&["game.exe"]);
    let new = crate::fixtures::config(&["other.exe"]);
    catalog.sync_targets(&[], &old.targets);
    let pending = catalog.game_update([0]);
    catalog.sync_targets(&old.targets, &new.targets);
    assert!(!catalog.apply(pending));
    assert!(catalog.get(0).is_none());
    let update = catalog.game_update([0]);
    assert!(catalog.apply(update));
    assert!(!catalog.apply(catalog.entries.clone()));
    let inserted = crate::fixtures::config(&["a.exe", "other.exe"]);
    catalog.sync_targets(&new.targets, &inserted.targets);
    assert!(catalog.get(0).is_none());
    assert_eq!(catalog.get(1).unwrap().source.path, [1]);
}

#[test]
fn app_details_follow_the_registration_through_edits_and_reordering() {
    use super::super::tests::TestList;
    use super::super::{TARGET_NAMED_ROW_HEIGHT, TARGET_PLAIN_ROW_HEIGHT, selection};

    let config = crate::fixtures::config(&["game.exe", "player.exe"]);
    let fixture = TestList::hidden(config, [510, 88]);
    let mut app = fixture.state.app.borrow_mut();
    let items = NativeItems::List(fixture.list);
    let label = |i| String::from_utf16(&items.label(i)).unwrap();
    let height = |row| rect_size(fixture.rect(row)).1;
    app.target_list.select(("player.exe", None));
    for note in ["memo", ""] {
        assert!(app.config.set_target_note_at(0, note));
        app.rebuild_target_list();
        assert_eq!(height(0), px(TARGET_PLAIN_ROW_HEIGHT));
    }
    app.supply_app_names([0]);
    assert_eq!(height(0), px(TARGET_NAMED_ROW_HEIGHT));
    assert_eq!(label(0), "game.exe - Game");
    assert!(selection::selected(fixture.list, 1));
    assert_eq!(
        fixture.rect(1).bottom,
        win32::client_rect(fixture.list).unwrap().bottom
    );
    // 아이콘 크기만 바뀔 때 행을 새로 만들지 않는지 확인하려고 행에 값을 남겨 둠
    let mut resized = app.target_list.apps.game_update([0]);
    Arc::get_mut(resized[0].app.as_mut().unwrap())
        .unwrap()
        .source
        .size = 36;
    fixture.send(LB_SETITEMDATA, 0, 17);
    let anchor = selection::anchor(fixture.list);
    let before = fixture.rect(1);
    assert!(app.target_list.apps.apply(resized));
    app.display_target_apps();
    assert_eq!(fixture.send(LB_GETITEMDATA, 0, 0).0, 17);
    assert_eq!(
        app.target_list.rows[0].app.as_ref().unwrap().source.size,
        36
    );
    assert_eq!(fixture.rect(1), before);
    assert_eq!(selection::anchor(fixture.list), anchor);
    assert!(selection::selected(fixture.list, 1));

    app.target_list.select(("game.exe", None));
    assert!(app.config.set_target_note_at(0, "게임"));
    app.config.move_target_row(0, 1).unwrap();
    app.rebuild_target_list();
    assert!(selection::selected(fixture.list, 1));
    assert_eq!(label(0), "player.exe");
    assert_eq!(label(1), "game.exe - Game - 게임");

    // 목록에 추가하지 못한 행은 앱 정보를 갱신할 때 다시 추가
    fixture.send(LB_DELETESTRING, 1, 0);
    app.target_list.rows.pop();
    app.supply_app_names([0]);
    assert_eq!(label(1), "game.exe - Game - 게임");
    app.config.remove_target_at(0);
    app.rebuild_target_list();
    assert!(app.target_list.apps.get(0).is_none());
    assert_eq!(label(0), "player.exe");
}
