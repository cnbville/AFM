//! The league office (infractions lane IF8, `docs/design/infractions.md`,
//! IN11): a lead on a club looked into and ruled by its policy, the picks
//! off the draft board, the fines, a head coach off his sideline, the
//! commissioner's appeal, bets and personal conduct, and your own part as an
//! NFL head coach.

use crate::calendar::Date;
use crate::calendar::infractions::{Body, RuleId, rule};
use crate::world::folk::Team;
use crate::world::folk::persona::knows::Topic;
use crate::world::folk::scene::{self, Kind, PickKind};
use crate::world::infractions::case::{self, Stage};
use crate::world::infractions::club_seat as seat_;
use crate::world::infractions::{
    self as inf, Aide, Channel, Forum, Org, Part, Party, Penalty, Verdict, knowers, league, sitting, yours,
};
use crate::world::people::Trouble;
use crate::world::pro::trades;
use crate::world::{Stage as Life, World, finance};

/// The tiny world at an NFL seat, its books drawn and the desks started.
fn world() -> World {
    let mut w = super::legacy::seat("nfl");
    w.recording = true;
    finance::ensure(&mut w);
    case::day(&mut w);
    w
}

fn mine(w: &World) -> usize {
    match Team::seat(w) {
        Some(Team::Nfl(t)) => t,
        _ => panic!("an NFL seat"),
    }
}

/// Another club with a head coach.
fn other(w: &World) -> usize {
    let t0 = mine(w);
    crate::world::franchise::active_teams_in(w, w.year)
        .into_iter()
        .find(|&t| t != t0 && w.nfl[t].head_coach.is_some())
        .expect("another club")
}

fn pro(w: &World, k: usize) -> u32 {
    let ids: Vec<u32> = w.people.iter().filter(|p| p.stage == Life::Pro).map(|p| p.player.id).collect();
    ids[k % ids.len()]
}

/// An act at a club, its head coach answering for it.
fn broke(w: &mut World, t: usize, r: RuleId, by: Party, what: &str) -> u32 {
    let mut a = inf::Act::new(w, r, Org::Club(t), by);
    a.head = w.nfl[t].head_coach;
    a.what.push(what.into());
    if r == RuleId::NflTampering {
        a.other = Some(Party::Player(pro(w, t)));
    }
    inf::act(w, a)
}

/// A lead on the act the league takes up, told by who did it.
fn held(w: &mut World, act: u32, channel: Channel) -> u32 {
    let by = w.infractions.acts[act as usize].by;
    loop {
        knowers::lead(w, act, channel, Some((by, Part::Did)));
        let n = w.infractions.leads.len() - 1;
        if knowers::taken_up(w, n, &w.infractions.leads[n]) {
            break;
        }
    }
    run(w, 1);
    w.infractions.acts[act as usize].case.expect("the league looks into it")
}

fn run(w: &mut World, days: i32) {
    for _ in 0..days {
        w.today = w.today.add(1);
        case::day(w);
    }
}

/// Runs until the case is decided or closed; whether it was ruled.
fn ruled(w: &mut World, c: u32) -> bool {
    let d = w.today;
    while !matches!(steps(w, c).stage, Stage::Decided | Stage::Closed) {
        run(w, 1);
        assert!(d.days_to(w.today) < 400, "the league rules within a year");
    }
    steps(w, c).stage == Stage::Decided
}

fn steps(w: &World, c: u32) -> &case::Steps {
    w.infractions.cases[c as usize].steps.as_deref().expect("a desk's case")
}

fn scenes(w: &World, b: u64) -> Vec<u32> {
    w.folk.scenes.iter().filter(|s| s.kind == Kind::Compliance && s.b == b && !s.done).map(|s| s.id).collect()
}

fn codes(w: &World, id: u32) -> Vec<u32> {
    w.folk.scenes.iter().find(|s| s.id == id).unwrap().picks.iter().map(|p| p.code).collect()
}

#[test]
fn tampering_costs_picks_and_fines_that_land() {
    let mut w = world();
    let t = other(&w);
    let mut rounds = Vec::new();
    for k in 0..14 {
        let bill = w.finance.nfl[t].now.l[finance::nfl::BUSINESS];
        let gone = w.market.picks.forfeited.len();
        // A man under contract every other time.
        let what = if k % 2 == 0 { league::UNDER_CONTRACT } else { "terms talked before the window opened" };
        let act = broke(&mut w, t, RuleId::NflTampering, Party::Gm(t), what);
        let c = held(&mut w, act, Channel::Rival);
        let x = &w.infractions.cases[c as usize];
        assert_eq!((x.forum, x.at, x.ruled, x.yours), (Forum::Rules(Body::League), Org::Club(t), false, false));
        assert_eq!(steps(&w, c).stage, Stage::Investigation);
        if !ruled(&mut w, c) {
            continue;
        }
        let x = w.infractions.cases[c as usize].clone();
        assert!(x.ruled && x.decided == Some(w.today) && x.ruling.ends_with('.'), "{}", x.ruling);
        let fine = x.penalties.iter().find_map(|p| match p {
            Penalty::Fine { dollars, who: None } => Some(*dollars),
            _ => None,
        });
        let fine = fine.expect("the club is fined");
        assert!((100_000.0..=1_000_000.0).contains(&fine), "{fine}");
        assert!((w.finance.nfl[t].now.l[finance::nfl::BUSINESS] - bill - fine as f32).abs() < 1.0, "on its books");
        // Each pick was one the club held, and nobody owns it now.
        let picks: Vec<(i32, u32)> = x
            .penalties
            .iter()
            .filter_map(|p| match p {
                Penalty::Pick { year, round } => Some((*year, *round)),
                _ => None,
            })
            .collect();
        assert_eq!(w.market.picks.forfeited.len(), gone + picks.len());
        for (f, &(y, r)) in w.market.picks.forfeited[gone..].iter().zip(&picks) {
            assert_eq!((f.0, f.1), (y, r));
            assert_eq!(w.market.picks.owner_of(f.0, f.1, f.2), trades::NOBODY);
            assert!(y > w.today.year() || w.today.parts().1 < 4, "a draft still to come");
            rounds.push(r);
        }
        run(&mut w, 30);
        assert!(!w.infractions.open.contains(&c), "over once the commissioner has sat");
    }
    assert!(rounds.iter().any(|&r| r <= 3) && rounds.iter().any(|&r| r >= 4), "{rounds:?}");
}

#[test]
fn a_forfeited_pick_is_off_the_board_and_can_come_back() {
    let mut w = world();
    let (t, year) = (other(&w), w.year + 1);
    let own = |w: &World| w.market.picks.owner_of(year, 3, t);
    assert_eq!(own(&w), t);
    trades::forfeit_pick(&mut w, t, year, 3);
    assert_eq!(own(&w), trades::NOBODY, "nobody can trade it");
    // A club that holds none there gives up none.
    trades::forfeit_pick(&mut w, t, year, 3);
    assert_eq!(w.market.picks.forfeited.len(), 1);
    // And the pick can't be handed on.
    let to = mine(&w);
    trades::give_pick(&mut w, t, to, year, 3);
    assert_eq!(own(&w), trades::NOBODY);
    assert!(trades::restore_pick(&mut w, t, year, 3) && own(&w) == t);
    assert!(!trades::restore_pick(&mut w, t, year, 3));
}

#[test]
fn a_pool_for_injuries_takes_the_head_coach_off_his_sideline() {
    let mut w = world();
    let t = other(&w);
    let hc = w.nfl[t].head_coach.unwrap();
    // In September, with games to miss.
    w.today = Date::ymd(w.year, 9, 1);
    let mut out = false;
    for _ in 0..10 {
        let act = broke(&mut w, t, RuleId::GameIntegrity, Party::Coach(hc), league::EDGES[1].0);
        w.infractions.acts[act as usize].goes_on = true;
        let c = held(&mut w, act, Channel::Knower);
        assert!(!w.infractions.acts[act as usize].goes_on, "it stops when the league asks");
        if !ruled(&mut w, c) {
            continue;
        }
        let x = &w.infractions.cases[c as usize];
        let (games, until) = x
            .penalties
            .iter()
            .find_map(|p| match p {
                Penalty::CoachOut { games, until, .. } => Some((*games, *until)),
                _ => None,
            })
            .expect("the head coach sits");
        assert!((6..=17).contains(&games) && until > w.today);
        let seconds = x.penalties.iter().filter(|p| matches!(p, Penalty::Pick { .. })).count();
        assert_eq!(seconds, 2, "{x:?}");
        assert!(w.nfl_head(t) != Some(hc), "his coordinator has the games");
        w.today = until;
        assert_eq!(w.nfl_head(t), Some(hc), "and he is back after them");
        out = true;
        break;
    }
    assert!(out, "a coach who runs one is found out more often than not");
}

#[test]
fn an_injury_report_is_a_letter_and_a_payroll_error_a_late_pick() {
    let mut w = world();
    let t = other(&w);
    let hc = w.nfl[t].head_coach.unwrap();
    let act = broke(&mut w, t, RuleId::InjuryReport, Party::Coach(hc), "a hurt starter left off the injury report");
    let c = held(&mut w, act, Channel::Paper);
    assert_eq!(steps(&w, c).stage, Stage::Letter);
    if ruled(&mut w, c) {
        let x = &w.infractions.cases[c as usize];
        assert!(x.penalties.iter().all(|p| matches!(p, Penalty::Fine { .. })), "{x:?}");
        assert!(!w.infractions.open.contains(&c), "nothing to appeal");
    }
    // The cap office's own report is always taken up and never the coach's.
    let act = broke(
        &mut w,
        t,
        RuleId::CapAndContracts,
        Party::Aide(Org::Club(t), Aide::CapOffice),
        "a payroll accounting error",
    );
    w.infractions.acts[act as usize].willful = false;
    w.infractions.acts[act as usize].dollars = 2.0e6;
    knowers::lead(&mut w, act, Channel::Office, None);
    assert_eq!(w.infractions.leads.last().unwrap().office, Some(Verdict::Reported));
    run(&mut w, 1);
    let c = w.infractions.acts[act as usize].case.expect("its own report");
    assert!(ruled(&mut w, c), "a club's own report proves it");
    let x = &w.infractions.cases[c as usize];
    assert!(x.how == "the club reported it", "{}", x.how);
    assert!(!x.penalties.iter().any(|p| matches!(p, Penalty::CoachOut { .. } | Penalty::Standing { .. })));
    assert!(!x.penalties.iter().any(|p| matches!(p, Penalty::Pick { round: 1..=4, .. })), "{x:?}");
}

#[test]
fn a_bet_costs_the_player_his_games_and_conduct_is_kept_once() {
    let mut w = world();
    let t = other(&w);
    let i = *w.clubs[t].roster.first().expect("a man on its roster");
    let id = w.people[i].player.id;
    let d = Date::ymd(2024, 1, 5);
    let act = |w: &World, what: &str| {
        let mut a = inf::Act::new(w, RuleId::NflGambling, Org::Club(t), Party::Player(id));
        a.what.push(what.into());
        a
    };
    let (nfl, other_) = (act(&w, "bets on NFL games"), act(&w, "bets on other sports from the club's building"));
    assert_eq!((league::bet_games(&nfl, 0, d), league::bet_games(&other_, 0, d)), (17, 2));
    assert_eq!((league::bet_games(&other_, 1, d), league::bet_games(&other_, 2, d)), (6, 17));
    assert_eq!(league::bet_games(&other_, 0, Date::ymd(2023, 4, 21)), 6, "the 2023 spring's rulings");
    let mut sat = false;
    for _ in 0..12 {
        let before = w.people[i].pro.as_ref().unwrap().suspended;
        let a = act(&w, "bets on NFL games");
        let k = inf::act(&mut w, a);
        let c = held(&mut w, k, Channel::Paper);
        let open = w.people[i].pro.as_ref().unwrap().case.expect("it is on his record");
        assert_eq!((open.kind, open.games), (Trouble::Gambling, None));
        let was = ruled(&mut w, c);
        assert!(!w.infractions.open.contains(&c), "his appeal is his own");
        let p = w.people[i].pro.as_ref().unwrap();
        assert_eq!(p.case.unwrap().games, Some(if was { 17 } else { 0 }));
        assert_eq!(p.suspended - before, if was { 17 } else { 0 });
        if was {
            sat = true;
            break;
        }
    }
    assert!(sat);
    // Personal conduct: the ruling made elsewhere, one act and one case.
    let n = w.infractions.cases.len();
    let today = w.today;
    league::conduct(&mut w, i, "a weapons charge", today, 2);
    assert_eq!(w.infractions.cases.len(), n + 1);
    let x = w.infractions.cases.last().unwrap();
    assert!(x.ruled && x.steps.is_none() && x.rule(&w) == Some(RuleId::PersonalConduct));
}

/// Your own talk with an agent, out: the league asks you.
fn asked(w: &mut World) -> (u32, u32, u32) {
    let t = mine(w);
    let act = broke(w, t, RuleId::NflTampering, Party::You, "terms talked before the window opened");
    let c = held(w, act, Channel::Rival);
    (act, c, *scenes(w, seat_::ANSWER).last().expect("your owner tells you"))
}

#[test]
fn the_league_asks_you_and_your_word_proves_it() {
    let mut w = world();
    let (_, c, sid) = asked(&mut w);
    assert!(w.infractions.cases[c as usize].yours && yours::plays(&w, c));
    let s = scene::open(&mut w, sid).expect("the meeting");
    assert!(scene::takes_typed(&s), "a live talk with your owner");
    assert_eq!(codes(&w, sid), vec![811, 812]);
    assert!(s.picks.iter().all(|p| p.kind == PickKind::Final), "an answer can't be taken back");
    let said = s.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" ");
    assert!(said.contains("league") && !said.contains("NCAA") && !said.contains("program"), "{said}");
    assert!(said.contains("You talked terms with"), "{said}");
    let who = yours::across(&w, &s).expect("your owner across");
    let known = yours::knows(&w, who, Topic::Case);
    assert!(known.iter().any(|k| k.words.contains("the league office has a case open at the club")), "{known:?}");
    scene::answer(&mut w, sid, 811).unwrap();
    assert_eq!(yours::yours(&w, c).and_then(|y| y.said), Some(yours::Said::Truth));
    assert!(ruled(&mut w, c), "you told them");
    let x = &w.infractions.cases[c as usize];
    assert!(x.penalties.iter().any(|p| matches!(p, Penalty::Fine { who: Some(Party::You), .. })), "{x:?}");
}

#[test]
fn a_denial_proven_costs_you_games_and_the_commissioner_hears_your_appeal() {
    let mut w = world();
    let t = mine(&w);
    let me = w.nfl[t].head_coach.unwrap();
    let mut proven = false;
    for _ in 0..12 {
        let (_, c, sid) = asked(&mut w);
        scene::open(&mut w, sid);
        scene::answer(&mut w, sid, 812).unwrap();
        if !ruled(&mut w, c) {
            continue;
        }
        proven = true;
        let x = w.infractions.cases[c as usize].clone();
        assert!(x.acts.iter().any(|&a| w.infractions.acts[a as usize].rule == RuleId::NflFalseAnswer), "the lie");
        assert!(x.penalties.iter().any(|p| matches!(p, Penalty::CoachOut { coach: Party::You, .. })), "{x:?}");
        assert!(w.infractions.held.coach_out(me, w.today) && w.nfl_head(t) != Some(me));
        assert!(w.seat_setup_today().is_none(), "no game is yours to call");
        let sits = sitting::yours(&w);
        assert!(sits.len() == 1 && sits[0].case == Some(c) && sits[0].stands == sitting::Stands::Now, "{sits:?}");
        let Some(sitting::Leads::Coach(man)) = sitting::leads(&w) else { panic!("a coordinator has them") };
        assert!(man != me && w.nfl_head(t) == Some(man), "the man who coaches is the man on the page");
        let r = *scenes(&w, seat_::RULING).last().expect("the ruling");
        let s = scene::open(&mut w, r).unwrap();
        let said = s.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" ");
        assert!(said.contains("you suspended"), "{said}");
        assert_eq!(codes(&w, r), vec![821, 822]);
        scene::answer(&mut w, r, 822).unwrap();
        assert!(steps(&w, c).appeal.is_some_and(|a| a.cut.is_none() && a.hearing > w.today));
        run(&mut w, 25);
        assert!(steps(&w, c).appeal.is_some_and(|a| a.cut.is_some()), "heard within three weeks");
        assert!(!w.infractions.open.contains(&c));
        break;
    }
    assert!(proven, "a denial isn't always enough");
}

#[test]
fn a_meeting_you_leave_is_handled_for_you() {
    let mut w = world();
    let (_, c, sid) = asked(&mut w);
    let mut s = w.folk.scenes.iter().find(|s| s.id == sid).unwrap().clone();
    yours::hand(&mut w, &mut s);
    assert_eq!(yours::yours(&w, c).and_then(|y| y.said), Some(yours::Said::Truth));
}

#[test]
fn practice_past_the_limits_costs_a_week_of_the_next_otas() {
    let mut w = world();
    let t = mine(&w);
    let d = w.today;
    crate::training::seat::pro_practice(&mut w, d, vec!["Full contact in June".into()], false);
    let (k, a) = inf::hidden(&w, Org::Club(t), RuleId::NflPracticeLimits).next().expect("kept, nobody has said a word");
    assert!(a.knew.iter().any(|x| matches!(x.who, Party::Player(_)) && x.part == Part::There), "the men there");
    assert!(knowers::live(a, w.today) && knowers::eyes(&w, a, w.today)[0] > 0.0, "and the film");
    let c = held(&mut w, k, Channel::Paper);
    let s = *scenes(&w, seat_::ANSWER).last().unwrap();
    scene::open(&mut w, s);
    scene::answer(&mut w, s, 811).unwrap();
    assert!(ruled(&mut w, c));
    let x = &w.infractions.cases[c as usize];
    let Some(&Penalty::Practices { block, season, lost }) =
        x.penalties.iter().find(|p| matches!(p, Penalty::Practices { .. }))
    else {
        panic!("{x:?}")
    };
    assert!(w.training.lost.contains(&(block, season, lost)) && lost == 3);
    assert!(season >= w.today.year(), "one still to come");
    assert_eq!(inf::your_practice_cases(&w).filter(|c| c.ruled).count(), 1);
}

/// A file from before the desk: its leads stay as they were, a leak waiting
/// for the old June ruling is looked into, and the store round-trips.
#[test]
fn an_older_file_s_leads_stay_and_its_leak_moves_on() {
    let mut w = world();
    let t = mine(&w);
    let o = other(&w);
    let old = broke(&mut w, o, RuleId::NflTampering, Party::Gm(o), "terms talked before the window opened");
    knowers::lead(&mut w, old, Channel::Paper, None);
    let act = broke(&mut w, t, RuleId::NflTampering, Party::You, "terms talked before the window opened");
    let mut x = inf::Case::new(&w, Forum::Rules(Body::League), Org::Club(t), Channel::Press);
    x.yours = true;
    let c = inf::open(&mut w, x, &[act]);
    w.infractions.league = None;
    inf::ensure(&mut w);
    run(&mut w, 1);
    assert!(w.infractions.acts[old as usize].case.is_none());
    assert_eq!(steps(&w, c).stage, Stage::Investigation);
    ruled(&mut w, c);
    let bytes = rmp_serde::to_vec_named(&w.infractions).unwrap();
    assert_eq!(crate::save::from_bytes::<inf::Infractions>(&bytes).unwrap(), w.infractions);
}

/// The league's rules and a club's acts read as words a player sees: no
/// real club, man or file in them, and who did what in a sentence.
#[test]
fn league_rules_and_acts_read_as_plain_words() {
    use RuleId::*;
    let w = world();
    let t = mine(&w);
    let hc = w.nfl[t].head_coach.unwrap();
    let clubs: Vec<&str> = w.nfl.iter().map(|c| c.name.split(' ').next_back().unwrap()).collect();
    for r in [
        NflTampering,
        CapAndContracts,
        NflPracticeLimits,
        GameIntegrity,
        InjuryReport,
        NflGambling,
        PersonalConduct,
        NflFalseAnswer,
    ] {
        let x = rule(r);
        assert_eq!(x.body, Body::League);
        for text in [x.what, x.cite, x.costs] {
            assert!(!text.contains("built") && !text.contains("::") && !text.contains("docs/"), "{text}");
            assert!(!clubs.iter().any(|c| text.contains(c)), "{text}");
        }
        if r == PersonalConduct {
            continue;
        }
        for by in [Party::Coach(hc), Party::Gm(t), Party::Aide(Org::Club(t), Aide::Equipment)] {
            let mut a = inf::Act::new(&w, r, Org::Club(t), by);
            a.other = (r == NflTampering).then(|| Party::Player(pro(&w, 0)));
            a.what.push(match r {
                GameIntegrity => league::EDGES[0].0.into(),
                NflGambling => "bets on NFL games".into(),
                NflFalseAnswer => "told the league's investigators nothing of tampering".into(),
                _ => "Pads in May".into(),
            });
            let s = yours::act_words(&w, &a);
            assert!(!s.ends_with('.') && !s.starts_with(char::is_lowercase), "{s}");
            assert!(!s.contains("CapOffice") && !s.contains("  "), "{s}");
        }
    }
}
