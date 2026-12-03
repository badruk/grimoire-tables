//! User settings, read from the manifest's choice values.

use crate::data::Lang;
use crate::number::Notation;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    pub lang: Lang,
    pub notation: Notation,
    pub sig: Option<usize>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { lang: Lang::En, notation: Notation::Power, sig: Some(4) }
    }
}

pub fn settings_from(get: impl Fn(&str) -> Option<String>) -> Settings {
    let mut s = Settings::default();
    if let Some(v) = get("language") {
        if v == "Italiano" {
            s.lang = Lang::It;
        }
    }
    if let Some(v) = get("notation") {
        if v == "e" {
            s.notation = Notation::E;
        }
    }
    if let Some(v) = get("sig_figs") {
        match v.as_str() {
            "All" => s.sig = None,
            "3" => s.sig = Some(3),
            "4" => s.sig = Some(4),
            "5" => s.sig = Some(5),
            "6" => s.sig = Some(6),
            _ => {}
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_defaults() {
        assert_eq!(settings_from(|_| None), Settings::default());
    }

    #[test]
    fn settings_parse() {
        let s = settings_from(|k| {
            Some(match k {
                "language" => "Italiano",
                "notation" => "e",
                _ => "All",
            }.to_string())
        });
        assert_eq!((s.lang, s.notation, s.sig), (Lang::It, Notation::E, None));
        let s = settings_from(|k| (k == "sig_figs").then(|| "7".to_string()));
        assert_eq!(s.sig, Some(4));
    }
}
