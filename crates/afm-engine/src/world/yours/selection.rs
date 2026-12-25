//! The day your team's postseason is picked, told once: the committee's
//! field for your division, and the bowls with it at the FBS. Its words
//! stop the clock and its letter says the seed, the round, the day, the
//! place and who you meet or wait for, all from the one read of the
//! postseason (`world::postseason`), so a bye is told as one at every
//! level and a miss is told too.
//!
//! Proposed, not confirmed: a miss stops the clock for a team with the
//! wins for a bowl, which had a call to wait for; any other team's is a
//! letter only.

use super::{From, Group, Letter, News, Weight};
use crate::calendar::{Date, Moment, rules};
use crate::world::data::Division;
use crate::world::folk::Team;
use crate::world::postseason::{Stage, celebration};
use crate::world::{World, season_page as sp};

/// "No. 5 Ohio State", or the school alone, with its link: the latest poll
/// out by today.
fn ranked(w: &World, t: usize) -> String {
    let polls = w.college.as_ref().map_or(&[][..], |c| &c.polls);
    let name = Team::College(t).link(w);
    match sp::rank_in(sp::poll_at(polls, w.today, w.year), t).filter(|&k| k <= 25) {
        Some(k) => format!("No. {k} {name}"),
        None => name,
    }
}

/// Where a game is, in a sentence.
fn at(ground: &str) -> String {
    match ground {
        "Home" => "at our place".into(),
        "Away" => "at theirs".into(),
        "Neutral site" => "at a neutral site".into(),
        p => format!("at {p}"),
    }
}

/// Your college team's word from its selection day, from the day its field
/// is set until that field's first game. None once it is told.
pub fn news(w: &World, p: usize) -> Option<News> {
    let cs = w.college.as_ref()?;
    let key = format!("selection:{}", cs.year);
    if w.career.as_ref()?.yours.news.iter().any(|n| n.key == key) {
        return None;
    }
    let division = w.programs[p].division;
    let conf = w.programs[p].conference.as_str();
    let state = division == Division::JUCO && rules::cccaa_region(conf).is_some();
    let first: Date = cs
        .brackets
        .iter()
        .find(|b| b.division == division && b.state == state)
        .and_then(|b| b.dates.first()?.iter().min().copied())?;
    if w.today >= first {
        return None;
    }
    let when = |d: Date, k: (u16, u16)| w.when_text(Moment::at(d, k.0, k.1));
    let seed = w.playoff_seed(p);
    let game = w
        .college_fixtures_in(Some(p), false)
        .into_iter()
        .filter(|g| g.score.is_none() && !g.cancelled && matches!(g.stage, Stage::Bowl | Stage::Playoff | Stage::Title))
        .min_by_key(|g| g.date);
    let road = w.playoff_road(p);
    let (from, line, body, weight);
    if let Some(g) = &game {
        let opp = if g.home == p { g.away } else { g.home };
        let name = g.name.clone().unwrap_or_else(|| "a postseason game".into());
        line = match seed {
            Some(s) => format!("Selection day: we are the No. {s} seed and play {} in the {name}", w.program_name(opp)),
            None => format!("Selection day: we are in the {name} against {}", w.program_name(opp)),
        };
        body = vec![
            match seed {
                Some(s) => format!("The committee made us the No. {s} seed."),
                None => format!("We have a place in the {name}. The call came this morning."),
            },
            format!(
                "We play {} in the {name} on {}, {}. We go in as {}.",
                ranked(w, opp),
                when(g.date, g.kickoff),
                at(&g.ground(p)),
                ranked(w, p),
            ),
            "Practice time for the postseason is yours to plan. Enjoy the week.".into(),
        ];
        (from, weight) = (From::Boss, Weight::Stop);
    } else if let Some(r) = &road {
        line = format!("Selection day: we are the No. {} seed, with a bye in the first round", r.seed);
        let place = r.ground().map_or_else(String::new, |g| format!(", {}", at(&g)));
        let meets = match (r.opponent(w), r.known) {
            (Some(o), Some(d)) => format!("We meet {o}, who play on {}.", crate::calendar::day_text(d)),
            (Some(o), None) => format!("We meet {o}."),
            _ => "Who we meet is settled in the round before.".into(),
        };
        body = vec![
            format!("The committee made us the No. {} seed, and that comes with a bye in the first round.", r.seed),
            format!("We open in the {} on {}{place}. {meets}", r.name, when(r.date, r.kickoff)),
            "Practice time until then is yours to plan. Enjoy the week.".into(),
        ];
        (from, weight) = (From::Boss, Weight::Stop);
    } else if let Some((_, last)) = w.programs[p].waiting.filter(|x| (x.0..=x.1).contains(&cs.year)) {
        line = "Selection day: we are still in our move between levels".into();
        body = vec![
            format!(
                "A school that changes level plays its first seasons there without a postseason. Ours is open to us from {}.",
                last + 1
            ),
            "Our season is over. The staff turns to next year's roster and recruiting.".into(),
        ];
        (from, weight) = (From::Boss, Weight::Letter);
    } else if cs.banned.get(p).copied().unwrap_or(false) {
        line = "Selection day: a postseason ban stands".into();
        body = vec![
            "Our postseason ban stands, so there is no bowl or playoff place for us this year. Our compliance office has the terms.".into(),
        ];
        (from, weight) = (From::Boss, Weight::Letter);
    } else if celebration(w, cs, p) {
        line = "Selection day: our title sends us to the Celebration Bowl".into();
        body = vec![format!(
            "As {} champions we play in the Celebration Bowl in Atlanta on {}, not in the FCS playoff. It is the SWAC's champion against the MEAC's.",
            w.conference_name(conf),
            crate::calendar::day_text(w.dates.bowl_season.0),
        )];
        (from, weight) = (From::Boss, Weight::Stop);
    } else {
        let what = if division == Division::FBS { "no bowl or playoff place" } else { "no playoff place" };
        line = format!("Selection day: {what} for us this year");
        let why = if rules::sits_out(division, conf, false, cs.year) {
            format!("The {} plays for its own title and sends no team to the playoff.", w.conference_name(conf))
        } else if division == Division::FBS {
            "The committee and the bowls have picked, and we are not in a game.".into()
        } else {
            let field = cs.brackets.iter().find(|b| b.division == division && b.state == state);
            format!(
                "The {} playoff field is set, {} teams, and we are not in it.",
                if state { "California community college" } else { division.name() },
                field.map_or(0, |b| b.seed.len())
            )
        };
        body = vec![why, "Our season is over. The staff turns to next year's roster and recruiting.".into()];
        let hoped = cs.results.get(p).is_some_and(|r| r.wins >= crate::world::folk::standing::BOWL_WINS);
        (from, weight) = (From::Staff, if hoped { Weight::Stop } else { Weight::Letter });
    }
    let coach = w.career.as_ref().and_then(|c| w.coaches.get(c.coach)).map_or("", |c| c.name.as_str());
    let mut letter = vec![format!("Coach {},", coach.split_whitespace().last().unwrap_or(""))];
    letter.extend(body.iter().cloned());
    Some(
        News::new(w, key, Group::Results, line)
            .note(body[..body.len().min(2)].join(" "))
            .weight(weight)
            .letter(Letter { from, subject: String::new(), body: letter }),
    )
}

/// Your bowl changed after your letter went out: the team you were to play
/// stayed home and another plays you, or a team turned its bowl down and
/// the place is yours. Told once; none while the first word is still to
/// come, which says the bowl as it now is.
pub fn late(w: &World, p: usize) -> Option<News> {
    let cs = w.college.as_ref()?;
    let told = |key: &str| w.career.as_ref().is_some_and(|c| c.yours.news.iter().any(|n| n.key == key));
    let x = crate::world::bowls::changed(cs, p)?;
    let key = format!("selection-late:{}", cs.year);
    if !told(&format!("selection:{}", cs.year)) || told(&key) {
        return None;
    }
    let g = w
        .college_fixtures_in(Some(p), false)
        .into_iter()
        .find(|g| g.score.is_none() && !g.cancelled && g.stage == Stage::Bowl)?;
    let name = g.name.clone().unwrap_or_else(|| "bowl".into());
    let when = w.when_text(Moment::at(g.date, g.kickoff.0, g.kickoff.1));
    let gone = x.team as usize;
    let (line, body, weight) = if x.by as usize == p {
        let opp = x.against as usize;
        (
            format!("A place opened: we play {} in the {name}", w.program_name(opp)),
            format!(
                "{} turned the {name} down and the place is ours. We play {} on {when}, {}.",
                ranked(w, gone),
                ranked(w, opp),
                at(&g.ground(p)),
            ),
            Weight::Stop,
        )
    } else {
        let opp = x.by as usize;
        (
            format!("We play {} in the {name}, not {}", w.program_name(opp), w.program_name(gone)),
            format!(
                "{} turned the {name} down. {} takes its place, so that is who we play on {when}.",
                ranked(w, gone),
                ranked(w, opp),
            ),
            Weight::Letter,
        )
    };
    let coach = w.career.as_ref().and_then(|c| w.coaches.get(c.coach)).map_or("", |c| c.name.as_str());
    let letter = vec![
        format!("Coach {},", coach.split_whitespace().last().unwrap_or("")),
        body.clone(),
        "Practice time for the bowl is yours to plan.".into(),
    ];
    Some(News::new(w, key, Group::Results, line).note(body).weight(weight).letter(Letter {
        from: From::Boss,
        subject: String::new(),
        body: letter,
    }))
}
