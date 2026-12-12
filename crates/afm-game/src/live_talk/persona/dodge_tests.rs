//! A dodge with a head coach's respect (Cain 2026-12-12). His own running
//! back, asked by his new head coach whether he was looking at the portal,
//! said "The portal thing, I'd rather not get into right now", then "Can't
//! guarantee nothing, and you can't either", and the dodge came across as
//! disobedience. The roots: what he says when he won't tell was a flat
//! refusal for everyone, his stance on his own choice told him he didn't
//! owe the head coach an answer, and his respect said only that he could
//! disagree plainly. A college player still holds back and pushes back,
//! with the deference the college game gives a head coach.

use afm_engine::world::folk;
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::knows::{Answer, Known, Source, TellParts, Topic};
use afm_engine::world::folk::persona::talk::leverage::{self, Respect};
use afm_engine::world::folk::persona::telling;

use super::super::voice;
use super::tests::game;

#[test]
fn a_player_holds_back_from_his_head_coach_without_refusing_him() {
    let (mut g, _, him) = game("dodge", false);
    let w = g.world.as_ref().unwrap();
    let them = Them::Player(him);
    assert_eq!(leverage::respect(w, them), Respect::Deep);

    // Asked about himself, he isn't ready to say yet; about a teammate,
    // it's the teammate's to tell. Never "rather not get into it" or "ask
    // him yourself" to the head coach he respects.
    assert_eq!(telling::deflect_words(w, them, false), "He isn't ready to say yet.");
    assert_eq!(telling::deflect_words(w, them, true), "That's his to tell you.");

    // His respect says how he holds back and pushes back, and as one of
    // your own he never refuses you a question about himself.
    let words = leverage::respect_words(w, them);
    assert!(words.contains("you can disagree and say so plainly"), "{words}");
    assert!(words.contains("with the deference the college game gives a head coach"), "{words}");
    assert!(words.contains("never a flat refusal, a retort, his own words turned back on him"), "{words}");
    assert!(words.contains("Asked about yourself, you never refuse him the question"), "{words}");

    // The card's line, copied word for word, is said as himself.
    let card = "What the game decided you say this turn:\n- He isn't ready to say yet.\n";
    assert_eq!(
        voice::unparrot("He isn't ready to say yet, Coach.", card).as_deref(),
        Some("I'm not ready to say yet, Coach.")
    );

    // Asked about his own case or the portal, however guarded and however
    // often you ask, he never refuses his head coach the question: the
    // most he holds back is the rest past the safe half.
    assert!(leverage::answers_to_you(w, them));
    let w = g.world.as_mut().unwrap();
    let i = folk::person(w, him).unwrap();
    w.people[i].trust = 0.25;
    let w = g.world.as_ref().unwrap();
    for topic in [Topic::Case, Topic::Portal, Topic::Life] {
        let known = [Known {
            topic,
            about: None,
            from: Source::Himself,
            eye: 10.0,
            point: None,
            says: Vec::new(),
            words: "suspended for the 2025 season (a fight at a party)".into(),
            sure: 1.0,
            day: None,
        }];
        for pushed in 0..8u8 {
            let parts = TellParts { trust: 0.25, professionalism: 6.0, pushed, ..TellParts::default() };
            let told = telling::tell(w, them, &known, &parts);
            assert_ne!(told.answer, Answer::Deflects, "{topic:?} pushed {pushed}: {:?}", told.released);
        }
    }

    // Once the relationship has turned nasty his respect is worn, and so
    // is the way he dodges.
    let w = g.world.as_mut().unwrap();
    let i = folk::person(w, him).unwrap();
    w.people[i].trust = 0.1;
    assert_eq!(leverage::respect(w, them), Respect::Worn);
    assert!(!leverage::answers_to_you(w, them));
    assert_eq!(telling::deflect_words(w, them, false), "He'd rather not get into it.");
    assert_eq!(telling::deflect_words(w, them, true), "Ask him yourself.");
}
