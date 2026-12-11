//! Output language selection.
//!
//! Default follows the standard locale environment variables (LC_ALL,
//! LC_MESSAGES, LANG): a `ja*` locale selects Japanese, anything else
//! selects English. `--lang en|ja` on the command line overrides it.
//! All user-facing strings come from `t(en, ja)` — one language per run,
//! never mixed.

use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Ja,
}

static LANG: OnceLock<Lang> = OnceLock::new();

/// Decide the language once at startup.
pub fn init(explicit: Option<&str>) {
    let lang = match explicit.map(|s| s.to_ascii_lowercase()) {
        Some(s) if s.starts_with("ja") => Lang::Ja,
        Some(s) if s.starts_with("en") => Lang::En,
        _ => {
            let loc = ["LC_ALL", "LC_MESSAGES", "LANG"]
                .iter()
                .filter_map(|v| std::env::var(v).ok())
                .find(|v| !v.is_empty())
                .unwrap_or_default()
                .to_ascii_lowercase();
            if loc.starts_with("ja") {
                Lang::Ja
            } else if loc.is_empty() {
                // A scheduled task or cmd.exe session on Windows carries no
                // locale variables; the installed UI language is the signal.
                #[cfg(windows)]
                {
                    extern "system" {
                        fn GetUserDefaultUILanguage() -> u16;
                    }
                    // SAFETY: the call returns a LANGID whose primary half is the documented language id.
                    if unsafe { GetUserDefaultUILanguage() & 0x3FF } == 0x11 {
                        Lang::Ja
                    } else {
                        Lang::En
                    }
                }
                #[cfg(not(windows))]
                {
                    Lang::En
                }
            } else {
                Lang::En
            }
        }
    };
    let _ = LANG.set(lang);
}

pub fn lang() -> Lang {
    *LANG.get().unwrap_or(&Lang::En)
}

/// Pick the translation for the active language.
pub fn t(en: &'static str, ja: &'static str) -> &'static str {
    if lang() == Lang::Ja {
        ja
    } else {
        en
    }
}

/// Translate a template containing {placeholders} and substitute values.
/// (format! requires a compile-time literal, so runtime-selected strings
/// go through this instead.)
pub fn fmt(en: &'static str, ja: &'static str, args: &[(&str, String)]) -> String {
    let mut s = t(en, ja).to_string();
    for (k, v) in args {
        s = s.replace(k, v);
    }
    s
}
