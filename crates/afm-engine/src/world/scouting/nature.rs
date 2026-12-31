//! Who he is, in two lines (Cain, 26 December 2026): how hard he plays when
//! the ball isn't his, which his film shows, and how he works in the week,
//! which it never does. Two men with one grade can be two different men, and
//! only somebody who has been around him can say which. Both lines speak in
//! words, with how sure your staff is, and say so when nobody knows yet.
//!
//! What a big contract would do to him isn't here on purpose: only a coach's
//! Judging Character may say that (`training::deals::would_do`).

use super::Kind;
use super::file::{self, Evidence, FileRead, Reader, Shade, WORK};
use super::film::words;
use super::lines;
use crate::attributes::Attr;
use crate::positions::Position;
use crate::world::{Person, World};

/// One of the two lines.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// What your staff says of him, or None while nobody knows.
    pub said: Option<&'static str>,
    /// 1 good, 0 ordinary, -1 a worry.
    pub tone: i8,
    /// "sure", "fairly sure" or "unsure".
    pub sure: &'static str,
    /// Who or what it comes from, and how that source runs.
    pub source: String,
    pub shade: Shade,
}

impl Line {
    fn nobody() -> Line {
        Line { said: None, tone: 0, sure: "", source: String::new(), shade: Shade::True }
    }
}

/// The two lines of a file.
#[derive(Clone, Debug, PartialEq)]
pub struct Nature {
    /// Away from the ball: his effort when the play goes somewhere else.
    pub ball: Line,
    /// In the week: his work from Monday to Friday.
    pub week: Line,
}

/// The two lines as your staff reads him today, from its file on him
/// (`readers::read`).
pub fn read(w: &World, p: &Person, key: u64, readers: &[Reader], looks: &[Evidence], f: &FileRead) -> Nature {
    let yours = crate::world::chemistry::yours(w, p);
    let written: Vec<Kind> =
        looks.iter().filter(|l| readers[l.reader].written(l, p.player.id, w.today)).map(|l| l.kind).collect();
    Nature { ball: ball(w, p, yours, &written, f), week: week(p, yours, key, looks, f) }
}

/// Whether a man's film shows him when the ball is somebody else's: a
/// kicker's, a punter's and a snapper's is his own few plays.
pub fn on_film(pos: Position) -> bool {
    !matches!(pos, Position::K | Position::P | Position::LS)
}

fn tone(band: usize) -> i8 {
    match band {
        0 | 1 => -1,
        2 => 0,
        _ => 1,
    }
}

fn ball(w: &World, p: &Person, yours: bool, looks: &[Kind], f: &FileRead) -> Line {
    let r = &f.attrs[Attr::Motor.index()];
    let pos = p.player.position;
    if !r.seen || !on_film(pos) {
        return Line::nobody();
    }
    let sure = file::sure_words(r.sd);
    let band = words::band_at(super::usual::over_usual(w, p, f.now.0, Attr::Motor, r.centre));
    let said = if sure == "unsure" { first_look(band) } else { away(pos)[band] };
    let films = looks.iter().filter(|k| k.family() == super::FAMILY_FILM && **k != Kind::Numbers).count();
    let source = if yours {
        "You see it every week".to_string()
    } else {
        match films {
            0 if looks.iter().any(|k| k.watched()) => "From seeing him in person".to_string(),
            0 => "From what his coaches say: nobody has watched him".to_string(),
            1 => "From one look at his film".to_string(),
            n => format!("From {n} looks at his film"),
        }
    };
    Line { said: Some(said), tone: tone(band), sure, source, shade: Shade::True }
}

/// What he does when the play goes somewhere else, worst to best.
fn away(pos: Position) -> [&'static str; 5] {
    use Position::*;
    match pos {
        WR | TE => [
            "Jogs his routes when the ball isn't coming, and leaves his blocks early.",
            "Eases off when the play isn't for him.",
            "Does his part when the ball goes somewhere else.",
            "Runs his routes hard even when the ball isn't coming.",
            "Full speed on every route, ball or no ball, and he blocks to the whistle.",
        ],
        RB => [
            "His play is over once somebody else has the ball.",
            "Eases off when he isn't getting it.",
            "Does his part when the ball goes somewhere else.",
            "Works without the ball: sells his fakes and gets out on his routes.",
            "Carries out every fake, then goes and finds somebody to block.",
        ],
        OT | IOL => [
            "Stands and watches once the ball is past him.",
            "Lets up when the run goes the other way.",
            "Blocks his man and leaves it there.",
            "Finishes his blocks when the run goes the other way too.",
            "Blocks to the whistle, then runs downfield to find another man.",
        ],
        QB => [
            "Turns into a spectator once the ball is out of his hands.",
            "Goes through the motions after a handoff.",
            "Does what the play asks after a handoff.",
            "Carries out his fakes and stays in the play.",
            "Sells every fake, and he's the one running a man down after a turnover.",
        ],
        _ => [
            "Gives up on plays that go the other way.",
            "Slows down when the play goes away from him.",
            "Gets to the pile when the play is near.",
            "Keeps running when the play goes away from him.",
            "Chases everything: he shows up in plays on the far side of the field.",
        ],
    }
}

/// The same from too little to be sure.
fn first_look(band: usize) -> &'static str {
    match tone(band) {
        1 => "Seems to play hard without the ball, from the little they've seen.",
        0 => "Nothing stands out yet when the ball goes somewhere else.",
        _ => "Seems to ease off without the ball, from the little they've seen.",
    }
}

fn week(p: &Person, yours: bool, key: u64, looks: &[Evidence], f: &FileRead) -> Line {
    let t = &f.traits[WORK];
    if !t.seen {
        return Line::nobody();
    }
    let sure = file::sure_words(t.sd * 1.6);
    let band = lines::trait_band(t.centre);
    let said = if sure == "unsure" {
        match tone(band) {
            1 => "The first word is that he works hard.",
            0 => "Nothing stands out yet, good or bad.",
            _ => "The first word is that he may need a push.",
        }
    } else {
        [
            "The work gets done when somebody stands over him.",
            "Needs a push to get his work in.",
            "Does what's asked of him, and not much more.",
            "Works hard: he does more than he's asked.",
            "First in, last out, and nobody has to ask him.",
        ][band]
    };
    if yours {
        let source = "You see it every week".to_string();
        return Line { said: Some(said), tone: tone(band), sure, source, shade: Shade::True };
    }
    // The look that says the most of it. In your own interviews and calls the
    // file has no look to point at.
    let main = looks.get(t.main).filter(|l| file::week_sees(l.kind).is_some());
    let (source, shade) = match main.map(|l| l.kind) {
        Some(Kind::Interview | Kind::Visit | Kind::LocalDay) => {
            ("From talking to him: his own word".into(), Shade::True)
        }
        Some(kind) => {
            let (who, shade) = lines::note_source(kind, p.stage, key, p.player.id as u64 ^ WORK as u64);
            (format!("From {who}"), shade)
        }
        None => ("From what you were told when you asked".into(), Shade::True),
    };
    Line { said: Some(said), tone: tone(band), sure, source, shade }
}
