//! He, she or they for anyone the world talks about: one read every
//! screen, card, memo, scene line and line bank part goes through.
//!
//! Your own coach is what you picked on the setup page (`seat::You::she`,
//! minor bug 178's follow-up, Cain's yes 2026-11-02); every coach the
//! world makes is a man. Cast people (bosses, boosters, reporters, the
//! support heads) carry their own (`folk::cast::Cast::she`), and so do
//! your people, donors, owners and their family, and the support
//! departments. A player's family is who raised him (`family`): his
//! mother or grandmother is she, a single father he, both parents they.
//! Before this read each screen and talk wrote "he" for whoever was
//! across (Cain 2026-12-11: Sarah Robinson, director of academic
//! support, read "What he's after" and "his pride").

use super::World;
use super::folk::persona::Them;
use super::folk::persona::wants::Kind;

/// One person's third-person words (or two people's, as one: his parents).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pro {
    pub she: bool,
    /// More than one person spoken of as one (his parents, his family, a
    /// room): they.
    pub they: bool,
}

impl Pro {
    pub const HE: Pro = Pro { she: false, they: false };
    pub const SHE: Pro = Pro { she: true, they: false };
    pub const THEY: Pro = Pro { she: false, they: true };
    /// He or she.
    pub fn of_she(she: bool) -> Pro {
        Pro { she, they: false }
    }
    fn pick(self, he: &'static str, she: &'static str, they: &'static str) -> &'static str {
        if self.they {
            they
        } else if self.she {
            she
        } else {
            he
        }
    }
    pub fn he(self) -> &'static str {
        self.pick("he", "she", "they")
    }
    pub fn him(self) -> &'static str {
        self.pick("him", "her", "them")
    }
    pub fn his(self) -> &'static str {
        self.pick("his", "her", "their")
    }
    /// The possessive standing alone: "the job is his".
    pub fn hers(self) -> &'static str {
        self.pick("his", "hers", "theirs")
    }
    pub fn himself(self) -> &'static str {
        self.pick("himself", "herself", "themselves")
    }
    /// "He" at the start of a sentence.
    pub fn he_cap(self) -> &'static str {
        self.pick("He", "She", "They")
    }
    pub fn his_cap(self) -> &'static str {
        self.pick("His", "Her", "Their")
    }
    /// "He's" / "She's" / "They're": he is, at the start of a sentence.
    pub fn hes(self) -> &'static str {
        self.pick("He's", "She's", "They're")
    }
    /// "he's" / "she's" / "they're": he is.
    pub fn he_is(self) -> &'static str {
        self.pick("he's", "she's", "they're")
    }
    /// "he's" / "she's" / "they've": he has.
    pub fn he_has(self) -> &'static str {
        self.pick("he's", "she's", "they've")
    }
    /// The verb "to be" after him: "is" / "are".
    pub fn is(self) -> &'static str {
        if self.they { "are" } else { "is" }
    }
    pub fn was(self) -> &'static str {
        if self.they { "were" } else { "was" }
    }
    pub fn has(self) -> &'static str {
        if self.they { "have" } else { "has" }
    }
    pub fn does(self) -> &'static str {
        if self.they { "do" } else { "does" }
    }
    /// A plain verb's ending after him: "wants" / "want".
    pub fn s(self) -> &'static str {
        if self.they { "" } else { "s" }
    }
    pub fn man(self) -> &'static str {
        self.pick("man", "woman", "people")
    }
    /// What someone calls this person to their face: "Yes sir" / "Yes
    /// ma'am".
    pub fn sir(self) -> &'static str {
        if self.she { "ma'am" } else { "sir" }
    }
    /// A stored phrase written for a man ("not retained when his contract
    /// ran out") in this person's words. Every he, him and his in it must
    /// be this person: a phrase that also speaks of another man (her son)
    /// writes this person's words itself. The stored phrase stays the key
    /// the world and its book match on; only what you read changes.
    pub fn say(self, text: &str) -> String {
        if self.they {
            return they(text);
        }
        if !self.she {
            return text.to_string();
        }
        swap(text, |w| match w {
            "he" => Some("she"),
            "He" => Some("She"),
            "him" | "his" => Some("her"),
            "His" | "Him" => Some("Her"),
            "himself" => Some("herself"),
            "Himself" => Some("Herself"),
            _ => None,
        })
    }
}

/// Your coach's words.
pub fn you(w: &World) -> Pro {
    Pro::of_she(w.career.as_ref().is_some_and(|k| k.you.she))
}

/// A coach's words: yours as you set them, every other coach's he.
pub fn coach(w: &World, c: usize) -> Pro {
    Pro::of_she(w.career.as_ref().is_some_and(|k| k.coach == c && k.you.she))
}

/// A cast person's words (a boss, a booster, a reporter, a support head),
/// as the person in the job today.
pub fn cast(w: &World, r: super::folk::cast::CastRef) -> Pro {
    Pro::of_she(super::folk::cast::get(w, r).she)
}

/// Anyone the world can put across from you: the one read every talk card,
/// "Heard as", the voice's card and the talk's own words go through.
pub fn of(w: &World, who: Them) -> Pro {
    match who {
        Them::Player(_) => Pro::HE,
        Them::Coach(c) => coach(w, c),
        Them::Cast(r, _) => cast(w, r),
        Them::Kin(id, k) => super::folk::person(w, id).map_or(Pro::THEY, |i| family(w, i, k).1),
        Them::Agent(a) => Pro::of_she(w.market.agents.get(a).is_some_and(|x| x.she)),
        Them::ProScout(_) => Pro::HE,
        Them::Drawn(Kind::Partner, _) => {
            super::folk::dating::her_of(w, who).map_or(Pro::SHE, |x| Pro::of_she(x.her.she))
        }
        Them::Drawn(Kind::Compliance, _) => Pro::of_she(super::folk::persona::office::rules::director_she(w, who)),
        // A room or a bloc of players spoken of as one.
        Them::Drawn(Kind::Player, _) => Pro::THEY,
        Them::Drawn(..) => Pro::HE,
    }
}

/// Who a member of a player's family is to him, and their words: his
/// decider (slot 0) or the parent who speaks for him (slot 1), the way his
/// home is made up. Both parents are "parents" (they); a single parent is
/// his mother, or his father in about one single-parent home in five
/// (`persona::home`'s draw, so his life story and his family's card say
/// the same); a grandmother who raised him; the woman who took him in out
/// of foster care; a handler, a trainer or mentor close to the family.
pub fn family(w: &World, i: usize, k: u8) -> (&'static str, Pro) {
    use super::background::{Decider, FamilyStructure as F};
    let p = &w.people[i];
    let parent = || match p.family.structure {
        F::TwoParents => ("parents", Pro::THEY),
        F::SingleParent if super::folk::persona::home::single_dad(w, i) => ("father", Pro::HE),
        F::SingleParent => ("mother", Pro::SHE),
        F::Grandparents => ("grandmother", Pro::SHE),
        F::Foster => ("guardian", Pro::SHE),
    };
    match (k, p.family.decider) {
        (0, Decider::Parent) => parent(),
        (0, Decider::Grandparent) => ("grandmother", Pro::SHE),
        (0, Decider::Handler) => ("handler", Pro::HE),
        (1, _) => parent(),
        _ => ("family", Pro::THEY),
    }
}

/// The one parent who stands up for him in a room of parents: his single
/// parent, his grandmother or his guardian; in a two-parent home his mother
/// or his father by a coin on his id, the same every time.
pub fn one_parent(w: &World, i: usize) -> (&'static str, Pro) {
    let p = &w.people[i];
    match p.family.structure {
        super::background::FamilyStructure::TwoParents => {
            if (p.player.id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 63 == 1 {
                ("mother", Pro::SHE)
            } else {
                ("father", Pro::HE)
            }
        }
        _ => family(w, i, 1),
    }
}

/// A stored phrase about your coach said to you: "fired after your
/// prove-it year".
pub fn to_you(text: &str) -> String {
    swap(text, |w| match w {
        "he" | "him" => Some("you"),
        "He" => Some("You"),
        "his" => Some("your"),
        "His" => Some("Your"),
        "himself" => Some("yourself"),
        _ => None,
    })
}

/// Verbs that follow "he" in the world's phrases, in his form and theirs.
const VERBS: [(&str, &str); 45] = [
    ("is", "are"),
    ("was", "were"),
    ("has", "have"),
    ("does", "do"),
    ("doesn't", "don't"),
    ("isn't", "aren't"),
    ("wasn't", "weren't"),
    ("hasn't", "haven't"),
    ("wants", "want"),
    ("needs", "need"),
    ("says", "say"),
    ("knows", "know"),
    ("thinks", "think"),
    ("likes", "like"),
    ("hears", "hear"),
    ("sees", "see"),
    ("takes", "take"),
    ("gets", "get"),
    ("keeps", "keep"),
    ("comes", "come"),
    ("goes", "go"),
    ("gives", "give"),
    ("makes", "make"),
    ("feels", "feel"),
    ("calls", "call"),
    ("asks", "ask"),
    ("tells", "tell"),
    ("believes", "believe"),
    ("trusts", "trust"),
    ("expects", "expect"),
    ("reads", "read"),
    ("cares", "care"),
    ("works", "work"),
    ("talks", "talk"),
    ("means", "mean"),
    // "needs to hear he matters" of his parents (lane WA2's own cards).
    ("matters", "matter"),
    ("hopes", "hope"),
    ("worries", "worry"),
    ("wonders", "wonder"),
    ("remembers", "remember"),
    ("counts", "count"),
    ("follows", "follow"),
    ("doubts", "doubt"),
    ("holds", "hold"),
    ("presses", "press"),
];

/// Past participles after "he's" (he has): "he's told you" is "they've
/// told you", "he's after" is "they're after".
const DONE: [&str; 16] = [
    "told", "been", "got", "seen", "heard", "had", "made", "said", "done", "given", "put", "kept", "asked", "lost",
    "won", "gone",
];

/// A phrase written for a man, said of two people as one: his pronouns
/// and contractions become theirs, and the verb right after a "he" takes
/// their form ("he wants" is "they want").
fn they(text: &str) -> String {
    // Words keep their apostrophes here, so "he's" is one word.
    let is_word = |c: char| c.is_alphabetic() || c == '\'' || c == '\u{2019}';
    let mut tokens: Vec<(bool, String)> = Vec::new();
    for ch in text.chars() {
        let w = is_word(ch);
        match tokens.last_mut() {
            Some((kind, s)) if *kind == w => s.push(ch),
            _ => tokens.push((w, ch.to_string())),
        }
    }
    let words: Vec<usize> = (0..tokens.len()).filter(|&k| tokens[k].0).collect();
    let mut after_he = false;
    for (n, &k) in words.iter().enumerate() {
        let t = tokens[k].1.replace('\u{2019}', "'");
        let next = words.get(n + 1).map_or(String::new(), |&j| tokens[j].1.to_lowercase());
        let lower = t.to_lowercase();
        let new: Option<String> = match lower.as_str() {
            "he" => Some("they".into()),
            "him" => Some("them".into()),
            "his" => Some("their".into()),
            "himself" => Some("themselves".into()),
            "he's" if DONE.contains(&next.as_str()) => Some("they've".into()),
            "he's" => Some("they're".into()),
            "he'd" => Some("they'd".into()),
            "he'll" => Some("they'll".into()),
            _ if after_he => VERBS.iter().find(|x| x.0 == lower).map(|x| x.1.to_string()),
            _ => None,
        };
        after_he = lower == "he";
        if let Some(mut r) = new {
            if t.chars().next().is_some_and(char::is_uppercase) {
                r = crate::text::upper_first(&r);
            }
            tokens[k].1 = r;
        }
    }
    tokens.into_iter().map(|t| t.1).collect()
}

/// The words after a "you" that make it the one doing something, as he
/// does it ("you miss home" is "he misses home"), past "are", "have" and
/// the rest of `VERBS`. After any other word a "you" is the one it's done
/// to ("few schools would come after you").
const DOES: [(&str, &str); 25] = [
    ("miss", "misses"),
    ("sit", "sits"),
    ("put", "puts"),
    ("owe", "owes"),
    ("can", "can"),
    ("could", "could"),
    ("did", "did"),
    ("didn't", "didn't"),
    ("had", "had"),
    ("broke", "broke"),
    ("lost", "lost"),
    ("won", "won"),
    ("made", "made"),
    ("got", "got"),
    ("met", "met"),
    ("missed", "missed"),
    ("started", "started"),
    ("redshirted", "redshirted"),
    ("came", "came"),
    ("went", "went"),
    ("hired", "hired"),
    ("asked", "asked"),
    ("turned", "turned"),
    ("took", "took"),
    ("hoped", "hoped"),
];

/// Words a "you" follows only as the one it's done to, whatever comes
/// next: "letting you go", "players like you get".
const TO_YOU: [&str; 6] = ["letting", "like", "for", "with", "after", "behind"];

/// A line written to a man about himself, with you as "he", turned round
/// for your screens: he is "he" and you are "you" ("you've lost your job
/// and he needs you on the field" is "he has lost his job and you need him
/// on the field"). What a man holds is worked out in his own words
/// (`folk::persona::talk::leverage`), so a screen shows the same read
/// through this one door. "Himself", and a "his" that closes a phrase, are
/// someone else's and stay.
pub fn turn(text: &str) -> String {
    let is_word = |c: char| c.is_alphabetic() || c == '\'' || c == '\u{2019}';
    let mut tokens: Vec<(bool, String)> = Vec::new();
    for ch in text.chars() {
        let w = is_word(ch);
        match tokens.last_mut() {
            Some((kind, s)) if *kind == w => s.push(ch),
            _ => tokens.push((w, ch.to_string())),
        }
    }
    let low = |k: usize| tokens[k].1.replace('\u{2019}', "'").to_lowercase();
    // The word right after token `k`, when only a space stands between.
    let after = |k: usize| if k + 2 < tokens.len() && tokens[k + 1].1 == " " { low(k + 2) } else { Default::default() };
    let before = |k: usize| if k >= 2 && tokens[k - 1].1 == " " { low(k - 2) } else { Default::default() };
    let his =
        |v: &str| VERBS.iter().find(|x| x.1 == v).map(|x| x.0).or_else(|| DOES.iter().find(|x| x.0 == v).map(|x| x.1));
    let mut out: Vec<String> = tokens.iter().map(|t| t.1.clone()).collect();
    for k in (0..tokens.len()).filter(|&k| tokens[k].0) {
        let (word, next) = (low(k), after(k));
        let mut verb: Option<&str> = None;
        let new = match word.as_str() {
            "you" => match his(&next).filter(|_| !TO_YOU.contains(&before(k).as_str())) {
                Some(v) => {
                    verb = Some(v);
                    "he"
                }
                None => "him",
            },
            "you're" => "he's",
            "you've" => "he has",
            "you'd" => "he'd",
            "you'll" => "he'll",
            "your" => "his",
            "he" => {
                verb = VERBS.iter().find(|x| x.0 == next).map(|x| x.1);
                "you"
            }
            "him" => "you",
            "his" if !next.is_empty() => "your",
            "he's" if DONE.contains(&next.as_str()) => "you've",
            "he's" => "you're",
            "he'd" => "you'd",
            "he'll" => "you'll",
            _ => continue,
        };
        out[k] =
            if word != tokens[k].1.replace('\u{2019}', "'") { crate::text::upper_first(new) } else { new.to_string() };
        if let Some(v) = verb {
            out[k + 2] = v.to_string();
        }
    }
    out.concat()
}

/// Swaps whole words (a contraction's "he" in "he's" too).
fn swap(text: &str, f: impl Fn(&str) -> Option<&'static str>) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut word = String::new();
    for ch in text.chars().chain(std::iter::once('\0')) {
        if ch.is_alphabetic() {
            word.push(ch);
            continue;
        }
        out.push_str(f(&word).unwrap_or(&word));
        word.clear();
        if ch != '\0' {
            out.push(ch);
        }
    }
    out
}
