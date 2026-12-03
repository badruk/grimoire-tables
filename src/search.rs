//! Multilingual substring search over the built-in entries.

use crate::data::{ENTRIES, TOPICS};
use crate::symbol::{normalize, plain};

/// Maximum query length in characters, enforced by the UI.
pub const QUERY_MAX: usize = 32;

/// Indices into `ENTRIES` matching `query`, best rank first, file order within a rank.
pub fn search(query: &str, topic: Option<usize>) -> Vec<usize> {
    let q = normalize(query);
    let tokens: Vec<&str> = q.split_whitespace().collect();
    let in_topic = |i: &usize| topic.map_or(true, |t| ENTRIES[*i].topic == t);
    if tokens.is_empty() {
        return (0..ENTRIES.len()).filter(in_topic).collect();
    }
    let mut ranked: Vec<(u8, usize)> = (0..ENTRIES.len())
        .filter(in_topic)
        .filter_map(|i| rank(&tokens, i).map(|r| (r, i)))
        .collect();
    ranked.sort_by_key(|&(r, i)| (r, i));
    ranked.into_iter().map(|(_, i)| i).collect()
}

fn rank(tokens: &[&str], index: usize) -> Option<u8> {
    let e = &ENTRIES[index];
    let symbol = normalize(&plain(e.symbol));
    let aliases: Vec<String> = e.aliases.iter().map(|a| normalize(a)).collect();
    let mut parts: Vec<String> = e.names.iter().map(|n| normalize(n)).collect();
    parts.extend(TOPICS[e.topic].names.iter().map(|n| normalize(n)));
    parts.push(symbol.clone());
    parts.extend(aliases.iter().cloned());
    let hay = parts.join(" ");

    if !tokens.iter().all(|t| hay.contains(t)) {
        return None;
    }
    if tokens.iter().any(|t| *t == symbol || aliases.iter().any(|a| a == t)) {
        return Some(0);
    }
    let word_start = |t: &&str| hay.split_whitespace().any(|w| w.starts_with(*t));
    Some(if tokens.iter().all(word_start) { 1 } else { 2 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id_at(i: usize) -> &'static str {
        ENTRIES[i].id
    }

    #[test]
    fn search_alias_first() {
        assert_eq!(id_at(search("hbar", None)[0]), "hbar");
    }

    #[test]
    fn search_italian_and_english() {
        for q in ["costante planck", "planck constant"] {
            let ids: Vec<_> = search(q, None).into_iter().map(id_at).collect();
            assert!(ids.contains(&"planck") && ids.contains(&"hbar"), "{q}: {ids:?}");
        }
    }

    #[test]
    fn search_symbol_rank() {
        assert_eq!(id_at(search("c", None)[0]), "speed_of_light");
    }

    #[test]
    fn search_topic_filter() {
        let p = TOPICS.iter().position(|t| t.id == "particles").unwrap();
        let hits = search("mass", Some(p));
        assert!(!hits.is_empty());
        assert!(hits.iter().all(|&i| ENTRIES[i].topic == p));
        let expected: Vec<usize> = (0..ENTRIES.len()).filter(|&i| ENTRIES[i].topic == p).collect();
        assert_eq!(search("", Some(p)), expected);
        assert_eq!(search("  ", None).len(), ENTRIES.len());
    }

    #[test]
    fn search_no_match() {
        assert!(search("zzzz", None).is_empty());
    }

    #[test]
    fn search_accent_insensitive_and_stable() {
        assert_eq!(search("velocita luce", None), search("VELOCITÀ luce", None));
        assert!(search("velocita luce", None).contains(&0));
    }
}
