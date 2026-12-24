//! Engine tests, ported from the TypeScript model. Calibration of a whole
//! national class lives in afm-tools (it needs the debug summary).

mod after_meeting;
mod ai_promises;
mod answers;
mod aptitude;
mod assignments;
mod assistants;
mod board_fit;
mod bodies;
mod bond_store;
mod bonds;
mod booster_leverage;
mod boss_build;
mod broken_plans;
mod building;
mod built_promises;
mod capital;
mod capital_drive;
mod capital_race;
mod capital_rooms;
mod capital_seats;
mod capital_week;
mod captain_places;
mod captain_promise;
mod carousel;
mod cfl_draft;
mod chain;
mod check_in;
mod claims;
mod class_label;
mod class_places;
mod climb;
mod coach_fire;
mod coach_life;
mod coach_market;
mod coach_pay;
mod coaching_people;
mod commit_switching;
mod compact;
mod craft;
mod craft_work;
mod crowd;
mod database_sweep;
mod dating;
mod deal_leverage;
mod decide;
mod depth;
mod develop_goal;
mod developer;
mod development;
mod discipline;
mod draft_demand;
mod draft_grades;
mod editor;
mod faces;
mod facilities;
mod family_say;
mod fans;
mod feet_size;
mod finder;
mod floor;
mod follow_recruiter;
mod following;
mod forecast;
mod fortunes;
mod foundations;
mod frame_tilt;
mod fresh_talks;
mod front_office;
mod game_injuries;
mod game_stats;
mod gameday_room;
mod gameplan;
mod gm_drafts;
mod grades;
mod grades_rule;
mod ground;
mod ground_areas;
mod ground_away;
mod ground_campaign;
mod ground_circuit;
mod ground_clock;
mod ground_eye;
mod ground_favors;
mod ground_from_away;
mod ground_leads;
mod ground_movers;
mod ground_national;
mod ground_people;
mod ground_power;
mod ground_projection;
mod ground_race;
mod ground_scenes;
mod ground_staff;
mod ground_tree;
mod ground_week;
mod ground_winter;
mod growth_reps;
mod growth_signs;
mod guess;
mod haggling;
mod hand_aim;
mod handoff;
mod head_calls;
mod head_record;
mod height_frame;
mod hiring;
mod his_word;
mod hot_seat;
mod house_designation;
mod hs_assistants;
mod hs_playoffs;
mod hs_pool;
mod hs_seat_visits;
mod hs_staff;
mod hs_transfer;
mod hunt;
mod infractions;
mod infractions_acts;
mod infractions_arrive;
mod infractions_association;
mod infractions_case;
mod infractions_knowers;
mod infractions_league;
mod infractions_office;
mod infractions_review;
mod infractions_store;
mod infractions_yours;
mod injury_ruling;
mod install_meet;
mod jan1;
mod job_change;
mod job_people;
mod kick_game;
mod kick_read;
mod kick_units;
mod kneels;
mod lane7;
mod lane9;
mod league_rota;
mod league_rules;
mod leagues;
mod leave_it;
mod leaver;
mod led;
pub(crate) mod legacy;
mod level_rating;
mod leverage_boss;
mod leverage_everyone;
mod life_events;
mod line_order;
mod line_seasons;
mod lines;
mod links;
mod live_core;
mod live_gain;
mod live_game;
mod live_money;
mod live_one_on_one;
mod live_recruit;
mod live_rooms;
mod loose_ball;
mod manner;
mod marks;
mod matters_here;
mod mind;
mod mind_donor;
mod mind_player;
mod negotiation_college;
mod negotiation_floor;
mod negotiation_pro;
mod negotiation_recruit;
mod new_teams;
mod nfl_owners;
mod nil;
mod nil_multi;
mod nil_spent;
mod no_fire;
mod offer_days;
mod offfield;
mod one_on_ones;
mod one_store;
mod one_talk;
mod open_combines;
mod outside_talks;
mod paid_memo;
mod passing_front;
mod persona;
mod persona_asks_of;
mod persona_coaching;
mod persona_deals;
mod persona_draft;
mod persona_evaluate;
mod persona_home;
mod persona_negotiate;
mod persona_office;
mod persona_own_coaching;
mod persona_own_game;
mod persona_people;
mod persona_standing;
mod persona_year;
mod personnel_fit;
mod pipeline;
mod placement;
mod plan_back;
mod planned;
mod play_action_leftovers;
mod playbook_years;
mod playing_time_grade;
mod polls;
mod portal_day;
mod portal_landings;
mod portal_recruiting;
mod portal_talks;
mod portal_tape;
mod praise;
mod press_leverage;
mod private_talk;
mod pro_role;
mod pro_street;
mod program_bar;
mod program_family;
mod program_heat;
mod progression;
mod promise_heard;
mod promise_lines;
mod promise_parts;
mod promises;
mod pronouns;
mod protection;
mod public_bar;
mod pull_file;
mod quiet_cut;
mod ratings;
mod reached_out;
mod real_injuries;
mod realign;
mod recap;
mod recruit_budget;
mod recruit_case;
mod recruit_reach;
mod recruit_risk;
mod reinjury;
mod rest;
mod revenue_cap;
mod review;
mod roads;
mod roles;
mod room_look;
mod room_read;
mod rooms;
mod roster_fit;
mod roster_moves;
mod rule_books;
mod sandbox;
mod satellite_camps;
mod save;
mod scan;
mod scene_list;
mod schedule;
mod schedule_share;
mod school_choice;
mod scoreboard;
mod scouting;
mod search_interest;
mod season_mood;
mod second_long;
mod senior_enrollment;
mod service_academies;
mod side_read;
mod speed_size;
mod split_build;
mod sports_act;
mod spot_room;
mod staff_knows_nil;
mod staff_report;
mod staff_trust;
mod stale_games;
mod standing;
mod stay_read;
mod stay_seen;
mod stories;
mod story_beats;
mod storylines;
mod strength_size;
mod strength_split;
mod summer_takeover;
mod support_departments;
mod support_market;
mod tactics;
mod talk_adviser;
mod talk_lead;
mod talk_reach;
mod talk_voice;
mod talks_matter;
mod tallies;
mod tape_cues;
mod team_rooms;
mod tendencies;
mod testing_book;
mod text_case;
mod trade_asks;
mod training;
mod under_limit;
mod university_support;
mod update3;
mod usage;
mod usage_terms;
mod views;
mod waivers;
mod weight_frame;
mod wet_sheet;
mod what_he_does;
mod who_leaves;
mod win_chance;
mod word_asks;
mod world;
mod world_log;
mod years_in_school;
mod you_life;
mod your_people;

use crate::development::{SeasonContext, develop_season};
use crate::player::{Level, Player, PlayingTime, ProspectOptions, generate_prospect};
use crate::rng::Rng;

pub fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len() as f64
}

/// A typical path for a good prospect: HS to 17, FBS to 21, NFL after.
pub fn context_for(age: u32) -> SeasonContext {
    let level = if age <= 17 {
        Level::HS
    } else if age <= 21 {
        Level::FBS
    } else {
        Level::NFL
    };
    let coaching = match level {
        Level::HS => 9.0,
        Level::FBS => 13.0,
        _ => 14.0,
    };
    SeasonContext::new(level, coaching, if age <= 15 { PlayingTime::Rotation } else { PlayingTime::Starter })
}

pub fn career(player: &mut Player, rng: &mut Rng, to_age: u32, tweak: impl Fn(&mut SeasonContext)) {
    while player.age < to_age {
        let mut ctx = context_for(player.age);
        tweak(&mut ctx);
        develop_season(player, &ctx, rng);
    }
}

pub fn prospects(n: usize, seed: &str, talent_z: f64) -> Vec<Player> {
    let mut rng = Rng::new(seed);
    (0..n)
        .map(|_| {
            let z = talent_z + rng.normal(0.0, 0.3);
            generate_prospect(&mut rng, ProspectOptions { talent_z: Some(z), ..Default::default() })
        })
        .collect()
}
mod your_camp;
mod yours;
