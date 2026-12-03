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
