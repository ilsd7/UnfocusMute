use super::StatusIssue;
use crate::i18n::{APP_TITLE, Strings, append_count};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(in super::super) struct StatusSnapshot {
    pub(in super::super) paused: bool,
    pub(in super::super) issue: Option<StatusIssue>,
    pub(in super::super) muted_count: usize,
}

#[derive(Default)]
pub(in super::super) struct StatusDisplay {
    pub(in super::super) last: Option<StatusSnapshot>,
    pub(in super::super) header: &'static str,
    pub(in super::super) tip: String,
}

impl StatusSnapshot {
    pub(in super::super) fn tray_title(self, strings: &Strings) -> &str {
        match (self.issue, self.paused) {
            (Some(_), _) => strings.status_issue(),
            (None, true) => strings.status_paused(),
            (None, false) => strings.status_running(),
        }
    }

    pub(in super::super) fn header_labels(
        self,
        strings: &'static Strings,
    ) -> (&'static str, Option<&'static str>) {
        match self.issue {
            Some(issue) => (
                pause_action(strings, self.paused),
                Some(issue.message(strings).summary),
            ),
            None => (self.tray_title(strings), None),
        }
    }

    pub(in super::super) fn write_tray_tip(self, strings: &'static Strings, output: &mut String) {
        output.clear();
        output.push_str(APP_TITLE);
        output.push_str(" - ");
        output.push_str(self.tray_title(strings));
        if let Some(issue) = self.issue {
            output.push_str(" | ");
            output.push_str(issue.message(strings).summary);
        } else if self.muted_count > 0 {
            output.push_str(" | ");
            append_count(
                output,
                strings.muted_count().split_once("{count}"),
                self.muted_count,
            );
        }
    }
}

pub(in super::super) fn pause_action(strings: &Strings, paused: bool) -> &str {
    if paused {
        strings.resume()
    } else {
        strings.pause()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Language;
    use std::fmt::Write;

    #[test]
    fn tray_labels_follow_mute_count_pause_and_errors_in_each_language() {
        let mut tip = String::new();
        for (language, label) in [
            (Language::En, "Muted: 2"),
            (Language::Ko, "2개 음소거 중"),
            (Language::Ja, "2件をミュート中"),
            (Language::ZhHans, "已静音：2"),
            (Language::Es, "2 en silencio"),
            (Language::Fr, "Son coupé\u{a0}: 2"),
            (Language::Pt, "2 sem som"),
            (Language::Hi, "म्यूट: 2"),
            (Language::Ar, "عناصر مكتومة: 2"),
        ] {
            let strings = language.strings();
            let mut check = |state: StatusSnapshot, title: &str, detail: Option<&str>| {
                assert_eq!(state.tray_title(strings), title);
                state.write_tray_tip(strings, &mut tip);
                let mut expected = format!("{APP_TITLE} - {title}");
                if let Some(detail) = detail {
                    write!(expected, " | {detail}").unwrap();
                }
                assert_eq!(tip, expected);
            };
            let running = |muted_count| StatusSnapshot {
                muted_count,
                ..Default::default()
            };
            let one = label.replace('2', "1");
            for (muted_count, detail) in [
                (0, None),
                (2, Some(label)),
                (1, Some(one.as_str())),
                (0, None),
            ] {
                check(running(muted_count), strings.status_running(), detail);
            }
            let paused = StatusSnapshot {
                paused: true,
                ..running(0)
            };
            check(paused, strings.status_paused(), None);
            for paused in [true, false] {
                let failed = StatusSnapshot {
                    paused,
                    muted_count: 2,
                    issue: Some(StatusIssue::AudioUnavailable),
                };
                check(
                    failed,
                    strings.status_issue(),
                    Some(strings.audio_unavailable()),
                );
            }
        }
    }
}
