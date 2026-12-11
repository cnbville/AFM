//! The one pronoun read (`world::pronoun`, Cain 2026-12-11: "screens use
//! masculine descriptions for female character"): a phrase written for a
//! man reads in a woman's words or in two people's, and only the
//! pronouns change.

use crate::world::pronoun::Pro;

#[test]
fn a_phrase_reads_in_her_words_and_in_theirs() {
    let tell = "He has a list in his jacket pocket. He doesn't take it out, but you can see it.";
    assert_eq!(Pro::HE.say(tell), tell);
    assert_eq!(Pro::SHE.say(tell), "She has a list in her jacket pocket. She doesn't take it out, but you can see it.");
    assert_eq!(Pro::SHE.say("You promised him that pass."), "You promised her that pass.");
    // Only the pronouns: man coverage stays man coverage.
    assert_eq!(Pro::SHE.say("He plays man coverage himself."), "She plays man coverage herself.");
    // His parents, as one: the verb after them follows.
    assert_eq!(
        Pro::THEY.say("He wants to know what he's told you and what he's after."),
        "They want to know what they've told you and what they're after."
    );
}

#[test]
fn the_words_for_her_are_her_own() {
    let (she, they) = (Pro::SHE, Pro::THEY);
    assert_eq!((she.he(), she.him(), she.his(), she.he_cap(), she.hes()), ("she", "her", "her", "She", "She's"));
    assert_eq!((she.man(), she.sir()), ("woman", "ma'am"));
    assert_eq!((they.he(), they.him(), they.his(), they.he_has(), they.s()), ("they", "them", "their", "they've", ""));
    assert_eq!((Pro::of_she(false), Pro::of_she(true)), (Pro::HE, Pro::SHE));
}
