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

/// A line to a man about himself reads the other way round on your screens
/// (`turn`): the verb follows, the one it's done to is "him", and someone
/// else's "himself" and "his" stay.
#[test]
fn a_line_to_him_turns_round_for_your_screens() {
    use crate::world::pronoun::turn;
    for (his, yours) in [
        ("you're a starter: with the ones in practice", "he's a starter: with the ones in practice"),
        ("you've lost faith in him", "he has lost faith in you"),
        (
            "he's under pressure to win now, and he needs you on the field",
            "you're under pressure to win now, and you need him on the field",
        ),
        (
            "he's under pressure to win now: he'll play whoever gives him the best chance",
            "you're under pressure to win now: you'll play whoever gives you the best chance",
        ),
        ("you miss home, so leaving wouldn't scare you", "he misses home, so leaving wouldn't scare him"),
        ("few schools would come after you right now", "few schools would come after him right now"),
        (
            "12 of the players would follow you anywhere: losing you would hit them hard",
            "12 of the players would follow him anywhere: losing him would hit them hard",
        ),
        (
            "your deal ends after this season, so letting you go costs him nothing",
            "his deal ends after this season, so letting him go costs you nothing",
        ),
        (
            "you have 3 seasons left on your deal, and letting you go means paying out a good part of it",
            "he has 3 seasons left on his deal, and letting him go means paying out a good part of it",
        ),
        (
            "Will Hess on his staff could run the defense himself",
            "Will Hess on your staff could run the defense himself",
        ),
        (
            "your family's roots are here, and you don't want to move them",
            "his family's roots are here, and he doesn't want to move them",
        ),
        (
            "your deal ends after this season, and the market won't pay you what you make now",
            "his deal ends after this season, and the market won't pay him what he makes now",
        ),
        ("you're paid less here than players like you get", "he's paid less here than players like him get"),
        (
            "you won a starting job in the last month, and Ray Cole lost his",
            "he won a starting job in the last month, and Ray Cole lost his",
        ),
        (
            "FBS schools would start you if you went into the portal, with one season left to play",
            "FBS schools would start him if he went into the portal, with one season left to play",
        ),
        (
            "college coaches ask him about you, and his word carries with them",
            "college coaches ask you about him, and your word carries with them",
        ),
        (
            "4 of the class's commits came here through you, and they could waver if you go",
            "4 of the class's commits came here through him, and they could waver if he goes",
        ),
        (
            "this season he's 4-2, on course to miss the 8 wins he was set",
            "this season you're 4-2, on course to miss the 8 wins you were set",
        ),
        (
            "he hasn't coached a game here yet: far too soon to judge him on results",
            "you haven't coached a game here yet: far too soon to judge you on results",
        ),
        (
            "you didn't hire him: you came in after he did, and the next head coach would be your own hire",
            "he didn't hire you: he came in after you did, and the next head coach would be his own hire",
        ),
        (
            "no coach you could get for this job is a hotter name than him",
            "no coach he could get for this job is a hotter name than you",
        ),
        ("he has 3 seasons left on a deal you'd owe in full", "you have 3 seasons left on a deal he'd owe in full"),
        ("the team is 23-6 since you took the job", "the team is 23-6 since he took the job"),
        ("your family can see you play", "his family can see him play"),
        ("you'd bring Ray Cole with you", "he'd bring Ray Cole with him"),
    ] {
        assert_eq!(turn(his), yours);
    }
}
