use super::super::tests::TEST_BOUNDS;
use super::*;
use win32::accessible;

use windows::Win32::UI::Shell::SetWindowSubclass;

#[test]
fn result_images_are_released_on_list_changes_hide_and_destruction() {
    use crate::windows_app::ui::theme::{UI_FONT_POINTS, UiFont};
    let (parent, picker) = SearchPicker::message_only();
    let list = &picker.results;
    let hold_images = || {
        let images = Rc::<RowImages>::default();
        let previous = Rc::downgrade(&images);
        list.images.replace(Some(images));
        previous
    };
    let font = UiFont::new(UI_FONT_POINTS);
    let original = hold_images();
    list.items().reset();
    assert!(original.upgrade().is_none());
    let original = hold_images();
    win32::set_font(list.hwnd, font.handle(), false);
    assert!(original.upgrade().is_none());
    let original = hold_images();
    unsafe { win32::send(list.hwnd, WM_SHOWWINDOW, 0, 0) };
    assert!(original.upgrade().is_none());
    assert!(crate::windows_app::ui::search_picker::row_images(list.hwnd).is_none());
    let original = hold_images();
    drop(parent);
    assert!(original.upgrade().is_none());
}

#[test]
fn erasing_a_list_preserves_its_rows_and_clears_vacated_space() {
    use crate::windows_app::ui::memory_bitmap::MemoryBitmap;
    use windows::Win32::Graphics::Gdi::HDC;
    use windows::Win32::UI::WindowsAndMessaging::LB_SETITEMHEIGHT;

    let (_parent, picker) = SearchPicker::message_only();
    let list = picker.results.hwnd;
    let items = picker.results.items();
    let rect = win32::client_rect(list).unwrap();
    let mut image = MemoryBitmap::new(HDC::default(), rect.right, rect.bottom).unwrap();
    let marker = 0xff123456;
    image.pixels().fill(marker);
    assert_eq!(unsafe { win32::send(list, LB_SETITEMHEIGHT, 0, 12) }.0, 0);
    items.add("one.exe").unwrap();
    let first = win32::list_item_rect(list, 0).unwrap();
    assert!((1..rect.bottom).contains(&first.bottom));
    assert!(popup_list::erase_list_background(list, image.dc()));
    assert_eq!(image.pixels()[0], marker);
    assert_ne!(image.pixels()[(first.bottom * rect.right) as usize], marker);
    items.reset();
    assert!(popup_list::erase_list_background(list, image.dc()));
    assert_ne!(image.pixels()[0], marker);
}

#[test]
fn failed_insertion_keeps_native_rows_aligned_with_the_choices() {
    use crate::windows_app::ui::process_choice::ProcessRows;
    use windows::Win32::UI::WindowsAndMessaging::{LB_ADDSTRING, LB_ERRSPACE};

    unsafe extern "system" fn reject_b(
        hwnd: HWND,
        message: u32,
        wp: WPARAM,
        lp: LPARAM,
        _: usize,
        _: usize,
    ) -> LRESULT {
        if matches!(message, LB_ADDSTRING | LB_INSERTSTRING)
            && unsafe { *(lp.0 as *const u16) } == u16::from(b'b')
        {
            return LRESULT(LB_ERRSPACE as isize);
        }
        unsafe { DefSubclassProc(hwnd, message, wp, lp) }
    }

    let (_parent, picker) = SearchPicker::message_only();
    assert!(unsafe { SetWindowSubclass(picker.results.hwnd, Some(reject_b), 1, 0) }.as_bool());
    let choices = ProcessRows::pids(["a.exe", "b.exe", "c.exe"].map(|name| (name, 10)));
    let initial = ProcessRows::pids([("a.exe", 10), ("c.exe", 10)]);
    let items = picker.results.items();
    for change in [
        RowChange::default(),
        choices.changed_from(&initial).unwrap(),
    ] {
        picker.replace_results(&initial, RowChange::default(), Some(1));
        picker.replace_results(&choices, change, None);
        assert_eq!(items.count(), 1);
        assert_eq!(first_label(items), choices.choice(0).label);
        assert_eq!(items.selected(), None);
    }
}

#[test]
fn changing_rows_preserves_labels_counts_and_requested_selection() {
    let (_window, picker) = SearchPicker::message_only();
    let items = picker.results.items();
    let base = [("a.exe", 1), ("b.exe", 3), ("c.exe", 1), ("d.exe", 1)];
    let choices = |indices: &[usize]| {
        ProcessRows::names(indices.iter().map(|&i| base[i]), "{count} processes")
    };
    let mut previous = choices(&[]);
    for (indices, selected) in [
        (&[0, 1, 2, 3][..], Some(3)),
        (&[0, 1, 2], None),
        (&[0, 1, 2, 3], Some(1)),
        (&[0, 2, 3], None),
        (&[0, 1, 2, 3], Some(3)),
        (&[1, 2, 3], None),
        (&[0, 1, 2, 3], None),
        (&[0, 1], None),
        (&[], None),
    ] {
        let next = choices(indices);
        let change = next.changed_from(&previous).unwrap();
        picker.replace_results(&next, change, selected);
        assert_eq!(items.count(), indices.len());
        if selected.is_none() && !indices.is_empty() {
            assert_eq!(
                unsafe { win32::send(picker.results.hwnd, LB_GETTOPINDEX, 0, 0) }.0,
                0
            );
        }
        assert_eq!(items.selected(), selected);
        for (i, row) in next.matching().enumerate() {
            assert_eq!(String::from_utf16(&items.label(i)).unwrap(), row.label);
            let data = unsafe { win32::send(picker.results.hwnd, LB_GETITEMDATA, i, 0) };
            assert_eq!(data.0 as usize, row.grouped_count().unwrap_or_default());
        }
        previous = next;
    }
}

fn first_label(list: win32::NativeItems) -> String {
    String::from_utf16(&list.label(0)).unwrap()
}

#[test]
fn message_only_accessible_names_follow_language_and_keep_edit_value() {
    use crate::i18n::Language;
    use crate::windows_app::com::ComApartment;
    use crate::windows_app::ui::{
        AppWindow, ProcessListSource,
        choice_combo::{ChoiceCombo, Surface},
        constants::SS_OWNERDRAW_STYLE,
    };
    use windows::Win32::System::Variant::VARIANT;
    use windows::Win32::UI::WindowsAndMessaging::{
        CBS_DROPDOWNLIST, CBS_HASSTRINGS, CBS_OWNERDRAWFIXED, CHILDID_SELF, IsWindowVisible,
        WS_TABSTOP,
    };

    struct Names([HWND; 4]);
    impl Drop for Names {
        fn drop(&mut self) {
            self.0.into_iter().for_each(win32::clear_accessible_text);
        }
    }

    let _com = ComApartment::sta().unwrap();
    let (parent, picker) = SearchPicker::message_only();
    let child = |class, style| parent.child(class, style, TEST_BOUNDS);
    let targets = child(win32::LIST, WINDOW_STYLE(0));
    let frame = child(win32::LABEL, SS_OWNERDRAW_STYLE);
    let scope = child(
        win32::COMBO,
        WS_TABSTOP | WINDOW_STYLE((CBS_DROPDOWNLIST | CBS_HASSTRINGS | CBS_OWNERDRAWFIXED) as u32),
    );
    assert!(win32::place_control_on_top(frame));
    let mut app = AppWindow::for_test(Default::default(), None);
    app.search.scope = Some(ChoiceCombo::from_controls(
        frame,
        scope,
        Surface::Toolbar,
        0,
    ));
    app.controls.target_list = targets;
    app.controls.target_empty_title = child(win32::LABEL, WINDOW_STYLE(0));
    app.controls.pid_help = child(win32::BUTTON, WINDOW_STYLE(0));
    app.controls.settings_button = child(win32::BUTTON, WINDOW_STYLE(0));
    app.controls.add_selected_button = child(win32::BUTTON, WINDOW_STYLE(0));
    let me = VARIANT::from(CHILDID_SELF as i32);
    let name = |hwnd| {
        unsafe { accessible(hwnd).get_accName(&me) }
            .unwrap()
            .to_string()
    };
    let named_controls = [picker.toggle, picker.results.hwnd, targets, scope];
    let _names = Names([picker.edit(), picker.results.hwnd, targets, scope]);
    assert!(
        std::iter::once(picker.edit())
            .chain(named_controls)
            .all(|hwnd| !unsafe { IsWindowVisible(hwnd) }.as_bool())
    );
    let lists = [picker.results.items(), win32::NativeItems::List(targets)];
    let text = "demo.exe";
    win32::set_text(picker.edit(), text);
    for list in lists {
        assert_eq!(list.add(text), Some(0));
    }
    let edit = picker.edit();
    app.search.picker = Some(picker);
    for language in Language::ALL {
        let strings = language.strings();
        app.config.language = language;
        app.strings = strings;
        for (source, expected_scope) in [
            (
                ProcessListSource::AudioSessions,
                strings.show_audio_sessions(),
            ),
            (
                ProcessListSource::AllProcesses,
                strings.show_all_processes(),
            ),
        ] {
            app.search.source = source;
            for (by_pid, cue) in [
                (false, strings.process_search_placeholder()),
                (true, strings.pid_search_placeholder()),
            ] {
                app.search.by_pid = by_pid;
                app.localize_controls();
                assert_eq!(name(edit), cue);
                let selected = unsafe { accessible(scope).get_accValue(&me) }.unwrap();
                assert_eq!(selected.to_string(), expected_scope);
            }
        }
        assert_eq!(
            named_controls.map(name),
            [
                strings.toggle_search_results(),
                strings.search_results(),
                strings.registered_apps(),
                strings.search_scope(),
            ]
        );
        app.search.picker.as_ref().unwrap().assert_edit_text(text);
        for list in lists {
            assert_eq!(first_label(list), text);
        }
    }
}

#[test]
fn a_language_change_updates_the_count_but_keeps_the_confirmed_filename() {
    use crate::{
        i18n::Language,
        windows_app::ui::{
            process_choice::ProcessRows,
            theme::{UI_FONT_POINTS, UiFont},
        },
    };
    use windows::Win32::UI::WindowsAndMessaging::{LB_GETITEMDATA, WM_GETFONT};

    let default = UiFont::new(UI_FONT_POINTS + 1);
    let (_parent, picker) = SearchPicker::message_only();
    let list = picker.results.hwnd;
    let name = "brave.exe";
    let initial = ProcessRows::names([(name, 26)], Language::En.strings().process_count());
    picker.set_fonts(default.handle(), default.handle(), false);
    picker.show_matches("", false, &initial, Some(Default::default()), None, true);
    picker.commit_text(0, initial.choice(0).edit_text());
    for lang in Language::ALL {
        let choices = ProcessRows::names([(name, 26)], lang.strings().process_count());
        picker.show_matches(
            name,
            false,
            &choices,
            Some(Default::default()),
            Some(&initial),
            true,
        );
        let font = unsafe { win32::send(list, WM_GETFONT, 0, 0) };
        assert_eq!(font.0, default.handle().0 as isize);
        assert_eq!(first_label(picker.results.items()), choices.choice(0).label);
        assert_eq!(unsafe { win32::send(list, LB_GETITEMDATA, 0, 0) }.0, 26);
        picker.assert_edit_text(name);
    }
}

#[test]
fn popup_height_and_direction_follow_the_work_area() {
    let full_height = 24 * 12 + px(2);
    for (frame, area, row_height, expected) in [
        (
            edges(100, 100, 400, 132),
            edges(0, 0, 800, 600),
            24,
            (edges(100, 132, 400, 132 + full_height), false),
        ),
        (
            edges(100, 500, 400, 532),
            edges(0, 0, 800, 600),
            24,
            (edges(100, 500 - full_height, 400, 500), true),
        ),
        (
            edges(750, 250, 950, 282),
            edges(0, 0, 800, 400),
            40,
            (edges(600, 0, 800, 250), true),
        ),
    ] {
        let layout = popup_layout(frame, area, row_height, 12).expect("popup layout");
        assert_eq!((layout.bounds, layout.opens_upward), expected);
    }
}
