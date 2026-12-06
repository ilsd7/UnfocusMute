use super::super::theme::mix_colors;
use std::time::Instant;
use windows::Win32::Foundation::COLORREF;

const DURATION_MS: u32 = 120;

#[derive(Clone, Copy)]
pub(super) struct CueFade {
    start: Instant,
    from: u32,
    to: u32,
}

impl CueFade {
    pub(super) fn start(previous: Option<Self>, focused: bool) -> Self {
        let now = Instant::now();
        let to = if focused { DURATION_MS } else { 0 };
        Self {
            start: now,
            from: previous.map_or(DURATION_MS - to, |fade| fade.level(now)),
            to,
        }
    }

    fn level(self, now: Instant) -> u32 {
        let elapsed = (now - self.start).as_millis().min(DURATION_MS.into()) as u32;
        self.to
            .clamp(self.from.saturating_sub(elapsed), self.from + elapsed)
    }

    pub(super) fn finished(self) -> bool {
        self.level(Instant::now()) == self.to
    }

    pub(super) fn color(self, idle: COLORREF, focused: COLORREF) -> COLORREF {
        mix_colors(idle, focused, self.level(Instant::now()), DURATION_MS)
    }
}
