use super::results::PopupLayout;
use crate::windows_app::ui::{geometry::edges, win32::set_region};
use std::cell::Cell;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{CreateRectRgn, SetWindowRgn};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

const DURATION: Duration = Duration::from_millis(150);

#[derive(Default)]
pub(super) struct Reveal(Cell<Option<(Instant, PopupLayout)>>);

impl Reveal {
    pub(super) const TIMER: usize = 0x554D_0001;

    pub(super) fn start(&self, hwnd: HWND, layout: PopupLayout) {
        self.0.set(Some((Instant::now(), layout)));
        if unsafe { SetTimer(Some(hwnd), Self::TIMER, 15, None) } == 0
            || !apply_frame(hwnd, layout, Duration::ZERO, false)
        {
            self.finish(hwnd, false);
        }
    }

    pub(super) fn tick(&self, hwnd: HWND) {
        if let Some((start, layout)) = self.0.get()
            && !apply_frame(hwnd, layout, start.elapsed(), true)
        {
            self.finish(hwnd, true);
        }
    }

    pub(super) fn finish(&self, hwnd: HWND, redraw: bool) {
        if self.0.take().is_some() {
            unsafe {
                let _ = KillTimer(Some(hwnd), Self::TIMER);
                SetWindowRgn(hwnd, None, redraw);
            }
        }
    }
}

fn frame(layout: PopupLayout, elapsed: Duration) -> Option<RECT> {
    let remaining = 1.0 - (elapsed.as_secs_f32() / DURATION.as_secs_f32()).min(1.0);
    let bounds = layout.bounds;
    let height = bounds.bottom - bounds.top;
    let hidden = ((height - 1) as f32 * remaining.powi(3)).round() as i32;
    if hidden == 0 {
        return None;
    }
    let top = if layout.opens_upward { hidden } else { 0 };
    Some(edges(
        0,
        top,
        bounds.right - bounds.left,
        top + height - hidden,
    ))
}

fn apply_frame(hwnd: HWND, layout: PopupLayout, elapsed: Duration, redraw: bool) -> bool {
    frame(layout, elapsed).is_some_and(|r| {
        let region = unsafe { CreateRectRgn(r.left, r.top, r.right, r.bottom) };
        set_region(hwnd, region, redraw)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_opening_directions_reveal_rows_from_the_field() {
        for opens_upward in [false, true] {
            let layout = PopupLayout {
                bounds: edges(20, 20, 180, 120),
                opens_upward,
            };
            let mut last = 0;
            for ms in [0, 15, 45, 90] {
                let r = frame(layout, Duration::from_millis(ms)).unwrap();
                assert_eq!(
                    if opens_upward { r.bottom } else { r.top },
                    if opens_upward { 100 } else { 0 }
                );
                let height = r.bottom - r.top;
                assert!(height > last);
                if ms == 0 {
                    assert_eq!(height, 1);
                }
                last = height;
            }
            assert!(frame(layout, DURATION).is_none());
        }
    }
}
