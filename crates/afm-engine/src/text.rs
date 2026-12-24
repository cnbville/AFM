//! Small helpers for the notes and news the engine writes.

/// The article a word takes when read aloud: "an" before a vowel sound.
/// Abbreviations are read letter by letter, so "an EDGE", "an OT", "an LB",
/// "an S", "an RB", "an LS" and "an FCS", but "a QB" and "a UCLA". Numbers
/// are read as words: "an 8", "an 11", "an 18-year-old", "an 80" and "an
/// 11,000", but "a 1", "a 10", "a 48" and "a 180".
pub fn a_or_an(word: &str) -> &'static str {
    let w = word.trim_start();
    let Some(first) = w.chars().next() else { return "a" };
    let vowel = if first.is_ascii_digit() {
        // The number's first spoken group: the digits before the first
        // thousands comma, or the leading 1-3 digits of a plain number.
        let digits: String = w.chars().take_while(|c| c.is_ascii_digit() || *c == ',').collect();
        let plain: String = digits.chars().filter(|c| *c != ',').collect();
        let lead = if digits.contains(',') {
            digits.split(',').next().unwrap_or("").to_string()
        } else {
            let k = match plain.len() % 3 {
                0 => 3,
                k => k,
            };
            plain[..k.min(plain.len())].to_string()
        };
        lead.starts_with('8') || lead == "11" || lead == "18"
    } else {
        let token: String = w.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
        let lower = token.to_ascii_lowercase();
        let initials = token.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
        if initials && !matches!(token.as_str(), "MAC" | "MEAC" | "SWAC" | "JUCO") {
            // Read letter by letter: A, E, F, H, I, L, M, N, O, R, S and X
            // start with a vowel sound; U is read "you".
            "AEFHILMNORSX".contains(first)
        } else if lower.starts_with('u') {
            // "an unranked", "an upset"; but "a Utah", "a university".
            (lower.starts_with("un") && !lower.starts_with("uni")) || lower.starts_with("up")
        } else {
            "aeio".contains(lower.chars().next().unwrap_or('x'))
                || lower.starts_with("hon")
                || lower.starts_with("hour")
        }
    };
    if vowel { "an" } else { "a" }
}

/// "a", "a and b", "a, b and c".
pub fn list(v: &[String]) -> String {
    match v {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

/// The word with its article: "an EDGE", "a QB", "an 18".
pub fn with_article(word: &str) -> String {
    format!("{} {word}", a_or_an(word))
}

// --- Capitals in joined text --------------------------------------------------------------------
//
// The one place a piece of text changes its case to stand somewhere else
// (sanity check seed 402, O5). Text is written as it reads at the start of a
// line. Putting it at a line's start is always safe (`upper_first`). Putting
// it inside a line lowers its first letter (`lower_first`, for a phrase) or
// every word (`lower`, for a fixed label), and both know a name: a name
// never loses its capitals.

/// A piece of a line: the world's own names (a person, a school, a team, a
/// town) marked as names, the game's words as words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bit<'a> {
    /// Kept as written wherever it stands.
    Name(&'a str),
    /// Read inside the line (`lower_first`), or up at the line's start.
    Words(&'a str),
}

/// The bits joined into one line, as written side by side: the first
/// letter of the line up, every later words bit as it reads inside a line,
/// every name as written. "Alabama's coach told us", "Will Smith (Lincoln)":
/// `line(&[Name(school), Words("'s coach told us "), Words(claim)])`.
pub fn line(bits: &[Bit]) -> String {
    let mut out = String::new();
    for b in bits {
        match *b {
            Bit::Name(n) => out.push_str(n),
            Bit::Words(t) if out.trim().is_empty() => out.push_str(&upper_first(t)),
            Bit::Words(t) => out.push_str(&lower_first(t)),
        }
    }
    out
}

/// The text with its first letter in capitals, to start a line. Safe for
/// any text: a name's capital stays a capital.
pub fn upper_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// A phrase as it reads inside a line: its first word in lower case
/// ("Win nine games" to "win nine games") unless that word is a name. A
/// name here is a word in initials or with a capital inside ("NFL", "QB",
/// "McCoy", "All-American"), one of the proper names the game's own words
/// carry (months, weekdays, languages, holidays, the Super Bowl: `PROPER`),
/// "I", a person's first name with his last after it ("Will Smith", not
/// "Will he") or a possessive ("Alabama's coach"). A phrase that can start
/// with one of the world's other names ("Alabama is close to home", "Ohio
/// State won") is joined with `line` and the name marked, or not lowered.
pub fn lower_first(s: &str) -> String {
    let lead = s.len() - s.trim_start().len();
    let rest = &s[lead..];
    let mut words = rest.split_whitespace();
    let Some(first) = words.next() else { return s.to_string() };
    if keeps(rest, 0) || run_of_names(first, words.next()) || possessive_name(first) {
        return s.to_string();
    }
    format!("{}{}", &s[..lead], lower_word(rest))
}

/// A label of the game's own as it reads inside a line: every word in lower
/// case ("Hamstring strain" to "hamstring strain", "Defensive Coordinator"
/// to "defensive coordinator") except names ("ACL tear", "English", "the
/// AP poll", "West Coast"; see `lower_first`). Only for the game's own words:
/// text that carries the world's names keeps its capitals (`lower_first`,
/// `line`).
pub fn lower(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let c = s[i..].chars().next().unwrap_or(' ');
        if c.is_whitespace() {
            out.push(c);
            i += c.len_utf8();
            continue;
        }
        let end = s[i..].find(char::is_whitespace).map_or(s.len(), |k| i + k);
        if let Some(kept) = proper_at(s, i) {
            out.push_str(&s[i..i + kept]);
            i += kept;
        } else {
            // Each part of a joined word on its own: "pre-snap", "all-American".
            for (k, part) in s[i..end].split('-').enumerate() {
                if k > 0 {
                    out.push('-');
                }
                if name_shaped(part) || PROPER.contains(&part.trim_matches(|c: char| !c.is_alphanumeric())) {
                    out.push_str(part)
                } else {
                    out.push_str(&lower_word(part))
                }
            }
            i = end;
        }
    }
    out
}

/// The proper names the game's own words carry, whole words, multi-word
/// names whole.
pub const PROPER: &[&str] = &[
    "January",
    "February",
    "March",
    "April",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
    "English",
    "Spanish",
    "French",
    "German",
    "Latin",
    "Chinese",
    "Japanese",
    "American",
    "Americans",
    "Canadian",
    "Christian",
    "Catholic",
    "Thanksgiving",
    "Christmas",
    "Easter",
    "New Year",
    "New Year's",
    "Super Bowl",
    "Pro Bowl",
    "Senior Bowl",
    "Shrine Bowl",
    "Hail Mary",
    "Heisman",
    "West Coast",
    "Big Ten",
    "Big 12",
    "Big East",
    "Sun Belt",
    "Mountain West",
    "Ivy League",
    "Power Four",
    "Group of Five",
    "National Signing Day",
    "Hall of Fame",
    "Black Monday",
    "All-American",
    "All-America",
    "All-Pro",
    "Pac-12",
    "Pac-10",
];

/// A month's or weekday's short name, and May, which are names only beside
/// a number ("Sat 4 Oct", "4 May"): "sat out", "may stay".
const BY_A_NUMBER: &[&str] = &[
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Sept", "Oct", "Nov", "Dec", "Mon", "Tue", "Wed",
    "Thu", "Fri", "Sat", "Sun",
];

/// The length of the proper name that starts at `i`.
fn proper_at(s: &str, i: usize) -> Option<usize> {
    let rest = &s[i..];
    let whole = |p: &str| rest.starts_with(p) && rest[p.len()..].chars().next().is_none_or(|c| !c.is_alphanumeric());
    let named = PROPER.iter().filter(|p| whole(p)).map(|p| p.len()).max();
    named.or_else(|| {
        let p = BY_A_NUMBER.iter().find(|p| whole(p))?;
        let after = rest[p.len()..].trim_start_matches(['.', ',']).trim_start();
        let before = s[..i].trim_end();
        (after.starts_with(|c: char| c.is_ascii_digit()) || before.ends_with(|c: char| c.is_ascii_digit()))
            .then_some(p.len())
    })
}

/// Whether the word at `i` of `s` keeps its capitals.
fn keeps(s: &str, i: usize) -> bool {
    let word = s[i..].split_whitespace().next().unwrap_or("");
    proper_at(s, i).is_some() || name_shaped(word)
}

/// Initials, a capital inside the word, "I" and its contractions, a
/// single letter other than "A" (a receiver's X, the S).
fn name_shaped(word: &str) -> bool {
    let core = word.trim_matches(|c: char| !c.is_alphanumeric());
    let mut cs = core.chars();
    let Some(first) = cs.next() else { return false };
    if !first.is_uppercase() && !first.is_ascii_digit() {
        return false;
    }
    if core == "I" || word.starts_with("I'") || word.starts_with("I\u{2019}") {
        return true;
    }
    if core.chars().count() == 1 {
        return core != "A";
    }
    cs.any(char::is_uppercase)
}

/// "Will Smith", "Chase Young": a common first name with a capitalized word
/// after it ("Will he" is a question, "Beat Alabama" a goal).
fn run_of_names(first: &str, next: Option<&str>) -> bool {
    let Some(next) = next else { return false };
    next.chars().next().is_some_and(char::is_uppercase)
        && next != "I"
        && !next.starts_with("I'")
        && crate::world::names::is_common_first(first)
}

/// "Alabama's", "Smith's": a capitalized possessive that isn't one of the
/// plain words ("Today's", "Everyone's").
fn possessive_name(first: &str) -> bool {
    let Some(stem) = first.strip_suffix("'s").or_else(|| first.strip_suffix("\u{2019}s")) else { return false };
    stem.chars().next().is_some_and(char::is_uppercase)
        && !matches!(
            stem,
            "Today"
                | "Tonight"
                | "Tomorrow"
                | "Yesterday"
                | "Everyone"
                | "Everybody"
                | "Someone"
                | "Somebody"
                | "Nobody"
                | "No one"
                | "Anyone"
                | "Anybody"
                | "Each"
                | "This week"
                | "Last year"
                | "Next year"
        )
}

/// The first letter of the text in lower case.
fn lower_word(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_lowercase().chain(c).collect(),
        None => String::new(),
    }
}
