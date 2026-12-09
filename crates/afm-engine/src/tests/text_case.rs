//! Capitals in joined text (sanity check seed 402, O5): one helper moves
//! text between a line's start and its inside, and a name never loses its
//! capitals on the way.

use crate::text::{Bit, PROPER, line, lower, lower_first, upper_first};

#[test]
fn a_line_starts_with_a_capital_and_a_name_keeps_its_own() {
    assert_eq!(upper_first("win nine games"), "Win nine games");
    assert_eq!(upper_first("McCoy"), "McCoy");
    assert_eq!(upper_first(""), "");
    assert_eq!(upper_first("éclair"), "Éclair");
}

#[test]
fn a_phrase_inside_a_line_lowers_its_first_word_but_never_a_name() {
    // The game's own words.
    assert_eq!(lower_first("Win nine games"), "win nine games");
    assert_eq!(lower_first("Will he stay?"), "will he stay?");
    assert_eq!(lower_first("Today's practice ran long"), "today's practice ran long");
    assert_eq!(lower_first("A top-25 national class"), "a top-25 national class");
    assert_eq!(lower_first("  Plays at Lincoln"), "  plays at Lincoln");
    // Names by their shape, the game's proper names and a person's name.
    assert_eq!(lower_first("NFL teams call"), "NFL teams call");
    assert_eq!(lower_first("QB room"), "QB room");
    assert_eq!(lower_first("McCoy signed"), "McCoy signed");
    assert_eq!(lower_first("All-American honors"), "All-American honors");
    assert_eq!(lower_first("I want to play"), "I want to play");
    assert_eq!(lower_first("I'm staying"), "I'm staying");
    assert_eq!(lower_first("Thanksgiving at your house"), "Thanksgiving at your house");
    assert_eq!(lower_first("Super Bowl week"), "Super Bowl week");
    assert_eq!(
        lower_first("Alabama's head coach will be gone in a year."),
        "Alabama's head coach will be gone in a year."
    );
    assert_eq!(lower_first("Will Smith signed"), "Will Smith signed");
    assert_eq!(lower_first("Marcus Jones is close"), "Marcus Jones is close");
    assert_eq!(lower_first("Beat Alabama"), "beat Alabama");
}

#[test]
fn a_label_inside_a_line_lowers_every_word_but_names() {
    assert_eq!(lower("Hamstring strain"), "hamstring strain");
    assert_eq!(lower("Defensive Coordinator"), "defensive coordinator");
    assert_eq!(lower("ACL tear"), "ACL tear");
    assert_eq!(lower("Torn ACL"), "torn ACL");
    assert_eq!(lower("JV"), "JV");
    assert_eq!(lower("QB"), "QB");
    assert_eq!(lower("FBS starter"), "FBS starter");
    assert_eq!(lower("AP"), "AP");
    assert_eq!(lower("Super Bowl"), "Super Bowl");
    assert_eq!(lower("Wild Card"), "wild card");
    assert_eq!(lower("English"), "English");
    assert_eq!(lower("West Coast offense"), "West Coast offense");
    assert_eq!(lower("Pre-Snap Read"), "pre-snap read");
    assert_eq!(lower("All-American"), "All-American");
    assert_eq!(lower("Pac-12 title"), "Pac-12 title");
    assert_eq!(lower("Sat 4 Oct"), "Sat 4 Oct");
    assert_eq!(lower("Sat out the year"), "sat out the year");
    assert_eq!(lower("May stay"), "may stay");
    assert_eq!(lower("Due 4 May"), "due 4 May");
    assert_eq!(lower("X receiver"), "X receiver");
    assert_eq!(lower("A gap"), "a gap");
    assert_eq!(lower("Strong  Arm"), "strong  arm");
    assert_eq!(lower(""), "");
}

#[test]
fn a_marked_name_never_loses_its_capital() {
    use Bit::{Name, Words};
    // The bug this lane found: a rival's claim opens with a school's name
    // and was lowered whole ("Georgia's coach told us alabama's ...").
    let claim = "Alabama will bury him on the depth chart.";
    assert_eq!(
        line(&[Name("Georgia"), Words("'s coach told us "), Name(claim)]),
        "Georgia's coach told us Alabama will bury him on the depth chart."
    );
    assert_eq!(line(&[Words("still your call: "), Words("Sign him")]), "Still your call: sign him");
    assert_eq!(line(&[Name("eBay"), Words(" is buying")]), "eBay is buying");
}

#[test]
fn every_proper_name_survives_both_ways() {
    for p in PROPER {
        assert_eq!(lower(p), *p, "{p}");
        assert_eq!(lower_first(p), *p, "{p}");
        assert_eq!(lower(&format!("Won the {p} game")), format!("won the {p} game"), "{p}");
    }
}

/// Every `.rs` file under `dir`.
fn sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n != "target") {
                sources(&p, out);
            }
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// No file keeps its own way of changing a capital: the first letter goes
/// up or down through `crate::text`, and no line's text is lowered whole
/// (`.to_lowercase()` in a `format!`), which takes the capitals off every
/// name in it. A lowered Debug name is a key, not text; a line that lowers
/// text only to match it says so with a `// text:` note.
#[test]
fn capitals_change_only_through_the_one_helper() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let mut files = Vec::new();
    for c in std::fs::read_dir(&crates).unwrap().flatten() {
        sources(&c.path().join("src"), &mut files);
    }
    assert!(files.len() > 500, "found the sources ({})", files.len());
    let first_letter = [
        "to_uppercase().collect::<String>() +",
        "to_uppercase().chain(",
        "to_lowercase().collect::<String>() +",
        "to_lowercase().chain(",
        "[..1].to_uppercase()",
        "[..1].to_lowercase()",
    ];
    let mut found = Vec::new();
    for f in &files {
        let name = f.strip_prefix(&crates).unwrap().to_string_lossy().replace('\\', "/");
        // Tests lower text to compare it; the helper is the one place.
        if name == "afm-engine/src/text.rs" || name.contains("/tests/") || name.ends_with("tests.rs") {
            continue;
        }
        let src = std::fs::read_to_string(f).unwrap();
        for (k, l) in src.lines().enumerate() {
            let code = l.trim_start();
            if code.starts_with("//") || l.contains("// text:") {
                continue;
            }
            let one = first_letter.iter().any(|p| code.contains(p))
                || ((code.contains("get(..1)") || code.contains("get(0..1)")) && code.contains("case"));
            let whole = code.contains("format!(")
                && code.contains(".to_lowercase()")
                && !code.contains(":?}\").to_lowercase()")
                && !code.contains(":?}\", ");
            if one || whole {
                found.push(format!("{name}:{}: {}", k + 1, code));
            }
        }
    }
    assert!(
        found.is_empty(),
        "change a capital with crate::text (upper_first, lower_first, lower, line):\n{}",
        found.join("\n")
    );
}
