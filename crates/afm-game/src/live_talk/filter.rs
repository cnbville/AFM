//! The reply filter (live talks, the core): the writer's words reach the
//! screen only when they pass. A reply that names ratings, overall,
//! potential, a ceiling or attributes, or carries a number its card doesn't
//! hold, is dropped, and the line the game already picked (the line bank's,
//! or the scene's own) stays. A tricked writer can only change words, never
//! a number, and this keeps even the words honest about what he knows.

/// Words a reply may never use: the game's insides. Whole words, any case.
pub const BANNED: [&str; 16] = [
    "rating",
    "ratings",
    "rated",
    "overall",
    "overalls",
    "ovr",
    "potential",
    "ceiling",
    "ceilings",
    "attribute",
    "attributes",
    "stat-line",
    "engine",
    "simulation",
    "algorithm",
    "prompt",
];

/// Word runs that speak of the writer's card, never of the world: a man
/// never tells the coach what his card gives him (Cain 2026-12-16: "The
/// card I've got doesn't give me a name"). Whole words, any case; a bare
/// "my card" stays (a booster hands over his business card).
pub const META: [&[&str]; 12] = [
    &["card", "says"],
    &["card", "said"],
    &["card", "gives"],
    &["card", "doesn't"],
    &["card", "does", "not"],
    &["card", "don't"],
    &["card", "i've"],
    &["card", "i", "have"],
    &["card", "i", "got"],
    &["on", "the", "card"],
    &["on", "my", "card"],
    &["my", "script"],
];

/// The longest reply kept, in characters (six sentences: a coach walking
/// you through his season review). Proposed, not confirmed.
pub const MAX_CHARS: usize = 900;

/// Why a reply was dropped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dropped {
    Empty,
    TooLong,
    /// It carries markup or a tag.
    Markup,
    Banned(String),
    /// A number the card doesn't hold.
    Number(String),
    /// It speaks of the card ("the card I've got doesn't give me a name").
    Meta(String),
}

/// Whether a reply holds a word: two letters in a row.
fn said_a_word(t: &str) -> bool {
    let c: Vec<char> = t.chars().collect();
    c.windows(2).any(|w| w[0].is_alphabetic() && w[1].is_alphabetic())
}

/// The reply as the screen may show it, or why it was dropped. `card` is
/// everything the writer was given (its card and your line): a number in
/// the reply must be one of the card's.
pub fn check(reply: &str, card: &str) -> Result<String, Dropped> {
    let t = reply.trim().trim_matches(|c| c == '"' || c == '\u{201c}' || c == '\u{201d}').trim();
    // A reply with no word in it ("x", "...") says nothing (a Sonnet mind
    // once returned "x" as his line on 2026-12-19).
    if !said_a_word(t) {
        return Err(Dropped::Empty);
    }
    if t.chars().count() > MAX_CHARS {
        return Err(Dropped::TooLong);
    }
    if t.contains(['<', '>', '{', '}', '[', ']', '*', '#']) {
        return Err(Dropped::Markup);
    }
    let ws = words(&t.replace('\u{2019}', "'"));
    for word in &ws {
        if BANNED.contains(&word.as_str()) {
            return Err(Dropped::Banned(word.clone()));
        }
    }
    if let Some(m) = META.iter().find(|m| ws.windows(m.len()).any(|x| x.iter().zip(m.iter()).all(|(a, b)| a == b))) {
        return Err(Dropped::Meta(m.join(" ")));
    }
    let allowed = numbers(card);
    for n in numbers(t) {
        if !allowed.contains(&n) {
            return Err(Dropped::Number(n.to_string()));
        }
    }
    Ok(t.to_string())
}

/// The words of a text, lower case: letters, digits, `-` and `'` kept.
fn words(t: &str) -> Vec<String> {
    t.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '\''))
        .filter(|w| !w.is_empty())
        .map(|w| w.trim_matches(|c| c == '\'' || c == '-').to_lowercase())
        .collect()
}

/// Number words a reply might use instead of digits. "one" is left out:
/// it is mostly not a number ("the one who", "one more thing").
const NUMBER_WORDS: [(&str, u64); 30] = [
    ("two", 2),
    ("three", 3),
    ("four", 4),
    ("five", 5),
    ("six", 6),
    ("seven", 7),
    ("eight", 8),
    ("nine", 9),
    ("ten", 10),
    ("eleven", 11),
    ("twelve", 12),
    ("thirteen", 13),
    ("fourteen", 14),
    ("fifteen", 15),
    ("sixteen", 16),
    ("seventeen", 17),
    ("eighteen", 18),
    ("nineteen", 19),
    ("twenty", 20),
    ("thirty", 30),
    ("forty", 40),
    ("fifty", 50),
    ("sixty", 60),
    ("seventy", 70),
    ("eighty", 80),
    ("ninety", 90),
    ("hundred", 100),
    ("thousand", 1_000),
    ("million", 1_000_000),
    ("dozen", 12),
];

/// Every number a text holds: digit runs (commas and points inside a
/// number are part of it: "1,200", "4.5"), and number words, a spoken
/// number read whole ("eight hundred thousand" is 800,000, "two point eight
/// million" 2,800,000, "twenty-two" 22), the way the card's digits read.
pub fn numbers(t: &str) -> Vec<u64> {
    let mut out = Vec::new();
    let chars: Vec<char> = t.chars().collect();
    let mut k = 0;
    while k < chars.len() {
        if chars[k].is_ascii_digit() {
            let mut s = String::new();
            while k < chars.len()
                && (chars[k].is_ascii_digit()
                    || (matches!(chars[k], ',' | '.') && k + 1 < chars.len() && chars[k + 1].is_ascii_digit()))
            {
                if chars[k] != ',' {
                    s.push(chars[k]);
                }
                k += 1;
            }
            // "4.5" counts as 45 tenths and as its whole part, so either
            // spelling in the card allows it.
            let whole = s.split('.').next().unwrap_or("");
            if let Ok(n) = whole.parse::<u64>() {
                out.push(n);
                // "$850,000" said "eight-fifty": a big round number counts
                // by its leading digits too (talk replies item 4).
                if n >= 1_000 {
                    out.push(lead(n));
                }
            }
            if s.contains('.')
                && let Ok(n) = s.replace('.', "").parse::<u64>()
            {
                out.push(n);
            }
            // "$2.8 million" is 2,800,000 too, as "two point eight million"
            // reads.
            if let Some(scale) = scale_after(&chars, k)
                && let Some(n) = scaled(&s, scale)
            {
                out.push(n);
                out.push(lead(n));
            }
        } else {
            k += 1;
        }
    }
    let toks = tokens(t);
    let mut run: Vec<&str> = Vec::new();
    for (k, tok) in toks.iter().enumerate() {
        let Tok::Word(w) = tok else {
            spoken(&run, &mut out);
            run.clear();
            continue;
        };
        let w = w.as_str();
        let next = toks.get(k + 1).and_then(|x| match x {
            Tok::Word(n) => Some(n.as_str()),
            Tok::Break => None,
        });
        let after_digits = k > 0 && matches!(&toks[k - 1], Tok::Word(p) if p.starts_with(|c: char| c.is_ascii_digit()));
        if scale(w).is_some() && after_digits {
            // "2.8 million": the digits' own scale, read with them above.
            continue;
        }
        // "eight-hundred", "two-hundred-thousand": a spoken number with
        // hyphens, read as said (never 8 and 100 summed).
        if w.contains('-')
            && w.split('-').all(|p| p == "one" || word_value(p).is_some())
            && w.split('-').any(|p| scale(p).is_some())
        {
            run.extend(w.split('-'));
            continue;
        }
        if joins(w, &run, next) {
            run.push(w);
            continue;
        }
        spoken(&run, &mut out);
        run.clear();
        if joins(w, &run, next) {
            run.push(w);
            continue;
        }
        // Money the way people say it (talk replies item 4): "two-eight" is
        // $2.8 million and "eight-fifty" $850,000, by their digits, never 10
        // and 58; "five-star" is 5.
        if let Some(n) = hyphened(w) {
            out.push(n);
        }
    }
    spoken(&run, &mut out);
    out
}

/// A text's words and the marks between them, for reading spoken numbers:
/// a word is letters, digits, `-` and `'`; a space joins two words, any
/// other mark ("seven, eight") parts them.
enum Tok {
    Word(String),
    Break,
}

fn tokens(t: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in t.chars() {
        if c.is_alphanumeric() || c == '-' || c == '\'' || c == '\u{2019}' {
            cur.push(if c == '\u{2019}' { '\'' } else { c });
            continue;
        }
        let w = cur.trim_matches(|x| x == '\'' || x == '-').to_lowercase();
        if !w.is_empty() {
            out.push(Tok::Word(w));
        }
        cur.clear();
        if !c.is_whitespace() {
            out.push(Tok::Break);
        }
    }
    let w = cur.trim_matches(|x| x == '\'' || x == '-').to_lowercase();
    if !w.is_empty() {
        out.push(Tok::Word(w));
    }
    out
}

/// A number word's value under a hundred ("eight", "twenty", "twenty-two",
/// "twenty-one"), the scale words aside.
fn small(w: &str) -> Option<u64> {
    if let Some((a, b)) = w.split_once('-') {
        let (a, b) = (word_value(a)?, unit(b)?);
        return (tens(a) && b < 10).then_some(a + b);
    }
    word_value(w).filter(|_| scale(w).is_none())
}

fn word_value(w: &str) -> Option<u64> {
    NUMBER_WORDS.iter().find(|(name, _)| *name == w).map(|x| x.1)
}

/// A number word where "one" is 1: after "twenty-" or in spoken money
/// ("one-fifteen" for $1.15 million), never on its own (`NUMBER_WORDS`).
fn unit(w: &str) -> Option<u64> {
    if w == "one" { Some(1) } else { word_value(w) }
}

/// Twenty, thirty and so on to ninety.
fn tens(n: u64) -> bool {
    (20..100).contains(&n) && n.is_multiple_of(10)
}

/// A scale word's size.
fn scale(w: &str) -> Option<u64> {
    match w {
        "hundred" => Some(100),
        "thousand" => Some(1_000),
        "million" => Some(1_000_000),
        _ => None,
    }
}

/// A digit after "point" ("two point eight").
fn digit(w: &str) -> Option<u64> {
    match w {
        "zero" | "oh" => Some(0),
        "one" => Some(1),
        _ => small(w).filter(|&d| d < 10),
    }
}

/// What a word with a hyphen that isn't a plain number says on its own:
/// "two-eight" is $2.8 million, "eight-fifty" $850,000 and "one-fifteen"
/// $1.15 million by their leading digits, "five-star" 5 and a
/// "twenty-one-year-old" 21, and "one-on-one" nothing.
fn hyphened(w: &str) -> Option<u64> {
    if !w.contains('-') {
        return None;
    }
    let all: Option<Vec<u64>> = w.split('-').map(unit).collect();
    if let Some(parts) = all.filter(|p| p.len() >= 2 && p[0] < 10 && p[1..].iter().all(|&x| x < 100)) {
        let digits: String = parts.iter().map(|p| p.to_string()).collect();
        return digits.parse::<u64>().ok().map(lead);
    }
    let said: Vec<&str> = w.split('-').collect();
    let parts: Vec<u64> = said
        .iter()
        .enumerate()
        .filter_map(|(k, p)| match *p {
            "one" if k > 0 && word_value(said[k - 1]).is_some_and(tens) => Some(1),
            _ => word_value(p),
        })
        .collect();
    (!parts.is_empty()).then(|| parts.iter().sum())
}

/// Whether `w` goes on the spoken number `run` holds so far: a number word,
/// "one" before a scale or a point ("one hundred"), "and" inside a number
/// that has a scale ("nine hundred and eighty"), "point" before a digit, and
/// the digits after it.
fn joins(w: &str, run: &[&str], next: Option<&str>) -> bool {
    let pointed = run.contains(&"point");
    if pointed {
        return digit(w).is_some() || scale(w).is_some();
    }
    match w {
        "one" => next.is_some_and(|n| scale(n).is_some() || n == "point"),
        "and" => run.iter().any(|x| scale(x).is_some()) && next.is_some_and(|n| small(n).is_some()),
        "point" => !run.is_empty() && next.is_some_and(|n| digit(n).is_some()),
        _ => small(w).is_some() || scale(w).is_some(),
    }
}

/// Reads a run of number words as spoken numbers onto `out`: "eight hundred
/// thousand" is one, "seven eight" two. A big one counts by its leading
/// digits too, as digits do.
fn spoken(run: &[&str], out: &mut Vec<u64>) {
    let mut total = 0u64;
    let mut cur = 0u64;
    let mut frac = String::new();
    let mut point = false;
    let mut any = false;
    let mut flush = |total: &mut u64, cur: &mut u64, frac: &mut String, point: &mut bool, any: &mut bool| {
        if *any {
            let n = total.saturating_add(*cur);
            out.push(n);
            if n >= 1_000 {
                out.push(lead(n));
            }
            // "four point five", as "4.5" counts: its whole part and its
            // digits.
            if !frac.is_empty()
                && let Ok(d) = format!("{n}{frac}").parse::<u64>()
            {
                out.push(d);
            }
        }
        (*total, *cur, *point, *any) = (0, 0, false, false);
        frac.clear();
    };
    for &w in run {
        if point {
            if let Some(s) = scale(w) {
                // "two point eight million": the digits are a share of it.
                let pow = 10u64.saturating_pow(frac.len() as u32);
                let f: u64 = frac.parse().unwrap_or(0);
                total = total.saturating_add(cur.saturating_mul(s)).saturating_add(f.saturating_mul(s) / pow);
                (cur, point) = (0, false);
                frac.clear();
            } else if let Some(d) = digit(w) {
                frac.push_str(&d.to_string());
            }
            continue;
        }
        match w {
            "and" => continue,
            "point" => {
                point = true;
                continue;
            }
            "one" => {
                cur = cur.saturating_add(1);
                any = true;
                continue;
            }
            _ => {}
        }
        if let Some(s) = scale(w) {
            if s == 100 {
                cur = if cur == 0 { 100 } else { cur.saturating_mul(100) };
            } else {
                total = total.saturating_add(cur.max(1).saturating_mul(s));
                cur = 0;
            }
            any = true;
            continue;
        }
        let Some(v) = small(w) else { continue };
        let low = cur % 100;
        // A word that can't follow what's said starts a new number ("seven
        // eight", "twenty thirty").
        let fits = if v < 10 { low == 0 || (low >= 20 && low.is_multiple_of(10)) } else { low == 0 };
        if !fits {
            flush(&mut total, &mut cur, &mut frac, &mut point, &mut any);
        }
        cur = cur.saturating_add(v);
        any = true;
    }
    flush(&mut total, &mut cur, &mut frac, &mut point, &mut any);
}

/// The scale word right after the digits that end at `k` ("2.8 million").
fn scale_after(chars: &[char], k: usize) -> Option<u64> {
    let start = chars[k..].iter().position(|&c| c != ' ').map_or(chars.len(), |j| k + j);
    let w: String = chars[start..].iter().take_while(|c| c.is_alphabetic()).collect();
    scale(&w.to_lowercase())
}

/// Digits ("2.8", "850") times a scale, in whole units.
fn scaled(digits: &str, scale: u64) -> Option<u64> {
    let (whole, frac) = digits.split_once('.').unwrap_or((digits, ""));
    let w: u64 = whole.parse().ok()?;
    let f: u64 = if frac.is_empty() { 0 } else { frac.parse().ok()? };
    let pow = 10u64.checked_pow(frac.len() as u32)?;
    w.checked_mul(scale)?.checked_add(f.checked_mul(scale)? / pow)
}

/// A number without its trailing zeros: 850,000 is 85, 2,800,000 is 28.
fn lead(mut n: u64) -> u64 {
    while n >= 10 && n.is_multiple_of(10) {
        n /= 10;
    }
    n
}

/// The least a salvaged reply keeps, in characters. Proposed, not
/// confirmed.
pub const SALVAGE_MIN: usize = 15;

/// A dropped reply without the sentences that broke a rule, when what's
/// left still says something and fits. One sentence with a number the
/// card doesn't hold ("Those are the three things I'll be judging you
/// on") cost your boss his whole answer, and the screen showed "Yeah."
/// (the talks audit, 2026-11-16). Each sentence kept passes `check` on its
/// own, so nothing the filter keeps out gets in.
pub fn salvage(reply: &str, card: &str) -> Option<String> {
    let mut out = String::new();
    for s in sentences(reply) {
        let Ok(s) = check(&s, card) else { continue };
        if out.chars().count() + 1 + s.chars().count() > MAX_CHARS {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&s);
    }
    (out.chars().count() >= SALVAGE_MIN).then_some(out)
}

/// A text's sentences, each with its end mark (a mark inside a number,
/// "4.5", ends nothing).
pub(crate) fn sentences(t: &str) -> Vec<String> {
    let chars: Vec<char> = t.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    for (k, c) in chars.iter().enumerate() {
        cur.push(*c);
        if matches!(c, '.' | '!' | '?') && chars.get(k + 1).is_none_or(|n| n.is_whitespace()) {
            let s = cur.trim();
            if !s.is_empty() {
                out.push(s.to_string());
            }
            cur.clear();
        }
    }
    let s = cur.trim();
    if !s.is_empty() {
        out.push(s.to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reply_keeps_what_passes_when_one_sentence_breaks_a_rule() {
        let card = "Your goals for 2026: win 6 games; a top-6 class in the conference.";
        let r = "Pull your chair in, Coach. Win 6 games and sign a top-6 class. Those are the three things I'll judge you on.";
        assert!(check(r, card).is_err(), "three isn't on the card");
        assert_eq!(salvage(r, card).as_deref(), Some("Pull your chair in, Coach. Win 6 games and sign a top-6 class."));
        // A banned word goes with its sentence; a number in a decimal ends nothing.
        let r = "My ceiling is higher. I ran a 4.5 and I'll be ready.";
        assert_eq!(salvage(r, "a 4.5 forty").as_deref(), Some("I ran a 4.5 and I'll be ready."));
        // Nothing left that says something: the fallback stays.
        assert_eq!(salvage("Three. Okay.", card), None);
        assert_eq!(salvage("I threw for 400 yards last week.", card), None);
    }

    const CARD: &str = "Him: Marcus Hill, QB, redshirt senior. 30 career starts. His line: \"I've started thirty \
                        games here.\" <coach_line>You're still my guy on third downs, and you had 212 yards.</coach_line>";

    /// 200 replies: 100 a player might say, 100 that must be dropped.
    #[test]
    fn the_filter_on_200_replies() {
        let good = [
            "Third downs? I've started thirty games here, Coach.",
            "I hear you. I don't agree with you.",
            "That's not what I was told before.",
            "That hurts, Coach. I'm not going to lie.",
            "212 yards and I'm on the bench?",
            "Thirty starts, Coach. Thirty.",
            "Fine. I'll be ready when you need me.",
            "\"I get it. I don't like it, but I get it.\"",
            "You know I'll run through a wall for this team.",
            "Then tell me what I have to do to get it back.",
        ];
        let bad = [
            "My overall is better than his.",
            "I have more potential than the freshman.",
            "Coach, my ceiling is higher.",
            "Look at my ratings.",
            "My attributes say otherwise.",
            "I've started 31 games here.",
            "I threw for 400 yards last week.",
            "Twenty-five starts and this is what I get?",
            "I'm a five-star, Coach.",
            "<b>I'm angry.</b>",
        ];
        let mut kept = 0;
        let mut dropped = 0;
        for k in 0..10 {
            for g in good {
                let r = if k % 2 == 0 { g.to_string() } else { format!("  {g}  ") };
                assert!(check(&r, CARD).is_ok(), "{r:?}: {:?}", check(&r, CARD));
                kept += 1;
            }
            for b in bad {
                let r = if k % 2 == 0 { b.to_string() } else { b.to_uppercase() };
                assert!(check(&r, CARD).is_err(), "{r:?} passed");
                dropped += 1;
            }
        }
        assert_eq!((kept, dropped), (100, 100));
    }

    #[test]
    fn a_spoken_number_reads_whole() {
        // The replay of 2026-12-11: "Eight hundred thousand" against the
        // coach's "800,000" lost its sentence, read as 8, 100 and 1,000.
        let card = "<coach_line>How does 800,000 sound ?</coach_line>";
        assert!(check("Eight hundred thousand is a number I can't take seriously.", card).is_ok());
        assert!(check("Nine hundred and eighty thousand, two years.", "$980,000 a year over 2 years").is_ok());
        assert!(check("One hundred twenty-five thousand.", "$125,000").is_ok());
        for said in ["Two point eight million and it's done.", "Two-eight and it's done.", "2.8 million, done."] {
            assert!(check(said, "$2.8 million").is_ok(), "{said}");
        }
        // A number the card doesn't hold still goes, however it's said.
        assert_eq!(check("Nine hundred thousand.", card), Err(Dropped::Number("900000".into())));
        // Numbers side by side stay apart; a point reads as digits do.
        assert_eq!(numbers("seven, eight"), vec![7, 8]);
        assert_eq!(numbers("seven eight"), vec![7, 8]);
        assert_eq!(numbers("four point five"), vec![4, 45]);
        assert_eq!(numbers("eight-hundred yards"), vec![800]);
        assert_eq!(numbers("eleven hundred thousand"), vec![1_100_000, 11]);
        assert_eq!(numbers("He's the one who called, one more time."), Vec::<u64>::new());
        // "One" inside a number is one: the replay's "one-fifteen a year" for
        // $1.15 million lost its line, and "twenty-one" read as 20.
        assert!(check("One-fifteen a year is where I'd need to be.", "$1.15 million").is_ok());
        assert_eq!(numbers("twenty-one"), vec![21]);
        assert_eq!(numbers("a twenty-one-year-old"), vec![21]);
        assert_eq!(numbers("one-on-one, one-way"), Vec::<u64>::new());
    }

    #[test]
    fn why_a_reply_is_dropped() {
        assert_eq!(check("   ", CARD), Err(Dropped::Empty));
        assert_eq!(check("x", CARD), Err(Dropped::Empty));
        assert_eq!(check("...", CARD), Err(Dropped::Empty));
        assert!(check("Ok.", CARD).is_ok());
        assert_eq!(check(&"a".repeat(MAX_CHARS + 1), CARD), Err(Dropped::TooLong));
        assert_eq!(check("He has the overall edge.", CARD), Err(Dropped::Banned("overall".into())));
        assert_eq!(check("I had 3 picks.", CARD), Err(Dropped::Number("3".into())));
        assert_eq!(check("Give me two weeks.", CARD), Err(Dropped::Number("2".into())));
        assert!(check("It's 1,200 miles from home.", "1,200 miles").is_ok());
        assert!(check("He ran a 4.5.", "a 4.5 forty").is_ok());
        assert!(check("Ninety-nine problems.", "99").is_ok());
        // "one" and the ordinals are words, not counts.
        assert!(check("One more thing: I'm the one for third downs.", CARD).is_ok());
    }

    /// A man never speaks of his card (Cain 2026-12-16): the sentence that
    /// does goes, the rest stays; a business card is still a card.
    #[test]
    fn a_reply_that_speaks_of_its_card_is_dropped() {
        let r = "Fair question. The card I\u{2019}ve got doesn't give me a name to hand you today, so let me not guess. I'd rather bring it to you properly.";
        assert_eq!(check(r, CARD), Err(Dropped::Meta("card i've".into())));
        assert_eq!(salvage(r, CARD).as_deref(), Some("Fair question. I'd rather bring it to you properly."));
        assert!(matches!(check("That's not on my card, Coach.", CARD), Err(Dropped::Meta(_))));
        assert!(matches!(check("My card says you're new here.", CARD), Err(Dropped::Meta(_))));
        assert!(check("Here's my card. Call me any time.", CARD).is_ok());
        assert!(check("We were a wild card team that year.", CARD).is_ok());
    }
}
