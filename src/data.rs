//! Built-in CODATA 2022 data, generated from `data/*.toml` by `build.rs`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    It,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::It];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::It => "it",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiKey {
    All,
    Topic,
    SearchHint,
    Back,
    Value,
    Uncertainty,
    Exact,
    Unit,
    NoResults,
    Disclaimer,
    Space,
}

impl UiKey {
    /// Every key, in declaration order (the order of build.rs's `UI_KEYS`).
    pub const ALL: [UiKey; 11] = [
        UiKey::All,
        UiKey::Topic,
        UiKey::SearchHint,
        UiKey::Back,
        UiKey::Value,
        UiKey::Uncertainty,
        UiKey::Exact,
        UiKey::Unit,
        UiKey::NoResults,
        UiKey::Disclaimer,
        UiKey::Space,
    ];
}

#[derive(Debug)]
pub struct Topic {
    pub id: &'static str,
    pub names: [&'static str; 2],
}

#[derive(Debug)]
pub struct Entry {
    pub id: &'static str,
    pub topic: usize,
    /// Symbol with `_{...}` subscript markup.
    pub symbol: &'static str,
    pub names: [&'static str; 2],
    pub value: &'static str,
    /// Empty when exact.
    pub uncertainty: &'static str,
    pub exact: bool,
    pub truncated: bool,
    pub unit: &'static str,
    pub aliases: &'static [&'static str],
}

include!(concat!(env!("OUT_DIR"), "/data_gen.rs"));

pub fn ui(key: UiKey, lang: Lang) -> &'static str {
    UI[key as usize][lang as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pins every key to its strings, so `UiKey`'s order and build.rs's
    /// `UI_KEYS` cannot drift apart unnoticed.
    #[test]
    fn ui_keys_match_strings() {
        let expected: [(UiKey, &str, &str); 11] = [
            (UiKey::All, "All", "Tutti"),
            (UiKey::Topic, "Topic", "Argomento"),
            (UiKey::SearchHint, "Search…", "Cerca…"),
            (UiKey::Back, "Back", "Indietro"),
            (UiKey::Value, "Value", "Valore"),
            (UiKey::Uncertainty, "Uncertainty", "Incertezza"),
            (UiKey::Exact, "exact value", "valore esatto"),
            (UiKey::Unit, "Unit", "Unità"),
            (UiKey::NoResults, "No results", "Nessun risultato"),
            (UiKey::Disclaimer, "Values for reference only, with no warranty of correctness; the author accepts no liability for their use. Source: CODATA 2022 (NIST).", "Valori a scopo indicativo, senza garanzia di correttezza; l'autore non è responsabile dell'uso che se ne fa. Fonte: CODATA 2022 (NIST)."),
            (UiKey::Space, "space", "spazio"),
        ];
        assert_eq!(UiKey::ALL.len(), UI.len());
        assert_eq!(expected.len(), UI.len());
        for (i, k) in UiKey::ALL.iter().enumerate() {
            assert_eq!(*k as usize, i, "{k:?} out of order in UiKey::ALL");
        }
        for (k, en, it) in expected {
            assert_eq!(ui(k, Lang::En), en, "{k:?}");
            assert_eq!(ui(k, Lang::It), it, "{k:?}");
        }
    }
}
