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
//! day, or a target still deciding.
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
        Some(TeamRef::College(j)) => college(w, j, &mut v),
        Some(TeamRef::HighSchool(h)) => high_school(w, h, &mut v),
        _ => {}
    }
    v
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
    v["due"] = json!(
        due.iter()
            .map(|&i| {
                let p = &w.people[i];
                let mut r = man(w, p);
                r["no_place"] = json!(over.contains(&p.player.id));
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
