//! Symbol markup (`k_{B}`) and text normalisation.

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Seg<'a> {
    Normal(&'a str),
    Sub(&'a str),
}

/// Splits markup into normal and subscript runs. An unterminated `_{` is kept as normal text.
pub fn segments(markup: &str) -> Vec<Seg<'_>> {
    let mut out = Vec::new();
    let mut rest = markup;
    while let Some(start) = rest.find("_{") {
        match rest[start + 2..].find('}') {
            Some(len) => {
                if start > 0 {
                    out.push(Seg::Normal(&rest[..start]));
                }
                out.push(Seg::Sub(&rest[start + 2..start + 2 + len]));
                rest = &rest[start + 2 + len + 1..];
            }
            None => break,
        }
    }
    if !rest.is_empty() {
        out.push(Seg::Normal(rest));
    }
    out
}

/// The markup with subscripts flattened (`k_{B}` becomes `kB`).
pub fn plain(markup: &str) -> String {
    segments(markup)
        .into_iter()
        .map(|s| match s {
            Seg::Normal(t) | Seg::Sub(t) => t,
        })
        .collect()
}

/// Lowercases and folds Italian accented vowels; other characters are kept.
pub fn normalize(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_sub() {
        assert_eq!(segments("k_{B}"), vec![Seg::Normal("k"), Seg::Sub("B")]);
        assert_eq!(
            segments("m_{p}/m_{e}"),
            vec![Seg::Normal("m"), Seg::Sub("p"), Seg::Normal("/m"), Seg::Sub("e")]
        );
        assert_eq!(plain("ε_{0}"), "ε0");
        assert_eq!(plain("k_{B}"), "kB");
    }

    #[test]
    fn segments_edge_cases() {
        assert_eq!(segments("c"), vec![Seg::Normal("c")]);
        assert_eq!(segments(""), Vec::<Seg>::new());
        assert_eq!(segments("a_{b"), vec![Seg::Normal("a_{b")]);
        assert_eq!(segments("−e/m_{e}"), vec![Seg::Normal("−e/m"), Seg::Sub("e")]);
    }

    #[test]
    fn normalize_accents() {
        assert_eq!(normalize("Unità Densità"), "unita densita");
        assert_eq!(normalize("ÀÉÌÒÙ ħ"), "aeiou ħ");
    }
}
