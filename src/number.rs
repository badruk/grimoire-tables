//! Decimal numbers kept as digit strings: parse, round to significant figures, format.

use crate::data::Lang;

/// value = (-1)^neg * d0.d1d2... * 10^exp; `digits[0] != 0` unless zero (`[0]`, exp 0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decimal {
    pub neg: bool,
    pub digits: Vec<u8>,
    pub exp: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notation {
    Power,
    E,
}

/// Parses `-?\d+(\.\d+)?(e-?\d+)?`. Leading zeros are normalised away.
pub fn parse(s: &str) -> Option<Decimal> {
    let (neg, rest) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s),
    };
    let (mant, e) = match rest.split_once('e') {
        Some((m, e)) => (m, e.parse::<i32>().ok()?),
        None => (rest, 0),
    };
    let (int, frac) = match mant.split_once('.') {
        Some((i, f)) => (i, f),
        None => (mant, ""),
    };
    let all_digits = |t: &str| t.bytes().all(|c| c.is_ascii_digit());
    if int.is_empty() || !all_digits(int) || !all_digits(frac) || (mant.contains('.') && frac.is_empty()) {
        return None;
    }
    let all: Vec<u8> = int.bytes().chain(frac.bytes()).map(|c| c - b'0').collect();
    let Some(z) = all.iter().position(|&d| d != 0) else {
        return Some(Decimal { neg: false, digits: vec![0], exp: 0 });
    };
    Some(Decimal { neg, digits: all[z..].to_vec(), exp: int.len() as i32 - 1 - z as i32 + e })
}

/// Rounds half-up to `n` significant digits (`None` = keep all). Never pads.
/// The flag is true when some dropped digit is non-zero.
pub fn round_sig(d: &Decimal, n: Option<usize>) -> (Decimal, bool) {
    let n = match n {
        Some(n) if n < d.digits.len() => n.max(1),
        _ => return (d.clone(), false),
    };
    let approx = d.digits[n..].iter().any(|&x| x != 0);
    let mut digits = d.digits[..n].to_vec();
    let mut exp = d.exp;
    if d.digits[n] >= 5 {
        let mut i = n;
        loop {
            if i == 0 {
                digits = vec![0; n];
                digits[0] = 1;
                exp += 1;
                break;
            }
            i -= 1;
            if digits[i] == 9 {
                digits[i] = 0;
            } else {
                digits[i] += 1;
                break;
            }
        }
    }
    (Decimal { neg: d.neg, digits, exp }, approx)
}

const SUPER: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];

/// Appends digits, with a space every three when `group`.
fn push_digits(out: &mut String, ds: impl Iterator<Item = u8>, group: bool) {
    for (i, d) in ds.enumerate() {
        if group && i > 0 && i % 3 == 0 {
            out.push(' ');
        }
        out.push((b'0' + d) as char);
    }
}

/// Plain form for `-3 <= exp < 0`, or `0 <= exp <= 4` when the digits reach the units place; otherwise mantissa plus power of ten.
pub fn format(d: &Decimal, notation: Notation, lang: Lang, group: bool) -> String {
    let sep = match lang {
        Lang::It => ',',
        Lang::En => '.',
    };
    let mut out = String::new();
    if d.neg {
        out.push('-');
    }
    // plain only when it needs no placeholder zeros (no invented precision)
    let plain = (-3..0).contains(&d.exp) || ((0..=4).contains(&d.exp) && d.digits.len() > d.exp as usize);
    if plain && d.exp >= 0 {
        let int_len = d.exp as usize + 1;
        for i in 0..int_len {
            out.push((b'0' + d.digits.get(i).copied().unwrap_or(0)) as char);
        }
        if d.digits.len() > int_len {
            out.push(sep);
            push_digits(&mut out, d.digits[int_len..].iter().copied(), group);
        }
    } else if plain {
        out.push('0');
        out.push(sep);
        let zeros = std::iter::repeat(0u8).take((-d.exp - 1) as usize);
        push_digits(&mut out, zeros.chain(d.digits.iter().copied()), group);
    } else {
        out.push((b'0' + d.digits[0]) as char);
        if d.digits.len() > 1 {
            out.push(sep);
            push_digits(&mut out, d.digits[1..].iter().copied(), group);
        }
        match notation {
            Notation::E => {
                out.push('e');
                out.push_str(&d.exp.to_string());
            }
            Notation::Power => {
                out.push_str(" × 10");
                for c in d.exp.to_string().chars() {
                    out.push(if c == '-' { '⁻' } else { SUPER[(c as u8 - b'0') as usize] });
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Decimal {
        parse(s).unwrap()
    }

    #[test]
    fn parse_planck() {
        let d = p("6.62607015e-34");
        assert_eq!(d.digits, [6, 6, 2, 6, 0, 7, 0, 1, 5]);
        assert_eq!(d.exp, -34);
    }

    #[test]
    fn parse_plain() {
        let d = p("2700");
        assert_eq!((d.digits.as_slice(), d.exp), (&[2, 7, 0, 0][..], 3));
        let d = p("0.0899");
        assert_eq!((d.digits.as_slice(), d.exp), (&[8, 9, 9][..], -2));
        let d = p("-114");
        assert!(d.neg);
        assert_eq!(d.exp, 2);
    }

    #[test]
    fn parse_normalises_leading_zeros() {
        let d = p("0.00015e-11");
        assert_eq!((d.digits.as_slice(), d.exp), (&[1, 5][..], -15));
        let z = p("0");
        assert_eq!((z.digits.as_slice(), z.exp), (&[0][..], 0));
        assert_eq!(parse("abc"), None);
        assert_eq!(parse("1.e5"), None);
        assert_eq!(parse(""), None);
    }

    #[test]
    fn round_basic() {
        let (d, approx) = round_sig(&p("6.62607015e-34"), Some(4));
        assert_eq!(d.digits, [6, 6, 2, 6]);
        assert!(approx);
    }

    #[test]
    fn round_no_pad() {
        let x = p("6.67430e-11");
        let (d, approx) = round_sig(&x, Some(8));
        assert_eq!(d, x);
        assert!(!approx);
    }

    #[test]
    fn round_zeros_not_approx() {
        let (d, approx) = round_sig(&p("1.000e5"), Some(2));
        assert_eq!(d.digits, [1, 0]);
        assert!(!approx);
    }

    #[test]
    fn round_carry_changes_exponent() {
        let (d, approx) = round_sig(&p("9.9995"), Some(4));
        assert_eq!((d.digits.as_slice(), d.exp), (&[1, 0, 0, 0][..], 1));
        assert!(approx);
        let (d, _) = round_sig(&p("999.96"), Some(4));
        assert_eq!((d.digits.as_slice(), d.exp), (&[1, 0, 0, 0][..], 3));
        assert_eq!(format(&d, Notation::Power, Lang::En, false), "1000");
    }

    fn planck4() -> Decimal {
        round_sig(&p("6.62607015e-34"), Some(4)).0
    }

    #[test]
    fn format_power_it() {
        assert_eq!(format(&planck4(), Notation::Power, Lang::It, false), "6,626 × 10⁻³⁴");
    }

    #[test]
    fn format_e_en() {
        assert_eq!(format(&planck4(), Notation::E, Lang::En, false), "6.626e-34");
    }

    #[test]
    fn format_plain() {
        let f = |s: &str, l| format(&p(s), Notation::Power, l, false);
        assert_eq!(f("2700", Lang::En), "2700");
        assert_eq!(f("1.000293", Lang::En), "1.000293");
        assert_eq!(f("0.0899", Lang::It), "0,0899");
        assert_eq!(f("19300", Lang::En), "19300");
        assert_eq!(f("6.022e23", Lang::En), "6.022 × 10²³");
        assert_eq!(f("2.700e3", Lang::En), "2700");
        assert_eq!(f("2.7e3", Lang::En), "2.7 × 10³");
        assert_eq!(f("0", Lang::En), "0");
    }

    #[test]
    fn format_plain_boundaries() {
        let f = |s: &str| format(&p(s), Notation::Power, Lang::En, false);
        assert_eq!(f("12345"), "12345"); // exp 4, all digits
        assert_eq!(f("123456"), "1.23456 × 10⁵"); // exp 5
        assert_eq!(f("0.001"), "0.001"); // exp -3
        assert_eq!(f("0.0001"), "1 × 10⁻⁴"); // exp -4
        assert_eq!(f("1e4"), "1 × 10⁴"); // would need padding zeros
        let (d, _) = round_sig(&p("25812.80745"), Some(3));
        assert_eq!(format(&d, Notation::Power, Lang::En, false), "2.58 × 10⁴");
        let (d, _) = round_sig(&p("96485.33212"), Some(4));
        assert_eq!(format(&d, Notation::Power, Lang::En, false), "9.649 × 10⁴");
    }

    #[test]
    fn format_grouped() {
        assert_eq!(
            format(&p("6.62607015e-34"), Notation::Power, Lang::It, true),
            "6,626 070 15 × 10⁻³⁴"
        );
    }

    #[test]
    fn format_negative() {
        let (d, _) = round_sig(&p("-1.75882001076e11"), Some(4));
        assert_eq!(format(&d, Notation::E, Lang::En, false), "-1.759e11");
    }
}
