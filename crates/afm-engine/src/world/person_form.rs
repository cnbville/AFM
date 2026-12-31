//! People and their calendars as world files hold them (memory diet, lane
//! M1): every field flat, by name, in the order files always had, while in
//! memory a person's college-and-later part (`Later`) and the rest of his
//! calendar (`CalMore`) are kept only once he uses them (`stored::Stored`).
//! Reading goes through `file::*`, writing (and `Debug`) through `view::*`;
//! both list every field, and the conversions name every field, so a field
//! added to `Person` or `PersonCal` without them doesn't build. Files, the
//! world log's store prints and the World Reader's tables see exactly what
//! they saw before.

use super::*;
use crate::world::stored::Stored;

/// Written only when there is one (the field's own rule before the split).
fn none<T>(v: &&Option<T>) -> bool {
    v.is_none()
}
/// Written only when it holds something.
fn empty<T>(v: &&Vec<T>) -> bool {
    v.is_empty()
}
/// Written only for a high schooler who has started.
fn no_school(v: &&crate::world::classes::school::School) -> bool {
    v.is_none()
}
/// Written only when it is true.
fn not(v: &&bool) -> bool {
    !**v
}
/// Written only when there were some.
fn zero(v: &&u8) -> bool {
    **v == 0
}
/// Written only when it is set.
fn zero16(v: &&i16) -> bool {
    **v == 0
}
/// Written only once his other sports are decided.
fn no_sports(v: &&crate::training::sports::Sports) -> bool {
    v.blank()
}

pub(crate) mod file {
    use super::super::*;

    /// Person as world files hold it: every field flat, by name.
    #[derive(serde::Deserialize)]
    pub(crate) struct Person {
        pub(crate) name: String,
        pub(crate) ethnicity: ethnicity::Ethnicity,
        pub(crate) player: Player,
        pub(crate) rng: Rng,
        pub(crate) bg: Background,
        pub(crate) family: Family,
        pub(crate) home_state: usize,
        pub(crate) hs: usize,
        pub(crate) stage: Stage,
        pub(crate) college: Option<usize>,
        pub(crate) class_of: i32,
        #[serde(default = "crate::calendar::born::unknown")]
        pub(crate) born: crate::calendar::Date,
        #[serde(default)]
        pub(crate) followers: u32,
        #[serde(default)]
        pub(crate) spotlight: f32,
        #[serde(default)]
        pub(crate) brand: f32,
        pub(crate) stars: u8,
        pub(crate) camp_stars: u8,
        #[serde(default)]
        #[serde(rename = "regular_talent")]
        pub(crate) never_snaps: bool,
        pub(crate) visibility: f64,
        pub(crate) college_seasons: u32,
        pub(crate) redshirt_used: bool,
        pub(crate) sit_out: f64,
        /// A file from before HS3 counted a high schooler's moves in
        /// `transfers` (moved over on reading).
        #[serde(default)]
        pub(crate) hs_transfers: u8,
        #[serde(default)]
        pub(crate) hs_since: i16,
        #[serde(default)]
        pub(crate) sports: crate::training::sports::Sports,
        pub(crate) steered: bool,
        pub(crate) nil_income: f64,
        pub(crate) pending_dip: Option<f64>,
        pub(crate) last_role: Option<PlayingTime>,
        pub(crate) hs_lines: Vec<hs_year::HsLine>,
        pub(crate) last_snaps: u32,
        pub(crate) college_snaps: u32,
        #[serde(default)]
        pub(crate) reps: Option<Reps>,
        pub(crate) last_performance: Option<f64>,
        pub(crate) transfers: u32,
        pub(crate) juco: bool,
        pub(crate) path: Vec<usize>,
        pub(crate) on_notice: bool,
        pub(crate) gpa_trend: f64,
        pub(crate) gpa_at_signing: Option<f64>,
        pub(crate) academic_redshirt: bool,
        pub(crate) walk_on: bool,
        /// A file from before the designation reads false
        /// (`counts::designations_after_load` keeps its old rule).
        #[serde(default)]
        pub(crate) designated: bool,
        pub(crate) transfer_from: Option<PlayingTime>,
        pub(crate) college_staff: Vec<(i32, usize, Option<usize>, Option<usize>)>,
        pub(crate) incident: bool,
        pub(crate) notes: Vec<String>,
        pub(crate) stay_home: f64,
        pub(crate) childhood_team: Option<usize>,
        pub(crate) cal: crate::world::PersonCal,
        #[serde(default)]
        pub(crate) tests: crate::training::testing::TestBook,
        pub(crate) pro: Option<Box<pro::ProCareer>>,
        pub(crate) mood: f32,
        pub(crate) mood_why: u8,
        pub(crate) trust: f32,
        pub(crate) trust_in: u32,
        #[serde(default)]
        pub(crate) roads: eligibility::Roads,
        #[serde(default)]
        pub(crate) looks: looks::Looks,
    }

    /// PersonCal as world files hold it: every field flat, by name.
    #[derive(serde::Deserialize)]
    pub(crate) struct PersonCal {
        pub(crate) count_pending: bool,
        pub(crate) academic_sit: bool,
        pub(crate) trouble: bool,
        pub(crate) spring_ineligible: bool,
        pub(crate) fall_ineligible: bool,
        pub(crate) lean: f64,
        #[serde(deserialize_with = "crate::save::leaked")]
        pub(crate) lean_events: Vec<(crate::calendar::Date, &'static str, f64)>,
        pub(crate) whispered: bool,
        pub(crate) draft_read: Option<DraftRead>,
        #[serde(default)]
        pub(crate) draft_parts: Option<DraftParts>,
        pub(crate) pro_position: Option<crate::positions::Position>,
        pub(crate) opted_out: bool,
        pub(crate) opt_out_on: Option<crate::calendar::Date>,
        pub(crate) redshirt_trick: bool,
        pub(crate) commit: Option<(usize, crate::calendar::Date, bool)>,
        pub(crate) signed: Option<Signed>,
        pub(crate) commit_timing: Option<CommitTiming>,
        pub(crate) spring_notice: bool,
        pub(crate) spring_gain_ahead: Option<f64>,
        pub(crate) combine_invite: bool,
        #[serde(deserialize_with = "crate::save::leaked")]
        pub(crate) all_star: Option<crate::save::Text>,
        #[serde(deserialize_with = "crate::save::leaked")]
        pub(crate) hs_all_star: Option<crate::save::Text>,
        pub(crate) test_score: Option<u32>,
        pub(crate) transfer_sit: bool,
        pub(crate) sitting_transfer: bool,
        pub(crate) portal: Option<PortalEntry>,
        pub(crate) hs_grade_out: u32,
        pub(crate) declare_plan: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub(crate) declare_why: Option<u8>,
        pub(crate) graduated: bool,
        pub(crate) all_state: u8,
        pub(crate) offers: Vec<usize>,
        pub(crate) visits: Vec<(usize, crate::calendar::Date, Visit)>,
        pub(crate) service_read: Option<f64>,
        pub(crate) early_offers: Vec<(usize, crate::calendar::Date)>,
        pub(crate) advisory: Option<u8>,
        pub(crate) may_graduate: bool,
        pub(crate) payday: bool,
        #[serde(default)]
        pub(crate) nil_role: Option<(PlayingTime, f32)>,
        #[serde(default)]
        pub(crate) nil_deal: Option<nil_bid::NilDeal>,
        #[serde(default)]
        pub(crate) nil_keep: Option<(f64, f64)>,
        #[serde(default)]
        pub(crate) nil_buyout: f64,
        #[serde(default)]
        pub(crate) nil_school: f32,
        #[serde(default)]
        pub(crate) nil_paid: f32,
        #[serde(default)]
        pub(crate) cut: Option<CollegeCut>,
        #[serde(default)]
        pub(crate) late: bool,
        #[serde(default)]
        pub(crate) home_talks: Vec<(usize, f32)>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub(crate) cases: Vec<crate::world::folk::case::Case>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub(crate) term: Option<crate::world::grades::Term>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub(crate) going: Option<crate::world::classes::Going>,
        #[serde(default)]
        pub(crate) hs_going: crate::world::classes::school::School,
    }
}

pub(crate) mod view {
    use super::super::*;

    /// Person as it is written: every field flat, in the order and
    /// shape world files always had.
    #[derive(serde::Serialize, Debug)]
    pub(crate) struct Person<'a> {
        pub(crate) name: &'a String,
        pub(crate) ethnicity: &'a ethnicity::Ethnicity,
        pub(crate) player: &'a Player,
        pub(crate) rng: &'a Rng,
        pub(crate) bg: &'a Background,
        pub(crate) family: &'a Family,
        pub(crate) home_state: &'a usize,
        pub(crate) hs: &'a usize,
        pub(crate) stage: &'a Stage,
        pub(crate) college: &'a Option<usize>,
        pub(crate) class_of: &'a i32,
        pub(crate) born: &'a crate::calendar::Date,
        pub(crate) followers: &'a u32,
        pub(crate) spotlight: &'a f32,
        pub(crate) brand: &'a f32,
        pub(crate) stars: &'a u8,
        pub(crate) camp_stars: &'a u8,
        #[serde(rename = "regular_talent")]
        pub(crate) never_snaps: &'a bool,
        pub(crate) visibility: &'a f64,
        pub(crate) college_seasons: &'a u32,
        pub(crate) redshirt_used: &'a bool,
        pub(crate) sit_out: &'a f64,
        #[serde(skip_serializing_if = "super::zero")]
        pub(crate) hs_transfers: &'a u8,
        #[serde(skip_serializing_if = "super::zero16")]
        pub(crate) hs_since: &'a i16,
        #[serde(skip_serializing_if = "super::no_sports")]
        pub(crate) sports: &'a crate::training::sports::Sports,
        pub(crate) steered: &'a bool,
        pub(crate) nil_income: &'a f64,
        pub(crate) pending_dip: &'a Option<f64>,
        pub(crate) last_role: &'a Option<PlayingTime>,
        pub(crate) hs_lines: &'a Vec<hs_year::HsLine>,
        pub(crate) last_snaps: &'a u32,
        pub(crate) college_snaps: &'a u32,
        pub(crate) reps: &'a Option<Reps>,
        pub(crate) last_performance: &'a crate::player::OptF64,
        pub(crate) transfers: &'a u32,
        pub(crate) juco: &'a bool,
        pub(crate) path: &'a Vec<usize>,
        pub(crate) on_notice: &'a bool,
        pub(crate) gpa_trend: &'a f64,
        pub(crate) gpa_at_signing: &'a Option<f64>,
        pub(crate) academic_redshirt: &'a bool,
        pub(crate) walk_on: &'a bool,
        #[serde(skip_serializing_if = "super::not")]
        pub(crate) designated: &'a bool,
        pub(crate) transfer_from: &'a Option<PlayingTime>,
        pub(crate) college_staff: &'a Vec<(i32, usize, Option<usize>, Option<usize>)>,
        pub(crate) incident: &'a bool,
        pub(crate) notes: &'a Vec<String>,
        pub(crate) stay_home: &'a f64,
        pub(crate) childhood_team: &'a Option<u16>,
        pub(crate) cal: &'a crate::world::PersonCal,
        pub(crate) tests: &'a crate::training::testing::TestBook,
        pub(crate) pro: &'a Option<Box<pro::ProCareer>>,
        pub(crate) mood: &'a f32,
        pub(crate) mood_why: &'a u8,
        pub(crate) trust: &'a f32,
        pub(crate) trust_in: &'a u32,
        pub(crate) roads: &'a eligibility::Roads,
        pub(crate) looks: &'a looks::Looks,
    }

    /// PersonCal as it is written: every field flat, in the order and
    /// shape world files always had.
    #[derive(serde::Serialize, Debug)]
    pub(crate) struct PersonCal<'a> {
        pub(crate) count_pending: &'a bool,
        pub(crate) academic_sit: &'a bool,
        pub(crate) trouble: &'a bool,
        pub(crate) spring_ineligible: &'a bool,
        pub(crate) fall_ineligible: &'a bool,
        pub(crate) lean: &'a f64,
        pub(crate) lean_events: &'a Vec<(crate::calendar::Date, &'static str, f64)>,
        pub(crate) whispered: &'a bool,
        pub(crate) draft_read: &'a Option<DraftRead>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub(crate) draft_parts: &'a Option<DraftParts>,
        pub(crate) pro_position: &'a Option<crate::positions::Position>,
        pub(crate) opted_out: &'a bool,
        pub(crate) opt_out_on: &'a Option<crate::calendar::Date>,
        pub(crate) redshirt_trick: &'a bool,
        pub(crate) commit: &'a Option<(usize, crate::calendar::Date, bool)>,
        pub(crate) signed: &'a Option<Signed>,
        pub(crate) commit_timing: &'a Option<CommitTiming>,
        pub(crate) spring_notice: &'a bool,
        pub(crate) spring_gain_ahead: &'a Option<f64>,
        pub(crate) combine_invite: &'a bool,
        pub(crate) all_star: &'a Option<crate::save::Text>,
        pub(crate) hs_all_star: &'a Option<crate::save::Text>,
        pub(crate) test_score: &'a Option<u32>,
        pub(crate) transfer_sit: &'a bool,
        pub(crate) sitting_transfer: &'a bool,
        pub(crate) portal: &'a Option<PortalEntry>,
        pub(crate) hs_grade_out: &'a u32,
        pub(crate) declare_plan: &'a Option<bool>,
        #[serde(skip_serializing_if = "super::none")]
        pub(crate) declare_why: &'a Option<u8>,
        pub(crate) graduated: &'a bool,
        pub(crate) all_state: &'a u8,
        pub(crate) offers: &'a Vec<usize>,
        pub(crate) visits: &'a Vec<(usize, crate::calendar::Date, Visit)>,
        pub(crate) service_read: &'a crate::player::OptF64,
        pub(crate) early_offers: &'a Vec<(usize, crate::calendar::Date)>,
        pub(crate) advisory: &'a Option<u8>,
        pub(crate) may_graduate: &'a bool,
        pub(crate) payday: &'a bool,
        pub(crate) nil_role: &'a Option<(PlayingTime, f32)>,
        pub(crate) nil_deal: &'a Option<nil_bid::NilDeal>,
        pub(crate) nil_keep: &'a Option<(f64, f64)>,
        pub(crate) nil_buyout: &'a f64,
        pub(crate) nil_school: &'a f32,
        pub(crate) nil_paid: &'a f32,
        pub(crate) cut: &'a Option<CollegeCut>,
        pub(crate) late: &'a bool,
        pub(crate) home_talks: &'a Vec<(usize, f32)>,
        #[serde(skip_serializing_if = "super::empty")]
        pub(crate) cases: &'a Vec<crate::world::folk::case::Case>,
        #[serde(skip_serializing_if = "super::none")]
        pub(crate) term: &'a Option<crate::world::grades::Term>,
        #[serde(skip_serializing_if = "super::none")]
        pub(crate) going: &'a Option<crate::world::classes::Going>,
        #[serde(skip_serializing_if = "super::no_school")]
        pub(crate) hs_going: &'a crate::world::classes::school::School,
    }
}

impl From<file::Person> for Person {
    fn from(f: file::Person) -> Self {
        let file::Person {
            name,
            ethnicity,
            player,
            rng,
            bg,
            family,
            home_state,
            hs,
            stage,
            college,
            class_of,
            born,
            followers,
            spotlight,
            brand,
            stars,
            camp_stars,
            never_snaps,
            visibility,
            college_seasons,
            redshirt_used,
            sit_out,
            hs_transfers,
            hs_since,
            sports,
            steered,
            nil_income,
            pending_dip,
            last_role,
            hs_lines,
            last_snaps,
            college_snaps,
            reps,
            last_performance,
            transfers,
            juco,
            path,
            on_notice,
            gpa_trend,
            gpa_at_signing,
            academic_redshirt,
            walk_on,
            designated,
            transfer_from,
            college_staff,
            incident,
            notes,
            stay_home,
            childhood_team,
            cal,
            tests,
            pro,
            mood,
            mood_why,
            trust,
            trust_in,
            roads,
            looks,
        } = f;
        // A high schooler's moves were counted with the college transfers
        // before HS3: they are his high school transfers.
        let (transfers, hs_transfers) = if stage == Stage::HighSchool && hs_transfers == 0 {
            (0, u8::try_from(transfers).unwrap_or(u8::MAX))
        } else {
            (transfers, hs_transfers)
        };
        Person {
            name,
            ethnicity,
            player,
            rng,
            bg,
            family,
            home_state,
            hs,
            stage,
            college,
            class_of,
            born,
            followers,
            spotlight,
            brand,
            stars,
            camp_stars,
            never_snaps,
            visibility,
            sit_out,
            hs_transfers,
            hs_since,
            sports,
            last_role,
            hs_lines,
            reps,
            last_performance: last_performance.into(),
            on_notice,
            gpa_trend,
            incident,
            notes,
            stay_home,
            childhood_team: childhood_team.map(|t| u16::try_from(t).expect("a program index")),
            cal,
            tests,
            pro,
            mood,
            mood_why,
            trust,
            trust_in,
            looks,
            later: Stored::new(Later {
                college_seasons,
                redshirt_used,
                steered,
                nil_income,
                pending_dip,
                last_snaps,
                college_snaps,
                transfers,
                juco,
                path,
                gpa_at_signing,
                academic_redshirt,
                walk_on,
                designated,
                transfer_from,
                college_staff,
                roads,
            }),
        }
    }
}

impl Person {
    /// The flat view world files write.
    fn view(&self) -> view::Person<'_> {
        let Person {
            name,
            ethnicity,
            player,
            rng,
            bg,
            family,
            home_state,
            hs,
            stage,
            college,
            class_of,
            born,
            followers,
            spotlight,
            brand,
            stars,
            camp_stars,
            never_snaps,
            visibility,
            sit_out,
            hs_transfers,
            hs_since,
            sports,
            last_role,
            hs_lines,
            reps,
            last_performance,
            on_notice,
            gpa_trend,
            incident,
            notes,
            stay_home,
            childhood_team,
            cal,
            tests,
            pro,
            mood,
            mood_why,
            trust,
            trust_in,
            looks,
            later,
        } = self;
        let Later {
            college_seasons,
            redshirt_used,
            steered,
            nil_income,
            pending_dip,
            last_snaps,
            college_snaps,
            transfers,
            juco,
            path,
            gpa_at_signing,
            academic_redshirt,
            walk_on,
            designated,
            transfer_from,
            college_staff,
            roads,
        } = &**later;
        view::Person {
            name,
            ethnicity,
            player,
            rng,
            bg,
            family,
            home_state,
            hs,
            stage,
            college,
            class_of,
            born,
            followers,
            spotlight,
            brand,
            stars,
            camp_stars,
            never_snaps,
            visibility,
            college_seasons,
            redshirt_used,
            sit_out,
            hs_transfers,
            hs_since,
            sports,
            steered,
            nil_income,
            pending_dip,
            last_role,
            hs_lines,
            last_snaps,
            college_snaps,
            reps,
            last_performance,
            transfers,
            juco,
            path,
            on_notice,
            gpa_trend,
            gpa_at_signing,
            academic_redshirt,
            walk_on,
            designated,
            transfer_from,
            college_staff,
            incident,
            notes,
            stay_home,
            childhood_team,
            cal,
            tests,
            pro,
            mood,
            mood_why,
            trust,
            trust_in,
            roads,
            looks,
        }
    }
}

impl serde::Serialize for Person {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.view().serialize(s)
    }
}

impl std::fmt::Debug for Person {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.view().fmt(f)
    }
}

impl From<file::PersonCal> for PersonCal {
    fn from(f: file::PersonCal) -> Self {
        let file::PersonCal {
            count_pending,
            academic_sit,
            trouble,
            spring_ineligible,
            fall_ineligible,
            lean,
            lean_events,
            whispered,
            draft_read,
            draft_parts,
            pro_position,
            opted_out,
            opt_out_on,
            redshirt_trick,
            commit,
            signed,
            commit_timing,
            spring_notice,
            spring_gain_ahead,
            combine_invite,
            all_star,
            hs_all_star,
            test_score,
            transfer_sit,
            sitting_transfer,
            portal,
            hs_grade_out,
            declare_plan,
            declare_why,
            graduated,
            all_state,
            offers,
            visits,
            service_read,
            early_offers,
            advisory,
            may_graduate,
            payday,
            nil_role,
            nil_deal,
            nil_keep,
            nil_buyout,
            nil_school,
            nil_paid,
            cut,
            late,
            home_talks,
            cases,
            term,
            going,
            hs_going,
        } = f;
        PersonCal {
            count_pending,
            academic_sit,
            trouble,
            spring_ineligible,
            fall_ineligible,
            commit_timing,
            spring_notice,
            test_score,
            hs_grade_out,
            graduated,
            all_state,
            service_read: service_read.into(),
            hs_going,
            may_graduate,
            payday,
            late,
            more: Stored::new(CalMore {
                lean,
                lean_events,
                whispered,
                draft_read,
                draft_parts,
                pro_position,
                opted_out,
                opt_out_on,
                redshirt_trick,
                commit,
                signed,
                spring_gain_ahead,
                combine_invite,
                all_star,
                hs_all_star,
                transfer_sit,
                sitting_transfer,
                portal,
                declare_plan,
                declare_why,
                offers,
                visits,
                early_offers,
                advisory,
                nil_role,
                nil_deal,
                nil_keep,
                nil_buyout,
                nil_school,
                nil_paid,
                cut,
                home_talks,
                cases,
                term,
                going,
            }),
        }
    }
}

impl PersonCal {
    /// The flat view world files write.
    fn view(&self) -> view::PersonCal<'_> {
        let PersonCal {
            count_pending,
            academic_sit,
            trouble,
            spring_ineligible,
            fall_ineligible,
            commit_timing,
            spring_notice,
            test_score,
            hs_grade_out,
            graduated,
            all_state,
            service_read,
            hs_going,
            may_graduate,
            payday,
            late,
            more,
        } = self;
        let CalMore {
            lean,
            lean_events,
            whispered,
            draft_read,
            draft_parts,
            pro_position,
            opted_out,
            opt_out_on,
            redshirt_trick,
            commit,
            signed,
            spring_gain_ahead,
            combine_invite,
            all_star,
            hs_all_star,
            transfer_sit,
            sitting_transfer,
            portal,
            declare_plan,
            declare_why,
            offers,
            visits,
            early_offers,
            advisory,
            nil_role,
            nil_deal,
            nil_keep,
            nil_buyout,
            nil_school,
            nil_paid,
            cut,
            home_talks,
            cases,
            term,
            going,
        } = &**more;
        view::PersonCal {
            count_pending,
            academic_sit,
            trouble,
            spring_ineligible,
            fall_ineligible,
            lean,
            lean_events,
            whispered,
            draft_read,
            draft_parts,
            pro_position,
            opted_out,
            opt_out_on,
            redshirt_trick,
            commit,
            signed,
            commit_timing,
            spring_notice,
            spring_gain_ahead,
            combine_invite,
            all_star,
            hs_all_star,
            test_score,
            transfer_sit,
            sitting_transfer,
            portal,
            hs_grade_out,
            declare_plan,
            declare_why,
            graduated,
            all_state,
            offers,
            visits,
            service_read,
            early_offers,
            advisory,
            may_graduate,
            payday,
            nil_role,
            nil_deal,
            nil_keep,
            nil_buyout,
            nil_school,
            nil_paid,
            cut,
            late,
            home_talks,
            cases,
            term,
            going,
            hs_going,
        }
    }
}

impl serde::Serialize for PersonCal {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.view().serialize(s)
    }
}

impl std::fmt::Debug for PersonCal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.view().fmt(f)
    }
}
