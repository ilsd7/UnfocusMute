use super::*;
use crate::{
    i18n::Language,
    windows_app::ui::{
        process_choice::ProcessRows,
        theme::{UI_FONT_POINTS, UiFont, px},
        win32::SelectedGdiObject,
    },
};

fn render_row(font: HGDIOBJ, rect: RECT, label: &str, count: Option<usize>) -> Vec<u32> {
    let ink = COLORREF(0xffffff);
    let bg = COLORREF(0);
    let mut surface = MemoryBitmap::new(HDC::default(), rect.right, rect.bottom).unwrap();
    surface.pixels().fill(0);
    let mut text: Vec<_> = label.encode_utf16().collect();
    if let Some(count) = count {
        let d = DRAWITEMSTRUCT {
            hDC: surface.dc(),
            itemData: count,
            ..Default::default()
        };
        draw(&d, rect, (ink, bg), None, || (font, text)).unwrap();
    } else {
        TextPainter::new(surface.dc(), font).wide(&mut text, rect, ink, ELLIPSIZED_LINE, None);
    }
    surface.pixels().to_vec()
}

#[test]
fn visible_rows_reuse_their_bitmap_until_its_render_inputs_change() {
    let bitmap = MemoryBitmap::for_test(240, 40);
    let font = UiFont::new(UI_FONT_POINTS);
    let images = RowImages::default();
    let reads = Cell::new(0);
    let colors = (COLORREF(0xffffff), COLORREF(0));
    let bounds = edges(0, 0, 240, 32);
    let paint = |row, count, rect, colors| {
        let item = DRAWITEMSTRUCT {
            hDC: bitmap.dc(),
            itemID: row,
            itemData: count,
            ..Default::default()
        };
        draw(&item, rect, colors, Some(&images), || {
            reads.set(reads.get() + 1);
            (
                font.handle(),
                "game.exe (processes)".encode_utf16().collect(),
            )
        })
        .unwrap();
    };

    for _ in 0..2 {
        for row in 0..MAX_POPUP_ROWS as u32 {
            paint(row, 2, bounds, colors);
        }
        assert_eq!(reads.get(), MAX_POPUP_ROWS);
    }
    let cached_image = || {
        let entry = images.0[0].take().unwrap();
        let signature = (entry.0.size, entry.1.dc());
        images.0[0].set(Some(entry));
        signature
    };
    let moved = edges(0, 4, 240, 36);
    paint(0, 2, moved, colors);
    assert_eq!(reads.get(), MAX_POPUP_ROWS);
    let narrow = edges(0, 4, 160, 36);
    let taller = edges(0, 4, 160, 40);
    for (count, rect, colors) in [
        (3, moved, colors),
        (3, narrow, colors),
        (3, taller, colors),
        (3, taller, (COLORREF(0xaaaaaa), colors.1)),
        (3, taller, (COLORREF(0xaaaaaa), COLORREF(0x111111))),
    ] {
        let previous = reads.get();
        let before = cached_image();
        paint(0, count, rect, colors);
        if rect_size(rect) == before.0 {
            assert_eq!(cached_image(), before);
        }
        paint(0, count, rect, colors);
        assert_eq!(reads.get(), previous + 1);
    }
    paint(0, 2, bounds, colors);
    let previous = reads.get();
    let before = cached_image();
    paint(MAX_POPUP_ROWS as u32, 2, bounds, colors);
    paint(0, 2, bounds, colors);
    assert_eq!(cached_image(), before);
    assert_eq!(reads.get(), previous + 2);
}

#[test]
fn filenames_and_compact_counts_share_a_baseline_in_every_language() {
    let font = UiFont::new(UI_FONT_POINTS + 1);
    let rect = edges(0, 0, px(270), px(32));
    let width = rect.right as usize;
    let render = |label: &str, count| render_row(font.handle(), rect, label, count);
    let visible = crate::windows_app::ui::drawing::visible_ink(COLORREF(0xffffff), COLORREF(0));
    let end = |label: &str| {
        let pixels = render(label, None);
        (0..width)
            .rfind(|&x| pixels.chunks_exact(width).any(|row| visible(row[x])))
            .map_or(0, |x| x + 1)
    };
    let ink_bounds = |pixels: &[u32], cols: Range<usize>| {
        let mut rows = pixels
            .chunks_exact(width)
            .enumerate()
            .filter(|(_, row)| row[cols.clone()].iter().any(|&p| visible(p)))
            .map(|(y, _)| y as i32);
        let top = rows.next().unwrap();
        (top, rows.next_back().unwrap_or(top))
    };
    for (name, before, body) in [
        ("cmd.exe", "", "c"),
        ("blender-mcp.exe", "bl", "ble"),
        ("gpg.exe", "", "g"),
        ("PLAYER.exe", "", "P"),
        ("123456.exe", "", "1"),
    ] {
        let singleton = render(name, Some(0));
        let name_end = end(name);
        let open_end = end(&format!("{name} ("));
        let digits_end = end(&format!("{name} (26"));
        let letter = end(before)..end(body);
        let digits = open_end..digits_end;
        let native = render(&format!("{name} (26)"), None);
        let native_bottom_delta =
            ink_bounds(&native, letter.clone()).1 - ink_bounds(&native, digits.clone()).1;
        let mut first = None;
        for language in Language::ALL {
            let choices = ProcessRows::names([(name, 26)], language.strings().process_count());
            let choice = choices.choice(0);
            let pixels = render(choice.label, choice.grouped_count());
            assert_eq!(
                &pixels,
                first.get_or_insert_with(|| pixels.clone()),
                "{language:?}"
            );
            assert!(
                pixels
                    .chunks_exact(width)
                    .zip(singleton.chunks_exact(width))
                    .all(|(row, reference)| row[..name_end] == reference[..name_end])
            );
            let filename_bottom = ink_bounds(&pixels, letter.clone()).1;
            let numbers = ink_bounds(&pixels, digits.clone());
            assert_eq!(
                filename_bottom - numbers.1,
                native_bottom_delta,
                "{name} {language:?}"
            );
            let open = ink_bounds(&pixels, name_end..open_end);
            let close = ink_bounds(&pixels, digits_end..width);
            assert_eq!(open, close, "{name} {language:?}");
            assert!(open.0 <= numbers.0 && open.1 >= numbers.1);
            for (top, bottom) in [open, numbers] {
                assert!(
                    (top + bottom - (rect.bottom - 1)).abs() <= 1,
                    "{name} {language:?}"
                );
            }
        }
    }
}

#[test]
fn long_filenames_keep_the_pid_visible() {
    let font = UiFont::new(UI_FONT_POINTS + 1);
    let bounds = edges(0, 0, px(240), px(32));
    let name = "AdventureGameLauncher-WindowsClient-Win64-Shipping.exe";
    let rows = ProcessRows::pids([(name, 3408), (name, 3409)]);
    let render = |row| render_row(font.handle(), bounds, rows.choice(row).label, Some(0));
    assert!(render(0) != render(1));
}

#[test]
fn a_long_filename_and_its_ellipsis_stay_on_the_same_baseline() {
    use windows::Win32::{Foundation::SIZE, Graphics::Gdi::GetTextExtentPoint32W};

    let name = "AdventureGameLauncher-WindowsClient-Win64-Shipping.exe";
    let choices = ProcessRows::names([(name, 26)], Language::En.strings().process_count());
    let choice = choices.choice(0);
    let font = UiFont::new(UI_FONT_POINTS + 1);
    let surface = MemoryBitmap::new(HDC::default(), 1, 1).unwrap();
    let _font = SelectedGdiObject::select(surface.dc(), font.handle());
    for suffix in ["...", " ..."] {
        let expected = format!("{name}{suffix}");
        let text: Vec<_> = expected.encode_utf16().collect();
        let mut size = SIZE::default();
        assert!(unsafe { GetTextExtentPoint32W(surface.dc(), &text, &mut size) }.as_bool());
        let rect = edges(0, 0, size.cx, px(32));
        let grouped = render_row(font.handle(), rect, choice.label, choice.grouped_count());
        assert!(
            grouped == render_row(font.handle(), rect, &expected, Some(0)),
            "{suffix}"
        );
    }
}
