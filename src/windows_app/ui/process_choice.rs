mod rows;
pub(super) use rows::ProcessRows;

use crate::config::{lowercase_if_needed, unquote_process_name};
use std::borrow::Cow;
use windows::Win32::Foundation::S_FALSE;
use windows::Win32::Globalization::{
    C1_DIGIT, CT_CTYPE1, FoldStringW, GetStringTypeW, MAP_FOLDDIGITS, SIC_COMPLEX, ScriptIsComplex,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct ProcessChoice<'a> {
    pub(super) name: &'a str,
    pub(super) label: &'a str,
    searchable: &'a str,
    pub(super) pid: Option<u32>,
    count: usize,
}

impl<'a> ProcessChoice<'a> {
    pub(super) fn identity(self) -> (&'a str, Option<u32>) {
        (self.name, self.pid)
    }

    pub(super) fn edit_text(self) -> &'a str {
        if self.pid.is_some() {
            self.label
        } else {
            self.name
        }
    }

    pub(super) fn grouped_count(self) -> Option<usize> {
        (self.count > 1).then_some(self.count)
    }

    pub(super) fn matches_search(self, terms: &[SearchTerm<'_>]) -> bool {
        terms.iter().all(|term| match term {
            SearchTerm::Text(text) => self.searchable.contains(text.as_ref()),
            SearchTerm::Count(literal, count) => {
                self.count == *count || self.searchable.contains(literal)
            }
            SearchTerm::Pid(pid) => pid.matches(self),
            SearchTerm::ExactPid(pid) => pid.is_some() && self.pid == *pid,
        })
    }
}
pub(super) fn compact_group_label(text: &mut Vec<u16>, count: usize) -> Option<usize> {
    const OPEN: u16 = b'(' as u16;
    const CLOSE: u16 = b')' as u16;
    if count <= 1 || text.last() != Some(&CLOSE) {
        return None;
    }
    // 파일명에 짝이 없는 괄호가 있어도 개수 표기만 바꾸도록 뒤에서부터 괄호 짝을 찾음
    let mut depth = 0usize;
    let open = text.iter().rposition(|&unit| {
        match unit {
            CLOSE => depth += 1,
            OPEN => depth -= 1,
            _ => {}
        }
        depth == 0
    })?;
    let name_len = open.checked_sub(1)?;
    if text[name_len] != u16::from(b' ') {
        return None;
    }
    text.truncate(open + 1);
    text.extend(itoa::Buffer::new().format(count).bytes().map(u16::from));
    text.push(CLOSE);
    Some(name_len)
}

pub(super) enum SearchTerm<'a> {
    Text(Cow<'a, str>),
    Count(&'a str, usize),
    Pid(PidQuery<'a>),
    ExactPid(Option<u32>),
}

pub(super) fn search_terms(query: &str, by_pid: bool) -> Vec<SearchTerm<'_>> {
    let query = unquote_process_name(query);
    // 목록에서 복사한 마지막 PID 표기만 분리해 파일명 안의 괄호와 공백을 보존
    if by_pid
        && let Some((name, suffix)) = query.strip_suffix(')').and_then(|s| s.rsplit_once('('))
        && let Some((label, digits)) = suffix.split_once(char::is_whitespace)
        && label.eq_ignore_ascii_case("pid")
        && let Some(pid) = PidQuery::parse(digits)
    {
        return vec![
            SearchTerm::Text(lowercase_if_needed(name.trim_end())),
            SearchTerm::ExactPid(pid.value),
        ];
    }
    let mut terms = Vec::new();
    for word in query.split_whitespace() {
        if !by_pid
            && let Some(digits) = word.strip_prefix('(').and_then(|s| s.strip_suffix(')'))
            && matches!(digits.as_bytes().first(), Some(b'1'..=b'9'))
            && let Ok(count) = digits.parse::<usize>()
            && count > 1
        {
            terms.push(SearchTerm::Count(word, count));
        } else if by_pid && let Some(pid) = PidQuery::parse(word) {
            if matches!(terms.last(), Some(SearchTerm::Text(label)) if matches!(label.as_ref(), "pid" | "(pid"))
            {
                terms.pop();
            }
            terms.push(SearchTerm::Pid(pid));
        } else {
            terms.push(SearchTerm::Text(lowercase_if_needed(word)));
        }
    }
    terms
}

pub(super) fn numeric_pid_input(query: &str) -> Option<&str> {
    let text = unquote_process_name(query).trim();
    // 범위를 벗어난 숫자도 PID 입력으로 취급. 파일명 검색으로 넘어가면 엉뚱한 앱이 등록될 수 있음
    let digits = text
        .strip_prefix(['+', '-', '−', '＋', '－'])
        .unwrap_or(text);
    (!digits.is_empty() && digits.chars().all(char::is_numeric)).then_some(text)
}

pub(super) struct PidQuery<'a> {
    literal: &'a str,
    digits: Cow<'a, str>,
    pub(super) value: Option<u32>,
}

impl<'a> PidQuery<'a> {
    pub(super) fn parse(query: &'a str) -> Option<Self> {
        let literal = numeric_pid_input(query)?;
        let digits = if literal.is_ascii() {
            Cow::Borrowed(literal)
        } else {
            super::win32::with_utf16(literal, None, &mut [0; 32], |wide| {
                let mut folded = vec![0; wide.len()];
                if unsafe { GetStringTypeW(CT_CTYPE1, wide, folded.as_mut_ptr()) }.is_err()
                    || folded.iter().any(|&kind| u32::from(kind) & C1_DIGIT == 0)
                {
                    return None;
                }
                let len = unsafe { FoldStringW(MAP_FOLDDIGITS, wide, Some(&mut folded)) };
                if len == 0 {
                    return None;
                }
                String::from_utf16(&folded[..len as usize]).ok()
            })
            .map_or(Cow::Borrowed(literal), Cow::Owned)
        };
        let value = digits
            .parse::<u32>()
            .ok()
            .filter(|&pid| pid != 0 && !digits.starts_with('+'));
        Some(Self {
            literal,
            digits,
            value,
        })
    }

    pub(super) fn matches(&self, choice: ProcessChoice<'_>) -> bool {
        choice.name.contains(self.literal)
            || choice.pid.is_some_and(|pid| {
                self.value == Some(pid)
                    || choice.label[choice.name.len()..].contains(self.digits.as_ref())
            })
    }
}

fn can_draw_suffix(name: &str) -> bool {
    if name.is_ascii() {
        return true;
    }
    // Uniscribe는 완성형 한글, 한자, 가나도 복합 문자로 보지만 이 글자들은 따로 그려도 괜찮음
    // 글자가 이어지거나 쓰기 방향이 바뀌는 이름은 자동 완성 뒷부분을 따로 그리면 모양이 깨짐
    super::win32::with_utf16(name, None, &mut [0; 256], |wide| {
        wide.split(|unit| {
            matches!(unit,
                0x3001..=0x3002 | 0x3005..=0x3007 | 0x3041..=0x3096 | 0x309d..=0x30ff |
                0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xac00..=0xd7a3
            )
        })
        .all(|run| {
            run.iter().all(|&unit| unit < 128)
                || unsafe { ScriptIsComplex(run, SIC_COMPLEX) } == S_FALSE
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Language;

    #[test]
    fn completion_only_extends_a_filename_prefix() {
        let names = [
            " gamepad.exe",
            "a-game.bin",
            "game.bin",
            "game.bin",
            "game.bin.exe",
            "한글.exe",
        ];
        let rows = ProcessRows::pids(names.map(|name| (name, 42)));
        let suffix = |query| rows.completion(query).unwrap_or("");
        assert_eq!(suffix("Game.b"), "in");
        assert_eq!(suffix(" ga"), "me.bin");
        assert_eq!(suffix("한"), "글.exe");
        for query in ["", " ", "game.bin", ".bin", "game 4242", "offline.bin"] {
            assert_eq!(suffix(query), "");
        }
        for (name, prefix, expected) in [
            ("café.exe", "caf", "é.exe"),
            ("東京.exe", "東", "京.exe"),
            ("caféゲーム.exe", "caféゲ", "ーム.exe"),
            ("한글.exe", "한", "글.exe"),
            ("किरण.exe", "क", ""),
            ("ملف.exe", "م", ""),
            ("cafe\u{301}.exe", "cafe", ""),
        ] {
            assert_eq!(
                ProcessRows::pids([(name, 42)])
                    .completion(prefix)
                    .unwrap_or(""),
                expected,
                "{name}"
            );
        }
        let mut rows = ProcessRows::pids([
            ("a-game.bin", 42),
            ("game.bin", 7),
            ("game.bin.exe", 42),
            ("y.exe", 7),
            ("z.exe", u32::MAX),
        ]);
        rows.filter("42", false);
        assert_eq!(rows.completion("game.bin"), Some(".exe"));
        assert_eq!(rows.completion("y"), None);
        assert_eq!(rows.completion("z"), Some(".exe"));
        rows.filter("game.bin", true);
        assert_eq!(rows.completion("game"), Some(".bin"));
        assert_eq!(rows.completion("game.bin"), None);
    }

    #[test]
    fn pid_choices_display_and_search_the_name_and_pid() {
        let choices = ProcessRows::pids([
            ("musicapp.exe", 4242),
            ("musicapp.exe", 14242),
            ("my (pid 101) music.exe", 4242),
        ]);
        let choice = choices.choice(0);

        for query in [
            "musicapp pid 4242",
            "(PID 4242)",
            "MusicApp ٤٢٤٢",
            "PID ४२४२",
            "pid ４２４２",
            choice.label,
        ] {
            assert!(choice.matches_search(&search_terms(query, true)), "{query}");
        }
        assert!(!choice.matches_search(&search_terms("ID musicapp", true)));
        assert!(
            !choices
                .choice(1)
                .matches_search(&search_terms(choice.label, true))
        );
        let named = choices.choice(2);
        assert!(named.matches_search(&search_terms(named.label, true)));
        assert_eq!(choice.label, "musicapp.exe (PID 4242)");
        assert_eq!(choice.edit_text(), choice.label);
        assert_eq!(choice.grouped_count(), None);
    }

    #[test]
    fn short_pid_search_words_filter_the_filename() {
        let choices =
            ProcessRows::pids([("portal.exe", 101), ("idle.exe", 202), ("chat.exe", 303)]);
        for (query, expected) in [
            ("p", "portal.exe"),
            ("i", "idle.exe"),
            ("d", "idle.exe"),
            ("ID", "idle.exe"),
            ("pid 101", "portal.exe"),
            ("Portal.EXE (PID 101)", "portal.exe"),
        ] {
            let terms = search_terms(query, true);
            let names: Vec<_> = choices
                .matching()
                .filter(|choice| choice.matches_search(&terms))
                .map(|choice| choice.name)
                .collect();
            assert_eq!(names, [expected], "{query}");
        }
    }

    #[test]
    fn grouped_choices_match_by_name_and_count() {
        let name = "🎵 chat ) 12 (beta(.exe";
        for template in Language::ALL
            .map(|language| language.strings().process_count())
            .into_iter()
            .chain(["Group 2 (Active ({count} Processes))", "{count} İŞLEM"])
        {
            let rows = ProcessRows::names([("a.exe", 2), (name, 3), ("z.exe", 1)], template);
            let choice = rows.choice(1);
            assert!(!choice.matches_search(&search_terms("z.exe", false)));
            assert_eq!(rows.choice(2).label, "z.exe");
            assert_eq!(template.matches("{count}").count(), 1);
            let count = template.replace("{count}", "3");
            assert_eq!(choice.label, format!("{name} ({count})"));
            assert_eq!(choice.edit_text(), name);
            let group_count = choice.grouped_count().unwrap();
            assert_eq!(group_count, 3);
            let mut shown: Vec<_> = choice.label.encode_utf16().collect();
            assert_eq!(
                compact_group_label(&mut shown, group_count),
                Some(name.encode_utf16().count())
            );
            assert_eq!(String::from_utf16(&shown).unwrap(), format!("{name} (3)"));
            assert!(choice.matches_search(&search_terms(&count, false)));
            assert!(choice.matches_search(&search_terms("CHAT 3", false)));
            assert!(choice.matches_search(&search_terms(&format!("{name} (3)"), false)));
            assert!(!choice.matches_search(&search_terms("(12)", false)));
            assert!(!choice.matches_search(&search_terms("(2)", false)));
            assert!(!choice.matches_search(&search_terms("(03)", false)));
        }
    }

    #[test]
    fn windows_filenames_match_mixed_case_queries_in_both_modes() {
        for (filename, query) in [
            ("Player.EXE", "pLaYeR"),
            ("ÄPP.EXE", "ÄpP"),
            ("ΟΣ.EXE", "ΟΣ"),
            ("Straẞe.EXE", "STRAẞE"),
            ("Straße.EXE", "STRAßE"),
            ("İSIM.EXE", "İsIm"),
        ] {
            let wide = crate::wide::to_wide(filename);
            let name = crate::config::normalize_supported_process_name_utf16(&wide).unwrap();
            let grouped =
                ProcessRows::names([(name.as_str(), 1)], Language::En.strings().process_count());
            let pids = ProcessRows::pids([(name.as_str(), 42)]);
            for mut rows in [grouped, pids] {
                rows.filter(query, false);
                assert_eq!(rows.len(), 1, "{query}");
                assert_eq!(rows.completion(query), Some(".exe"), "{query}");
            }
        }
    }

    #[test]
    fn search_words_keep_unchanged_text_and_strip_outer_quotes() {
        use SearchTerm::Text;
        assert!(matches!(
            search_terms("player 한글", false).as_slice(),
            [Text(Cow::Borrowed("player")), Text(Cow::Borrowed("한글"))]
        ));
        let choices =
            ProcessRows::names([("my game.exe", 1)], Language::En.strings().process_count());
        let choice = choices.choice(0);
        assert!(choice.matches_search(&search_terms(r#"  "My Game.EXE"  "#, false)));
    }
}
