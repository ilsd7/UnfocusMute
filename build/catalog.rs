use std::{env, fs, path::PathBuf};

macro_rules! translation {
    ($($field:ident: $text:literal,)+) => {
        pub(super) const TEXT: super::en::Messages = super::en::Messages { $($field: $text,)+ };
    };
}

macro_rules! source_translation {
    ($($field:ident: $text:literal,)+) => {
        pub(super) struct Messages { $(pub(super) $field: &'static str,)+ }
        impl Messages {
            pub(super) fn entries(&self) -> impl Iterator<Item = &'static str> {
                [$(self.$field,)+].into_iter()
            }
        }
        translation!{$($field: $text,)+}
    };
}

macro_rules! languages {
    ($($(#[$attr:meta])* $variant:ident => ($locale:ident, $name:literal),)+) => {
        $(mod $locale {
            include!(concat!(stringify!($locale), ".rs"));
        })+
        const CATALOGS: &[(&str, en::Messages)] = &[
            $((stringify!($locale), $locale::TEXT),)+
        ];
    };
}

include!("../src/i18n/languages.rs");

pub(super) fn build() {
    println!("cargo:rerun-if-changed=src/i18n");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let windows = env::var_os("CARGO_CFG_WINDOWS").is_some();
    for (id, messages) in CATALOGS {
        let mut text = Vec::new();
        for message in messages.entries() {
            assert!(
                !message.is_empty() && !message.contains('\0'),
                "invalid translation in {id}"
            );
            text.extend_from_slice(message.as_bytes());
            text.push(0);
        }
        let size = text.len();
        // MSZIP 한 블록에 담을 수 있는 원문은 최대 32KiB
        if windows && size <= 32 * 1024 {
            let mut block = b"CK".to_vec();
            block.extend(miniz_oxide::deflate::compress_to_vec(&text, 9));
            if block.len() < size {
                text = block;
            }
        }
        let size = u32::try_from(size).expect("catalog length");
        let mut packed = size.to_le_bytes().to_vec();
        packed.extend_from_slice(&text);
        fs::write(out.join(format!("{id}.catalog")), packed).unwrap();
    }
}
