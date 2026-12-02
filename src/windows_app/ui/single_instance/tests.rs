use super::*;

#[test]
fn window_class_uses_same_scope_as_mutex() {
    let names = InstanceNames::new(hash_path(Path::new(r"C:\게임\🎮")));

    assert_eq!(
        wide_to_string(&names.mutex),
        "Local\\UnfocusMute.SingleInstance.56146f3239b60b06"
    );
    assert_eq!(
        wide_to_string(&names.main_window),
        "UnfocusMuteWindow.56146f3239b60b06"
    );
    assert_eq!(
        wide_to_string(&names.first_run_window),
        "UnfocusMuteLanguagePrompt.56146f3239b60b06"
    );
}

#[test]
fn an_open_legacy_startup_mutex_keeps_a_second_instance_out() {
    let scope = fnv1a(format!("test-legacy-prompt-{}", std::process::id()).bytes());
    let names = InstanceNames::new(scope);
    let Startup::Ready(mut older) = acquire(&names).unwrap() else {
        panic!("expected first startup")
    };
    older.release_startup_lock();
    assert!(matches!(acquire(&names).unwrap(), Startup::InProgress));
    drop(older);
    assert!(matches!(acquire(&names).unwrap(), Startup::Ready(_)));
}

#[test]
fn an_abandoned_startup_mutex_allows_the_next_instance_to_start() {
    use std::os::windows::io::{FromRawHandle, OwnedHandle};

    let scope = fnv1a(format!("test-abandoned-startup-{}", std::process::id()).bytes());
    let names = InstanceNames::new(scope);
    let name = names.mutex.clone();
    let _mutex = std::thread::spawn(move || {
        let handle = unsafe { CreateMutexW(None, true, PCWSTR(name.as_ptr())) }.unwrap();
        unsafe { OwnedHandle::from_raw_handle(handle.0) }
    })
    .join()
    .unwrap();
    assert!(matches!(acquire(&names).unwrap(), Startup::Ready(_)));
}

#[test]
fn replacement_instance_always_starts_visible() {
    assert!(!should_hide_window(true, false, true, true));
    assert!(!should_hide_window(true, false, false, true));
    assert!(should_hide_window(false, false, false, true));
}

fn wide_to_string(value: &[u16]) -> String {
    assert_eq!(value.last(), Some(&0));
    String::from_utf16(&value[..value.len() - 1]).unwrap()
}
