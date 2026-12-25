//! Signing day's board (lane T5 of the seed 402 sanity check): the room the
//! screens design decided for signing day (`docs/design/screens.md`, topic
//! 9, "signing day hour by hour"). The day's first stop opens it at 7 AM
//! (`views::stopped`), and the film room and the calendar open it too. It
//! shows who signs today, the letters as they come in, who is still out,
//! and a call on each.
//!
//! The letters land when the world files them: the office hour's
//! compliance step (10 AM Eastern) signs the whole day's class at once
//! (`recruiting::signing_stage`), so every letter shows that moment on your
//! clock (`there::letters_at`), never an hour made up for it. Before then
//! your commits are due and a call can still move a target, since his case
//! is read when the letters land. After it, the board shows who signed, who
//! flipped, and who is still out: a man who waits for February or a late
//! day, or a target still deciding, each with his reason.
//!
//! Once the day is over the page keeps it: the class page (`results`), read
//! from what your desk kept that day (`front_office::signing_day`): who
//! signed, who held off and why, who you lost and why, and where the class
//! ranked. A high school's page reads its last signing day's letters.
//!
//! Every count and list comes from the engine's own readers: the class
//! (`counts::class`, `class_members`), the targets still out
//! (`counts::offers_out`), your high school's seniors still to sign
//! (`World::seniors_signing`) and the day's letters (`there::letters`).

use afm_engine::calendar::date_text;
use afm_engine::world::class_rank;
use afm_engine::world::counts::{self, InClass};
use afm_engine::world::folk::reach;
use afm_engine::world::front_office::college as fc;
use afm_engine::world::front_office::signing_day;
use afm_engine::world::scouting::film::there;
use afm_engine::world::{Person, Stage, World};
use serde_json::{Value, json};

use crate::lane_frontoffice::college::interest;
use crate::views::{self, TeamRef};
use crate::{Game, Reply};

pub fn call(game: &mut Game, cmd: &str, _args: &Value) -> Option<Reply> {
    match cmd {
        "signing_board" => Some(game.w().map(board)),
        _ => None,
    }
}

/// Which signing day today is: the early period's first day or February's
/// national signing day, by the words the calendar uses.
pub fn today(w: &World) -> Option<&'static str> {
    let y = &w.dates;
    if y.early_signing == Some(w.today) {
        Some("The early signing period")
    } else if there::signing_today(w) {
        Some("National signing day")
    } else {
        None
    }
}

fn board(w: &World) -> Value {
    let at = there::letters_at(w);
    let day = today(w);
    let mut v = json!({
        "seat": "none",
        "today": day,
        "next": fc::next_signing(w).filter(|_| day.is_none()).map(|(d, n)| json!({ "date": date_text(d), "name": n })),
        "opens": "7 AM",
        "letters_at": w.clock_of(at),
        "letters_in": day.is_some() && w.now() >= at,
    });
    match views::mine(w) {
        Some(TeamRef::College(j)) => {
            college(w, j, &mut v);
            v["results"] =
                json!(signing_day::days(w).filter(|d| d.date < w.today).map(|d| result(w, j, d)).collect::<Vec<_>>());
        }
        Some(TeamRef::HighSchool(h)) => {
            high_school(w, h, &mut v);
            v["results"] = json!(there::last_signing(w).map(|d| hs_result(w, d)).into_iter().collect::<Vec<_>>());
        }
        _ => {}
    }
    v
}

/// Where a commitment who held off, or was told no, stands since.
fn since(w: &World, j: usize, p: &Person) -> Value {
    let c = &p.cal;
    let (words, tone) = if let Some(s) = c.signed {
        if s.program == j {
            (format!("Signed {}", date_text(s.date)), "good")
        } else {
            (format!("Signed with {}", w.program_name(s.program)), "gold")
        }
    } else {
        match c.commit {
            Some((k, ..)) if k == j => ("Still committed".to_string(), ""),
            Some((k, ..)) => (format!("Now with {}", w.program_name(k)), "gold"),
            None => ("Uncommitted".to_string(), ""),
        }
    };
    json!({ "words": words, "tone": tone })
}

/// Why he chose another school, as your desk kept it.
fn lost_why(w: &World, id: u32, to: usize) -> Value {
    json!(signing_day::loss_to(w, id, to).map(|l| &l.why))
}

/// How many of the class's losses the page lists.
const LOST_ROWS: usize = 80;

/// The class page of a signing day gone by.
fn result(w: &World, j: usize, day: &signing_day::Day) -> Value {
    let who = |id: u32| w.person_at(id).map(|i| &w.people[i]);
    let row = |id: u32| who(id).map(|p| man(w, p));
    let mut signed: Vec<Value> = day
        .letters
        .iter()
        .filter(|l| l.ours)
        .filter_map(|l| {
            let mut r = row(l.id)?;
            r["flip"] = json!(l.flip);
            r["line"] = json!(l.line);
            r["today"] = json!(true);
            Some(r)
        })
        .collect();
    let n = signed.len();
    // Best first, in the letters' own order between equals.
    let best = |r: &Value| std::cmp::Reverse(r["stars"].as_u64().unwrap_or(0));
    signed.sort_by_key(best);
    // The rest of the class by then: the early period's men on February's
    // page.
    let mut before: Vec<usize> = counts::class_members(w, j, day.class)
        .into_iter()
        .filter(|m| m.1 != InClass::Committed && !m.2)
        .map(|m| m.0)
        .filter(|&i| w.people[i].cal.signed.is_none_or(|s| s.date < day.date))
        .collect();
    by_stars(w, &mut before);
    signed.extend(before.iter().map(|&i| {
        let p = &w.people[i];
        let mut r = man(w, p);
        r["on"] = json!(p.cal.signed.map_or("On campus".to_string(), |s| date_text(s.date)));
        r
    }));
    let held: Vec<Value> = (day.held.iter().map(|h| (h, false)))
        .chain(day.told.iter().map(|h| (h, true)))
        .map(|(h, told)| {
            // A senior nobody signed has left the game: his name is all
            // that's kept.
            let mut r = row(h.id).unwrap_or_else(|| json!({ "name": h.name, "pos": h.pos, "stars": 0 }));
            r["why"] = json!(h.why);
            r["told"] = json!(told);
            r["since"] = match who(h.id) {
                Some(p) => since(w, j, p),
                None => json!({ "words": "Never signed", "tone": "" }),
            };
            r
        })
        .collect();
    // Who you lost: the day's letters elsewhere first, then every man of
    // the class who chose another school before it. A man you only follow
    // (never offered) isn't one.
    let lost_that_day = |l: &&signing_day::Kept| !l.ours && signing_day::loss_to(w, l.id, l.to).is_some();
    let mut lost: Vec<Value> = day
        .letters
        .iter()
        .filter(lost_that_day)
        .filter_map(|l| {
            let mut r = row(l.id)?;
            r["to"] = json!(w.program_name(l.to));
            r["today"] = json!(true);
            r["why"] = lost_why(w, l.id, l.to);
            Some(r)
        })
        .collect();
    lost.sort_by_key(best);
    // Each man's last choice by that day.
    let mut last: std::collections::BTreeMap<u32, &signing_day::Loss> = Default::default();
    last.extend(signing_day::losses(w).filter(|l| l.date <= day.date).map(|l| (l.id, l)));
    last.retain(|&id, _| {
        who(id).is_some_and(|p| p.class_of == day.class && p.cal.signed.is_none_or(|s| s.program != j))
    });
    let flipped = last.values().filter(|l| l.kind == signing_day::Kind::Flipped).count();
    let mut earlier: Vec<&signing_day::Loss> =
        last.into_values().filter(|l| !day.letters.iter().any(|x| x.id == l.id)).collect();
    earlier.sort_by(|a, b| {
        let stars = |l: &signing_day::Loss| who(l.id).map_or(0, |p| p.stars);
        stars(b).cmp(&stars(a)).then(b.date.cmp(&a.date)).then(a.id.cmp(&b.id))
    });
    let lost_n = lost.len() + earlier.len();
    lost.extend(earlier.into_iter().filter_map(|l| {
        let mut r = row(l.id)?;
        r["to"] = json!(w.program_name(l.to));
        r["on"] = json!(date_text(l.date));
        r["why"] = json!(l.why);
        Some(r)
    }));
    lost.truncate(LOST_ROWS);
    json!({
        "date": date_text(day.date),
        "name": if day.date.month() == 12 { "The early signing period" } else { "National signing day" },
        "class": day.class,
        "signed_n": n,
        "signed": signed,
        "held": held,
        "held_n": day.held.len(),
        "told_n": day.told.len(),
        "lost": lost,
        "lost_n": lost_n,
        "flipped_n": flipped,
        "rank": { "n": day.rank.0, "of": day.rank.1, "conf": day.conf.0, "conf_of": day.conf.1,
            "conference": w.conference_name(&w.programs[j].conference) },
    })
}

/// A high school's last signing day: which of your players signed, and where.
fn hs_result(w: &World, d: afm_engine::calendar::Date) -> Value {
    let signed: Vec<Value> = there::letters_on(w, d)
        .into_iter()
        .map(|l| {
            let mut r = man(w, &w.people[l.i]);
            r["to"] = json!(w.program_name(l.program));
            r["flip"] = json!(l.flip);
            r["line"] = json!(l.line);
            r
        })
        .collect();
    json!({
        "date": date_text(d),
        "name": if d.month() == 12 { "The early signing period" } else { "National signing day" },
        "signed_n": signed.len(),
        "signed": signed,
    })
}

/// A recruit on the board: his name, spot, public stars, school and home.
fn man(w: &World, p: &Person) -> Value {
    let school = if p.stage == Stage::College {
        p.college.map(|c| w.program_name(c).to_string())
    } else {
        Some(w.school_name(p.hs).to_string())
    };
    json!({
        "id": p.player.id,
        "name": p.name,
        "pos": p.player.position.name(),
        "stars": p.stars,
        "school": school,
        "town": views::hometown(w, p),
    })
}

/// Whether you may call him now, and why not when you can't
/// (`reach::call_rule`: the day's contact rules and your calls so far).
fn call_state(w: &World, id: u32) -> Value {
    match reach::call_rule(w, id) {
        Ok(_) => json!({ "ok": true }),
        Err(why) => json!({ "ok": false, "why": why }),
    }
}

/// Today's letters for your room, each at the moment compliance filed it.
fn letters(w: &World) -> Vec<Value> {
    let at = w.clock_of(there::letters_at(w));
    there::letters(w)
        .into_iter()
        .map(|l| {
            let mut r = man(w, &w.people[l.i]);
            r["to"] = json!(w.program_name(l.program));
            r["to_id"] = json!(l.program);
            r["ours"] = json!(l.ours);
            r["flip"] = json!(l.flip);
            r["line"] = json!(l.line);
            r["time"] = json!(at);
            r["why"] = if l.ours { Value::Null } else { lost_why(w, w.people[l.i].player.id, l.program) };
            r
        })
        .collect()
}

/// Best first: public stars, then the name.
fn by_stars(w: &World, v: &mut [usize]) {
    v.sort_by(|&a, &b| {
        let (p, q) = (&w.people[a], &w.people[b]);
        q.stars.cmp(&p.stars).then_with(|| p.name.cmp(&q.name))
    });
}

fn college(w: &World, j: usize, v: &mut Value) {
    let year = fc::next_class(w);
    let class = counts::class(w, j, year);
    let left = counts::left_of(&fc::outlook(w, j), &class);
    let members = counts::class_members(w, j, year);
    // Your commits on scholarship still to sign (a preferred walk-on signs
    // no paper), and the class already signed (on campus early included).
    let mut due: Vec<usize> = members.iter().filter(|m| m.1 == InClass::Committed && !m.2).map(|m| m.0).collect();
    let mut signed: Vec<usize> = members.iter().filter(|m| m.1 != InClass::Committed && !m.2).map(|m| m.0).collect();
    let walk_ons = members.iter().filter(|m| m.2).count();
    let mut out = counts::offers_out(w, j, year);
    by_stars(w, &mut due);
    by_stars(w, &mut signed);
    by_stars(w, &mut out);
    let today = w.today;
    let public = class_rank::place(w, &class_rank::scores(w, year), j);
    v["seat"] = json!("college");
    v["school"] = json!(w.program_name(j));
    v["year"] = json!(year);
    v["class"] = crate::counts::class_json(&class);
    v["left"] = json!(left.words());
    v["walk_ons"] = json!(walk_ons);
    v["rank"] = json!({ "n": public.rank, "of": public.of, "conf": public.conf_rank, "conf_of": public.conf_of,
        "conference": w.conference_name(&w.programs[j].conference) });
    // The commitments the class has no place for (J16).
    let over = afm_engine::world::front_office::class_places::over(w);
    // Once the letters are in, why each man still due held off.
    let held = signing_day::days(w).find(|d| d.date == today).map_or(&[][..], |d| &d.held);
    v["due"] = json!(
        due.iter()
            .map(|&i| {
                let p = &w.people[i];
                let mut r = man(w, p);
                r["no_place"] = json!(over.contains(&p.player.id));
                r["why"] = json!(held.iter().find(|h| h.id == p.player.id).map(|h| &h.why));
                r["call"] = call_state(w, p.player.id);
                // Under the academic line today (lane J17).
                r["cant_sign"] = json!(fc::short_of_line(w, j, i));
                r
            })
            .collect::<Vec<_>>()
    );
    v["signed"] = json!(
        signed
            .iter()
            .map(|&i| {
                let p = &w.people[i];
                let mut r = man(w, p);
                let s = p.cal.signed;
                r["today"] = json!(s.is_some_and(|s| s.date == today));
                r["on"] = json!(s.map(|s| date_text(s.date)));
                r["campus"] = json!(p.stage == Stage::College);
                r
            })
            .collect::<Vec<_>>()
    );
    v["out"] = json!(
        out.iter()
            .map(|&i| {
                let p = &w.people[i];
                let mut r = man(w, p);
                // Your staff's read of where he leans, as the board reads it.
                let it = interest(w, j, i, true);
                r["lean"] = json!(it.words);
                r["tone"] = json!(it.tone);
                r["leader"] = json!(it.leader.map(|c| w.program_name(c).to_string()));
                r["committed_to"] = json!(p.cal.commit.map(|c| w.program_name(c.0).to_string()));
                r["call"] = call_state(w, p.player.id);
                r["cant_sign"] = json!(fc::short_of_line(w, j, i));
                r
            })
            .collect::<Vec<_>>()
    );
    v["letters"] = json!(letters(w));
}

fn high_school(w: &World, h: usize, v: &mut Value) {
    let mut due = w.seniors_signing();
    by_stars(w, &mut due);
    v["seat"] = json!("hs");
    v["school"] = json!(w.school_name(h));
    v["due"] = json!(
        due.iter()
            .map(|&i| {
                let p = &w.people[i];
                let mut r = man(w, p);
                r["offers"] = json!(views::offers_of(p).len());
                r["committed_to"] = json!(p.cal.commit.map(|c| w.program_name(c.0).to_string()));
                r
            })
            .collect::<Vec<_>>()
    );
    v["letters"] = json!(letters(w));
}
