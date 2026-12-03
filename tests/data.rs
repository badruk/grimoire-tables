use grimoire_tables::data::*;
use std::collections::HashSet;

fn entry(id: &str) -> &'static Entry {
    ENTRIES.iter().find(|e| e.id == id).unwrap_or_else(|| panic!("no entry {id}"))
}

#[test]
fn topics_in_order() {
    let ids: Vec<_> = TOPICS.iter().map(|t| t.id).collect();
    assert_eq!(ids, ["universal", "electromagnetic", "atomic", "physchem", "particles"]);
}

#[test]
fn planck_entry() {
    let e = entry("planck");
    assert_eq!(e.value, "6.62607015e-34");
    assert!(e.exact);
    assert!(!e.truncated);
    assert_eq!(e.uncertainty, "");
    assert_eq!(e.names, ["Planck constant", "costante di Planck"]);
    assert_eq!(TOPICS[e.topic].id, "universal");
}

#[test]
fn hbar_is_truncated() {
    let e = entry("hbar");
    assert!(e.exact && e.truncated);
}

#[test]
fn g_has_uncertainty() {
    let e = entry("newton_g");
    assert_eq!(e.value, "6.67430e-11");
    assert_eq!(e.uncertainty, "0.00015e-11");
    assert!(!e.exact);
}

#[test]
fn ids_unique_and_count() {
    let ids: HashSet<_> = ENTRIES.iter().map(|e| e.id).collect();
    assert_eq!(ids.len(), ENTRIES.len());
    assert!(ENTRIES.len() >= 45);
    assert!(entry("speed_of_light").exact);
}

#[test]
fn ui_strings() {
    assert_eq!(ui(UiKey::NoResults, Lang::It), "Nessun risultato");
    assert!(ui(UiKey::Disclaimer, Lang::En).starts_with("Values for reference only"));
    assert_eq!(Lang::It.code(), "it");
    assert_eq!(Lang::ALL.len(), 2);
}
