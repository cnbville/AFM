//! Numbers and money as text: the game's one family of forms, the same rules
//! as the screens' helper (`app/ui/numbers.js`), as `calendar::text` is for
//! dates. Every count, sum of money and crowd the game writes for a person
//! (mail, news, notes, reports, talk cards) goes through here, so no lane
//! keeps its own copy: before it, about thirty did, some writing "$1.25M"
//! and some stepping to "K" at $1,000 where the screens step at $10,000.
//!
//! - A count or a figure: "1,250", "12.5" (`num`, `num_text`).
//! - Money, short, in written text: "$8,500" under $10,000, "$450K",
//!   "$12.5M", "$1.25B"; a loss "-$1.2M", a gain with `money_signed`
//!   "+$1.2M" (`money`).
//! - Money, whole, where every dollar counts (a deal's terms, a fine, a
//!   budget line): "$1,250,000" (`money_full`).
//! - Money as people say it, in what someone says in a talk: the same sizes
//!   as the short form, in words: "$8,500", "$450,000", "$12.5 million",
//!   "$1.25 billion" (`money_said`). The talks' number check reads
//!   "million", never "M", so a talk card keeps the words. A contract's own
//!   sums keep the second decimal: "$5.65 million" (`money_deal`).
//! - A crowd of people, short: "8,500", "45K", "1.2M" (`count_short`);
//!   as people say it, "45,000", "1.2 million" (`count_said`).
//!
//! Each size moves up a step once the rounded value would read 1,000
//! ($999,600 is "$1.0M", never "$1000K"). Rounding is half up, a size on
//! its exact value as the screens' `toFixed` rounds it and a figure on its
//! shortest form as their `Intl.NumberFormat` does, so the two sides write
//! the same digits. Both are held to one table of cases,
//! `data/number_forms.json` (this file's tests and
//! `.github/scripts/number_forms.js`), and CI fails on a copy of these
//! forms anywhere else in the game's code
//! (`.github/scripts/one_number_text.py`). A value that isn't a number
//! comes back as "".

/// A plain decimal ("12.4499", "7") to `d` decimals, half up.
fn round_digits(s: &str, d: usize) -> String {
    let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
    let mut kept: Vec<u8> = whole.bytes().collect();
    let fb = frac.as_bytes();
    if d > 0 {
        kept.push(b'.');
        kept.extend((0..d).map(|k| fb.get(k).copied().unwrap_or(b'0')));
    }
    if fb.get(d).is_some_and(|&c| c >= b'5') {
        let mut k = kept.len();
        loop {
            if k == 0 {
                kept.insert(0, b'1');
                break;
            }
            k -= 1;
            match kept[k] {
                b'.' => continue,
                b'9' => kept[k] = b'0',
                c => {
                    kept[k] = c + 1;
                    break;
                }
            }
        }
    }
    String::from_utf8(kept).unwrap_or_default()
}

/// `x` (finite, 0 or more) to `d` decimals, half up on its exact value, as
/// the screens' `toFixed` rounds a size. Rust prints a float's exact
/// digits, so 60 past the kept ones tell a tie from a near tie at every
/// size the game writes.
fn fixed(x: f64, d: usize) -> String {
    round_digits(&format!("{:.*}", d + 60, x), d)
}

/// `x` (finite, 0 or more) to `d` decimals, half up on its shortest form
/// (12.45 reads "12.5"), as the screens' `Intl.NumberFormat` rounds a
/// figure.
fn fixed_short(x: f64, d: usize) -> String {
    round_digits(&format!("{x}"), d)
}

/// "1234567.5" as "1,234,567.5".
fn grouped(s: &str) -> String {
    let (whole, frac) = s.split_once('.').map_or((s, None), |(w, f)| (w, Some(f)));
    let mut out = String::new();
    for (k, c) in whole.chars().enumerate() {
        if k > 0 && (whole.len() - k).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if let Some(f) = frac {
        out.push('.');
        out.push_str(f);
    }
    out
}

/// "1,250" with `digits` decimals (0 to 3); "" for a value that isn't a
/// number. A figure that rounds to nothing reads "0", never "-0".
pub fn num_text(v: f64, digits: usize) -> String {
    if !v.is_finite() {
        return String::new();
    }
    let body = grouped(&fixed_short(v.abs(), digits.min(3)));
    if v < 0.0 && body.bytes().any(|c| (b'1'..=b'9').contains(&c)) { format!("-{body}") } else { body }
}

/// A whole count: "1,250", "-40".
pub fn num(n: i64) -> String {
    let body = grouped(&n.unsigned_abs().to_string());
    if n < 0 { format!("-{body}") } else { body }
}

const STEPS: [(f64, &str, usize); 3] = [(1e3, "K", 0), (1e6, "M", 1), (1e9, "B", 2)];

/// A size (0 or more) by its step: the digits and the step's mark ("" under
/// 10,000).
fn stepped(a: f64) -> (String, &'static str) {
    if a < 1e4 {
        return (grouped(&fixed(a, 0)), "");
    }
    for (i, &(size, mark, d)) in STEPS.iter().enumerate() {
        let t = fixed(a / size, d);
        let read: f64 = t.parse().unwrap_or(0.0);
        if read < 1000.0 || i == STEPS.len() - 1 {
            return (grouped(&t), mark);
        }
    }
    (String::new(), "")
}

fn sign(v: f64, body: &str, plus: bool) -> &'static str {
    if body == "0" {
        ""
    } else if v < 0.0 {
        "-"
    } else if plus && v > 0.0 {
        "+"
    } else {
        ""
    }
}

/// Money, short: "$8,500", "$450K", "$12.5M", "$1.25B"; "-$1.2M" for a
/// loss.
pub fn money(v: f64) -> String {
    if !v.is_finite() {
        return String::new();
    }
    let (body, mark) = stepped(v.abs());
    format!("{}${body}{mark}", sign(v, &body, false))
}

/// Money, short, with its sign either way: "+$1.2M", "-$450K".
pub fn money_signed(v: f64) -> String {
    if !v.is_finite() {
        return String::new();
    }
    let (body, mark) = stepped(v.abs());
    format!("{}${body}{mark}", sign(v, &body, true))
}

/// Money, every dollar: "$1,250,000"; "-$1,250" for a loss; with `digits`,
/// the cents too ("$0.12").
pub fn money_full(v: f64, digits: usize) -> String {
    if !v.is_finite() {
        return String::new();
    }
    let body = grouped(&fixed_short(v.abs(), digits.min(3)));
    let s = if v < 0.0 && body.bytes().any(|c| (b'1'..=b'9').contains(&c)) { "-" } else { "" };
    format!("{s}${body}")
}

/// Money as people say it, at the short form's sizes: "$8,500",
/// "$450,000", "$12.5 million", "$1.25 billion".
pub fn money_said(v: f64) -> String {
    if !v.is_finite() {
        return String::new();
    }
    let (body, mark) = stepped(v.abs());
    let s = sign(v, &body, false);
    match mark {
        "K" => format!("{s}${body},000"),
        "M" => format!("{s}${body} million"),
        "B" => format!("{s}${body} billion"),
        _ => format!("{s}${body}"),
    }
}

/// A sum in a contract as people say it, to the ten thousand dollars a deal
/// is written in: "$5.65 million", "$6 million", "$450,000". One decimal
/// would make $5.7 million of the first.
pub fn money_deal(v: f64) -> String {
    if !(1e6..9.9999e8).contains(&v.abs()) {
        return money_said(v);
    }
    let t = fixed(v.abs() / 1e6, 2);
    let body = t.trim_end_matches('0').trim_end_matches('.');
    format!("{}${body} million", sign(v, body, false))
}

/// A crowd of people as people say it, at the short form's sizes:
/// "8,500", "45,000", "1.2 million".
pub fn count_said(v: f64) -> String {
    let m = money_said(v);
    m.replacen('$', "", 1)
}

/// A crowd of people, short: "8,500", "45K", "1.2M".
pub fn count_short(v: f64) -> String {
    if !v.is_finite() {
        return String::new();
    }
    let (body, mark) = stepped(v.abs());
    format!("{}{body}{mark}", sign(v, &body, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every case in the table both sides read.
    #[test]
    fn the_forms_match_the_screens_table() {
        let table: serde_json::Value =
            serde_json::from_str(include_str!("../data/number_forms.json")).expect("number_forms.json");
        let mut n = 0;
        for case in table["cases"].as_array().expect("cases") {
            let form = case["form"].as_str().unwrap();
            let v = case["value"].as_f64().unwrap();
            let d = case["digits"].as_u64().unwrap_or(0) as usize;
            let want = case["text"].as_str().unwrap();
            let got = match form {
                "numText" => num_text(v, d),
                "money" => money(v),
                "moneySigned" => money_signed(v),
                "moneyFull" => money_full(v, d),
                "countShort" => count_short(v),
                "moneySaid" => money_said(v),
                "moneyDeal" => money_deal(v),
                "countSaid" => count_said(v),
                other => panic!("unknown form {other}"),
            };
            assert_eq!(got, want, "{form}({v}, {d})");
            n += 1;
        }
        assert!(n >= 40);
    }

    #[test]
    fn counts_and_blanks() {
        assert_eq!(num(1_250), "1,250");
        assert_eq!(num(-40_000), "-40,000");
        assert_eq!(num(0), "0");
        assert_eq!(money(f64::NAN), "");
        assert_eq!(num_text(f64::INFINITY, 1), "");
    }
}
