#![cfg_attr(not(windows), allow(dead_code))]

use serde::{Deserialize, Serialize};
use std::{borrow::Cow, sync::OnceLock};

pub const APP_TITLE: &str = "UnfocusMute";

#[cfg(windows)]
pub(crate) fn append_count(output: &mut String, template: Option<(&str, &str)>, count: usize) {
    let (before, after) = template.expect("built-in count template");
    output.push_str(before);
    output.push_str(itoa::Buffer::new().format(count));
    output.push_str(after);
}

// 빌드할 때 크기가 줄어드는 경우만 압축하므로 길이가 같으면 원문
fn catalog_text(packed: &'static [u8]) -> Cow<'static, str> {
    let (size, bytes) = packed.split_first_chunk::<2>().expect("catalog header");
    let size = usize::from(u16::from_le_bytes(*size));
    #[cfg(windows)]
    if bytes.len() != size {
        use windows::Win32::Storage::Compression::*;
        use windows::core::Owned;

        let mut handle = DECOMPRESSOR_HANDLE::default();
        let algorithm = COMPRESS_ALGORITHM(COMPRESS_ALGORITHM_MSZIP.0 | COMPRESS_RAW);
        let mut text = vec![0; size];
        let mut written = 0;
        unsafe {
            CreateDecompressor(algorithm, None, &mut handle).expect("create MSZIP decoder");
            let decoder = Owned::new(handle);
            Decompress(
                *decoder,
                Some(bytes.as_ptr().cast()),
                bytes.len(),
                Some(text.as_mut_ptr().cast()),
                text.len(),
                Some(&mut written),
            )
            .expect("decode embedded catalog");
        }
        assert_eq!(written, size);
        return String::from_utf8(text).expect("UTF-8 catalog").into();
    }
    assert_eq!(bytes.len(), size);
    std::str::from_utf8(bytes).expect("UTF-8 catalog").into()
}

macro_rules! source_translation {
    ($($field:ident: $text:literal,)+) => {
        #[allow(non_camel_case_types)]
        #[repr(usize)]
        enum Message { $($field,)+ Count }

        pub struct Strings {
            text: Cow<'static, str>,
            starts: [u16; Message::Count as usize + 1],
            sources: OnceLock<[&'static str; 2]>,
        }

        impl Strings {
            fn from_catalog(bytes: &'static [u8]) -> Self {
                let text = catalog_text(bytes);
                // 빌드 시 언어별 카탈로그 크기를 u16 범위로 확인
                let ends = text.match_indices('\0').map(|(i, _)| (i + 1) as u16);
                let mut boundaries = std::iter::once(0).chain(ends);
                let starts = std::array::from_fn(|_| boundaries.next().expect("catalog field"));
                Self { text, starts, sources: OnceLock::new() }
            }

            #[inline(never)]
            fn get(&self, key: Message) -> &str {
                let i = key as usize;
                &self.text[self.starts[i] as usize..self.starts[i + 1] as usize - 1]
            }

            $(pub fn $field(&self) -> &str { self.get(Message::$field) })+

            #[cfg(test)]
            fn messages(&self) -> [&str; Message::Count as usize] {
                [$(self.$field(),)+]
            }
        }
    };
}

macro_rules! languages {
    ($($(#[$attr:meta])* $variant:ident => ($code:literal, $name:literal),)+) => {
        #[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
        pub enum Language { $($(#[$attr])* #[serde(rename = $code)] $variant,)+ }

        impl Language {
            pub const ALL: [Self; 9] = [$(Self::$variant,)+];
            pub(crate) const NATIVE_NAMES: [&'static str; Self::ALL.len()] = [$($name,)+];

            pub(crate) fn from_code(code: &str) -> Option<Self> {
                match code { $($code => Some(Self::$variant),)+ _ => None }
            }

            pub(crate) const fn list_index(self) -> usize { self as usize }

            pub fn strings(self) -> &'static Strings {
                static TABLES: [OnceLock<Box<Strings>>; Language::ALL.len()] =
                    [const { OnceLock::new() }; Language::ALL.len()];
                const PACKED: &[&[u8]] = &[
                    $(include_bytes!(concat!(env!("OUT_DIR"), "/", $code, ".catalog")),)+
                ];
                let i = self.list_index();
                TABLES[i].get_or_init(|| Box::new(Strings::from_catalog(PACKED[i])))
            }
        }
    };
}

include!("i18n/en.rs");
include!("i18n/languages.rs");

impl Strings {
    pub(crate) fn process_sources(&'static self) -> &'static [&'static str] {
        self.sources
            .get_or_init(|| [self.show_audio_sessions(), self.show_all_processes()])
    }
}

impl Language {
    pub fn is_rtl(self) -> bool {
        self == Self::Ar
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_complete_ui_text() {
        assert_eq!(
            env!("UNFOCUSMUTE_LANGUAGE_CODES"),
            serde_json::to_string(&Language::ALL).unwrap()
        );
        for (index, language) in Language::ALL.into_iter().enumerate() {
            let code = serde_json::to_value(language).unwrap();
            assert_eq!(Language::from_code(code.as_str().unwrap()), Some(language));
            assert_eq!(language.list_index(), index);
            for text in language.strings().messages() {
                assert!(!text.is_empty());
            }
            assert!(!Language::NATIVE_NAMES[index].is_empty());
        }
    }

    #[test]
    fn default_language_is_english() {
        assert_eq!(Language::default(), Language::En);
    }
}
