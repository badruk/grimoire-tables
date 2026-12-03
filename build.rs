//! Validates data/*.toml and generates `$OUT_DIR/data_gen.rs`.

use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;
use std::{env, fs, path::Path};

/// Non-ASCII characters covered by the bundled fonts and allowed in any string.
const ALLOWED: &str = "ħαβγδεζηθικλμνξοπρστυφχψωΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩ\
⁰¹²³⁴⁵⁶⁷⁸⁹⁻ⁿ₀₁₂₃₄₅₆₇₈₉°Å·±×≈≤≥≠√∞→−…àèéìòùÀÈÉÌÒÙ";
const MAX_BYTES: usize = 1024;
const UI_KEYS: [&str; 11] = [
    "all", "topic", "search_hint", "back", "value", "uncertainty", "exact", "unit", "no_results",
    "disclaimer", "space",
];

#[derive(Deserialize)]
struct Topics {
    topic: Vec<TopicRow>,
}
#[derive(Deserialize)]
struct TopicRow {
    id: String,
    name: String,
    name_it: Option<String>,
}
#[derive(Deserialize)]
struct Constants {
    constant: Vec<ConstRow>,
}
#[derive(Deserialize)]
struct ConstRow {
    id: String,
    topic: String,
    #[allow(dead_code)]
    nist: String,
    symbol: String,
    name: String,
    name_it: Option<String>,
    value: String,
    uncertainty: String,
    exact: bool,
    truncated: bool,
    unit: String,
    aliases: Vec<String>,
}
#[derive(Deserialize)]
struct UiRow {
    en: String,
    it: Option<String>,
}

fn check_text(file: &str, id: &str, s: &str) {
    if s.len() > MAX_BYTES {
        panic!("{file}: {id}: string longer than {MAX_BYTES} bytes");
    }
    for c in s.chars() {
        let ok = (' '..='~').contains(&c) || ALLOWED.contains(c);
        if !ok {
            panic!("{file}: {id}: character {c:?} (U+{:04X}) not covered by the fonts", c as u32);
        }
    }
    // `_{...}` markup: balanced, not nested.
    let mut open = false;
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < b.len() {
        if b[i] == '_' && b.get(i + 1) == Some(&'{') {
            if open {
                panic!("{file}: {id}: nested `_{{` markup in {s:?}");
            }
            open = true;
            i += 2;
            continue;
        }
        if b[i] == '{' {
            panic!("{file}: {id}: stray `{{` in {s:?}");
        }
        if b[i] == '}' {
            if !open {
                panic!("{file}: {id}: unbalanced `}}` in {s:?}");
            }
            open = false;
        }
        i += 1;
    }
    if open {
        panic!("{file}: {id}: unclosed `_{{` markup in {s:?}");
    }
}

/// `^-?\d+(\.\d+)?(e-?\d+)?$`
fn is_number(s: &str) -> bool {
    let s = s.strip_prefix('-').unwrap_or(s);
    let (mant, exp) = match s.split_once('e') {
        Some((m, e)) => (m, Some(e)),
        None => (s, None),
    };
    let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    let mant_ok = match mant.split_once('.') {
        Some((a, b)) => digits(a) && digits(b),
        None => digits(mant),
    };
    mant_ok && exp.map_or(true, |e| digits(e.strip_prefix('-').unwrap_or(e)))
}

fn lit(s: &str) -> String {
    format!("{s:?}")
}

fn main() {
    println!("cargo:rerun-if-changed=data");
    println!("cargo:rerun-if-changed=build.rs");
    let dir = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("data");
    let read = |f: &str| fs::read_to_string(dir.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));

    let topics: Topics = toml::from_str(&read("topics.toml")).unwrap_or_else(|e| panic!("topics.toml: {e}"));
    let consts: Constants =
        toml::from_str(&read("constants.toml")).unwrap_or_else(|e| panic!("constants.toml: {e}"));
    let ui: BTreeMap<String, UiRow> =
        toml::from_str(&read("ui.toml")).unwrap_or_else(|e| panic!("ui.toml: {e}"));

    let mut out = String::new();
    let mut topic_ids = Vec::new();
    out.push_str("pub static TOPICS: &[Topic] = &[\n");
    for t in &topics.topic {
        let f = "topics.toml";
        if topic_ids.contains(&t.id) {
            panic!("{f}: {}: duplicate id", t.id);
        }
        if t.name.trim().is_empty() {
            panic!("{f}: {}: empty English name", t.id);
        }
        let it = t.name_it.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| t.name.clone());
        for s in [&t.id, &t.name, &it] {
            check_text(f, &t.id, s);
        }
        writeln!(out, "    Topic {{ id: {}, names: [{}, {}] }},", lit(&t.id), lit(&t.name), lit(&it)).unwrap();
        topic_ids.push(t.id.clone());
    }
    out.push_str("];\n\npub static ENTRIES: &[Entry] = &[\n");

    let f = "constants.toml";
    let mut seen = HashSet::new();
    for c in &consts.constant {
        let id = &c.id;
        if !seen.insert(id.clone()) {
            panic!("{f}: {id}: duplicate id");
        }
        let topic = topic_ids
            .iter()
            .position(|t| *t == c.topic)
            .unwrap_or_else(|| panic!("{f}: {id}: unknown topic {:?}", c.topic));
        if c.name.trim().is_empty() {
            panic!("{f}: {id}: empty English name");
        }
        if !is_number(&c.value) {
            panic!("{f}: {id}: bad value {:?}", c.value);
        }
        if c.uncertainty.is_empty() {
            if !c.exact {
                panic!("{f}: {id}: empty uncertainty on a non-exact constant");
            }
        } else if !is_number(&c.uncertainty) {
            panic!("{f}: {id}: bad uncertainty {:?}", c.uncertainty);
        }
        if c.truncated && !c.exact {
            panic!("{f}: {id}: truncated but not exact");
        }
        let it = c.name_it.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| c.name.clone());
        for s in [&c.id, &c.symbol, &c.name, &it, &c.unit].into_iter().chain(c.aliases.iter()) {
            check_text(f, id, s);
        }
        let aliases: Vec<String> = c.aliases.iter().map(|a| lit(a)).collect();
        writeln!(
            out,
            "    Entry {{ id: {}, topic: {topic}, symbol: {}, names: [{}, {}], value: {}, uncertainty: {}, exact: {}, truncated: {}, unit: {}, aliases: &[{}] }},",
            lit(id), lit(&c.symbol), lit(&c.name), lit(&it), lit(&c.value), lit(&c.uncertainty),
            c.exact, c.truncated, lit(&c.unit), aliases.join(", ")
        )
        .unwrap();
    }
    out.push_str("];\n\n");

    // UI strings: indexed [key][lang] in UI_KEYS order.
    writeln!(out, "pub(crate) static UI: [[&str; 2]; {}] = [", UI_KEYS.len()).unwrap();
    for k in UI_KEYS {
        let row = ui.get(k).unwrap_or_else(|| panic!("ui.toml: missing key {k}"));
        let it = row.it.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| row.en.clone());
        check_text("ui.toml", k, &row.en);
        check_text("ui.toml", k, &it);
        writeln!(out, "    [{}, {}],", lit(&row.en), lit(&it)).unwrap();
    }
    out.push_str("];\n");

    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("data_gen.rs"), out).unwrap();
}
