// What a world's teams are at each level (high school, FBS, FCS, small
// college, NFL): `league_check table` on worlds 661 and 659 (summer 2025
// worlds), high school and small college on 661 alone. Never by hand.

static CHARTS: [Chart; 5] = [
    // HS
    Chart {
        team: 2.3,
        rooms: &[
            r(Position::QB, &[27.4, 23.7, 21.7], 2.7, 3.0, (0.51, 0.12)),
            r(Position::RB, &[36.3, 32.3, 30.9, 29.6], 3.4, 2.7, (0.48, 0.20)),
            r(Position::WR, &[37.2, 33.4, 31.2, 30.1, 29.1, 28.5, 27.9], 3.1, 2.3, (0.48, 0.20)),
            r(Position::TE, &[30.9, 26.9], 3.2, 3.6, (0.48, 0.20)),
            r(Position::OT, &[33.3, 29.9, 27.8, 26.5, 25.6], 2.5, 2.2, (0.45, 0.00)),
            r(Position::IOL, &[32.0, 28.6, 26.9], 2.6, 2.1, (0.45, 0.00)),
            r(Position::EDGE, &[34.9, 31.4, 29.7, 28.7], 2.9, 2.4, (0.45, 0.00)),
            r(Position::DT, &[31.0, 27.6], 2.5, 2.9, (0.45, 0.00)),
            r(Position::LB, &[31.4, 27.2, 25.0, 24.3], 3.1, 2.5, (0.45, 0.00)),
            r(Position::CB, &[35.2, 31.5, 29.7, 28.6], 3.1, 2.4, (0.50, 0.20)),
            r(Position::S, &[32.3, 29.4], 2.4, 2.9, (0.49, 0.20)),
            r(Position::K, &[28.9], 0.0, 5.3, (0.45, 0.00)),
            r(Position::P, &[28.7], 0.0, 5.4, (0.45, 0.00)),
            r(Position::LS, &[], 0.0, 0.0, (0.45, 0.00)),
        ],
        staff: &[
            (9.63, 2.65), // offense skill
            (9.68, 3.23), // offense reading
            (10.03, 3.38), // offense situational
            (9.84, 3.06), // offense adaptation
            (9.88, 3.88), // offense creativity
            (10.24, 3.52), // offense aggressiveness
            (0.01, 0.42), // offense nerve
            (9.63, 2.64), // defense skill
            (9.70, 3.23), // defense reading
            (9.92, 3.41), // defense situational
            (9.77, 3.09), // defense adaptation
            (9.88, 3.87), // defense creativity
            (10.24, 3.52), // defense aggressiveness
            (0.02, 0.42), // defense nerve
            (10.43, 2.97), // game management
            (10.71, 3.16), // strictness
            (9.94, 2.67), // film study
            (0.46, 0.15), // line chemistry
            (10.85, 3.45), // style: risk
            (10.48, 3.49), // style: freedom
            (10.45, 2.86), // style: physical
            (10.46, 2.98), // style: ball hunting
            (10.31, 2.62), // style: mould
            (9.95, 3.48), // sportsmanship
            (10.58, 3.28), // motivation
            (9.98, 3.50), // temper
        ],
        schemes: &[
            (OffScheme::AirRaid, 0.20),
            (OffScheme::PowerGap, 0.19),
            (OffScheme::SpreadOption, 0.15),
            (OffScheme::WestCoast, 0.25),
            (OffScheme::WideZone, 0.21),
        ],
        shells: &[
            (Shell::Cover2, 0.22),
            (Shell::Cover3, 0.31),
            (Shell::ManPressure, 0.24),
            (Shell::Quarters, 0.23),
        ],
    },
    // FBS
    Chart {
        team: 3.0,
        rooms: &[
            r(Position::QB, &[58.2, 52.3, 47.6, 43.6, 40.6, 38.7], 3.6, 3.4, (0.45, 0.08)),
            r(Position::RB, &[64.3, 59.4, 56.5, 53.9, 51.6, 50.0, 48.1, 46.8], 2.3, 2.5, (0.38, 0.20)),
            r(Position::WR, &[66.2, 62.1, 59.7, 57.9, 56.1, 54.7, 53.3, 52.1, 50.9, 49.8, 48.5, 47.4, 46.4, 45.1, 44.0, 43.2], 2.3, 1.8, (0.38, 0.20)),
            r(Position::TE, &[61.6, 56.0, 52.3, 49.0, 46.4, 43.6, 42.0], 3.1, 3.0, (0.38, 0.20)),
            r(Position::OT, &[63.7, 59.5, 56.4, 53.5, 51.3, 49.7, 48.2, 47.4], 3.4, 2.2, (0.45, 0.00)),
            r(Position::IOL, &[63.1, 57.8, 54.7, 51.7, 49.5, 48.0, 46.7], 3.8, 2.6, (0.45, 0.00)),
            r(Position::EDGE, &[64.3, 60.1, 56.9, 54.4, 52.1, 50.6, 49.4, 48.5], 3.2, 2.3, (0.45, 0.00)),
            r(Position::DT, &[61.2, 56.6, 52.9, 50.6, 48.6], 3.9, 2.2, (0.45, 0.00)),
            r(Position::LB, &[62.2, 58.0, 55.3, 53.1, 51.0, 49.1, 47.2, 45.8, 44.2, 42.6, 41.3, 40.0, 38.5], 3.0, 2.1, (0.45, 0.00)),
            r(Position::CB, &[64.4, 60.2, 57.4, 55.0, 53.0, 51.6, 50.5, 49.6], 3.0, 2.1, (0.42, 0.19)),
            r(Position::S, &[62.5, 57.9, 54.5, 52.0, 50.1, 48.5, 47.0, 46.1], 3.1, 2.1, (0.42, 0.19)),
            r(Position::K, &[60.3, 52.3, 47.8], 3.1, 4.5, (0.45, 0.00)),
            r(Position::P, &[59.8, 51.1], 4.5, 5.3, (0.45, 0.00)),
            r(Position::LS, &[63.1, 55.9], 3.7, 4.5, (0.45, 0.00)),
        ],
        staff: &[
            (15.52, 1.47), // offense skill
            (15.53, 2.21), // offense reading
            (16.07, 2.50), // offense situational
            (16.00, 1.96), // offense adaptation
            (15.43, 2.87), // offense creativity
            (10.13, 3.23), // offense aggressiveness
            (0.02, 0.44), // offense nerve
            (15.84, 1.48), // defense skill
            (15.94, 2.25), // defense reading
            (16.22, 2.47), // defense situational
            (16.35, 1.88), // defense adaptation
            (15.68, 2.78), // defense creativity
            (10.18, 3.33), // defense aggressiveness
            (0.03, 0.38), // defense nerve
            (15.90, 2.36), // game management
            (16.64, 2.40), // strictness
            (17.31, 1.53), // film study
            (0.60, 0.18), // line chemistry
            (10.70, 3.48), // style: risk
            (10.32, 2.71), // style: freedom
            (10.47, 3.03), // style: physical
            (10.67, 2.84), // style: ball hunting
            (8.92, 2.60), // style: mould
            (10.44, 3.50), // sportsmanship
            (16.42, 2.41), // motivation
            (9.83, 3.61), // temper
        ],
        schemes: &[
            (OffScheme::AirRaid, 0.10),
            (OffScheme::PowerGap, 0.22),
            (OffScheme::SpreadOption, 0.04),
            (OffScheme::WestCoast, 0.39),
            (OffScheme::WideZone, 0.26),
        ],
        shells: &[
            (Shell::Cover2, 0.10),
            (Shell::Cover3, 0.44),
            (Shell::ManPressure, 0.18),
            (Shell::Quarters, 0.27),
        ],
    },
    // FCS
    Chart {
        team: 1.2,
        rooms: &[
            r(Position::QB, &[51.8, 46.3, 42.4, 38.9, 36.1, 34.3], 3.8, 2.5, (0.47, 0.09)),
            r(Position::RB, &[59.3, 55.8, 53.2, 51.2, 49.4, 47.7, 46.2, 45.3], 2.3, 1.8, (0.46, 0.22)),
            r(Position::WR, &[60.3, 57.3, 55.4, 53.9, 52.8, 51.8, 50.5, 49.5, 48.3, 47.2, 46.2, 45.1, 44.1, 43.4, 42.7, 42.0], 2.5, 1.5, (0.46, 0.22)),
            r(Position::TE, &[56.0, 51.2, 47.7, 44.8, 42.1, 40.1], 2.8, 2.9, (0.46, 0.22)),
            r(Position::OT, &[57.8, 54.2, 51.3, 48.8, 46.7, 44.9, 43.7], 3.0, 2.0, (0.45, 0.00)),
            r(Position::IOL, &[57.4, 53.5, 50.4, 48.0, 46.1, 44.4, 43.3], 3.3, 2.3, (0.45, 0.00)),
            r(Position::EDGE, &[58.5, 55.2, 52.8, 50.7, 48.6, 47.1, 45.9, 45.1], 2.4, 1.9, (0.45, 0.00)),
            r(Position::DT, &[55.4, 51.0, 48.3, 46.4, 44.7], 2.9, 2.6, (0.45, 0.00)),
            r(Position::LB, &[55.1, 51.6, 49.2, 47.4, 45.8, 44.2, 42.9, 41.4, 39.9, 38.8, 37.6, 36.4, 35.6], 2.4, 1.9, (0.45, 0.00)),
            r(Position::CB, &[58.7, 55.4, 53.0, 51.1, 49.3, 47.9, 46.8, 46.2], 2.8, 1.4, (0.46, 0.20)),
            r(Position::S, &[56.2, 52.7, 50.0, 47.8, 46.2, 44.9, 43.5, 42.5], 2.8, 1.8, (0.47, 0.20)),
            r(Position::K, &[54.5, 48.5, 43.6], 3.1, 3.8, (0.45, 0.00)),
            r(Position::P, &[54.1, 47.1], 3.6, 4.1, (0.45, 0.00)),
            r(Position::LS, &[58.3, 51.4], 3.3, 4.1, (0.45, 0.00)),
        ],
        staff: &[
            (14.11, 1.75), // offense skill
            (14.05, 2.46), // offense reading
            (14.71, 2.76), // offense situational
            (14.63, 2.35), // offense adaptation
            (14.36, 3.11), // offense creativity
            (10.23, 3.31), // offense aggressiveness
            (0.01, 0.43), // offense nerve
            (14.36, 1.76), // defense skill
            (14.52, 2.64), // defense reading
            (15.04, 2.66), // defense situational
            (14.77, 2.18), // defense adaptation
            (14.23, 3.16), // defense creativity
            (10.73, 3.46), // defense aggressiveness
            (0.04, 0.44), // defense nerve
            (13.51, 2.51), // game management
            (13.87, 2.66), // strictness
            (13.00, 1.16), // film study
            (0.63, 0.18), // line chemistry
            (11.27, 3.42), // style: risk
            (10.42, 2.87), // style: freedom
            (10.42, 2.87), // style: physical
            (10.82, 3.08), // style: ball hunting
            (9.67, 2.47), // style: mould
            (10.03, 3.41), // sportsmanship
            (14.14, 2.67), // motivation
            (9.87, 3.39), // temper
        ],
        schemes: &[
            (OffScheme::AirRaid, 0.15),
            (OffScheme::PowerGap, 0.20),
            (OffScheme::SpreadOption, 0.10),
            (OffScheme::WestCoast, 0.34),
            (OffScheme::WideZone, 0.22),
        ],
        shells: &[
            (Shell::Cover2, 0.13),
            (Shell::Cover3, 0.38),
            (Shell::ManPressure, 0.24),
            (Shell::Quarters, 0.24),
        ],
    },
    // SmallCollege
    Chart {
        team: 2.4,
        rooms: &[
            r(Position::QB, &[48.6, 43.9, 40.6, 37.9, 35.6, 33.9], 2.9, 2.6, (0.46, 0.08)),
            r(Position::RB, &[55.7, 52.5, 50.3, 48.6, 47.0, 45.5, 44.3, 43.3, 42.1, 41.0], 1.5, 1.7, (0.42, 0.21)),
            r(Position::WR, &[56.3, 53.7, 52.0, 50.7, 49.6, 48.6, 47.7, 46.8, 45.9, 45.1, 44.2, 43.5, 42.7, 42.1, 41.4, 40.7, 39.9, 39.0, 38.3], 1.9, 1.3, (0.42, 0.21)),
            r(Position::TE, &[51.9, 47.7, 44.9, 42.6, 40.5, 38.9, 37.2], 2.6, 2.2, (0.41, 0.21)),
            r(Position::OT, &[53.9, 50.7, 48.4, 46.6, 44.8, 43.4, 42.4, 41.5, 40.6], 2.7, 1.6, (0.45, 0.00)),
            r(Position::IOL, &[52.1, 48.7, 46.6, 44.8, 43.4, 42.3, 41.4], 3.0, 1.7, (0.45, 0.00)),
            r(Position::EDGE, &[54.0, 51.1, 49.0, 47.2, 45.6, 44.2, 43.2, 42.3, 41.6], 2.0, 1.6, (0.45, 0.00)),
            r(Position::DT, &[51.3, 47.4, 45.2, 43.3, 42.3], 2.8, 2.0, (0.45, 0.00)),
            r(Position::LB, &[50.9, 47.9, 45.8, 44.2, 42.8, 41.5, 40.3, 39.2, 38.2, 37.3, 36.5, 35.5, 34.5, 33.8, 33.0], 2.3, 1.6, (0.45, 0.00)),
            r(Position::CB, &[54.5, 51.5, 49.6, 48.0, 46.6, 45.3, 44.3, 43.4, 42.8], 2.0, 1.6, (0.42, 0.19)),
            r(Position::S, &[52.0, 48.7, 46.5, 44.7, 43.2, 42.1, 41.1, 40.3, 39.8], 2.2, 1.7, (0.42, 0.19)),
            r(Position::K, &[48.6, 43.3, 39.6], 3.0, 3.0, (0.45, 0.00)),
            r(Position::P, &[47.9, 42.2], 3.0, 4.1, (0.45, 0.00)),
            r(Position::LS, &[52.7], 0.0, 5.1, (0.45, 0.00)),
        ],
        staff: &[
            (12.87, 2.09), // offense skill
            (12.92, 2.75), // offense reading
            (13.53, 3.00), // offense situational
            (13.28, 2.59), // offense adaptation
            (12.99, 3.47), // offense creativity
            (10.67, 3.40), // offense aggressiveness
            (-0.01, 0.42), // offense nerve
            (12.91, 2.19), // defense skill
            (13.08, 2.80), // defense reading
            (13.35, 3.00), // defense situational
            (13.04, 2.84), // defense adaptation
            (13.19, 3.59), // defense creativity
            (10.39, 3.42), // defense aggressiveness
            (0.02, 0.42), // defense nerve
            (13.62, 2.84), // game management
            (14.09, 2.99), // strictness
            (10.60, 1.22), // film study
            (0.58, 0.20), // line chemistry
            (10.89, 3.35), // style: risk
            (10.45, 3.23), // style: freedom
            (10.61, 2.79), // style: physical
            (10.48, 2.97), // style: ball hunting
            (9.65, 2.51), // style: mould
            (10.18, 3.42), // sportsmanship
            (14.18, 2.97), // motivation
            (10.16, 3.42), // temper
        ],
        schemes: &[
            (OffScheme::AirRaid, 0.18),
            (OffScheme::PowerGap, 0.17),
            (OffScheme::SpreadOption, 0.09),
            (OffScheme::WestCoast, 0.32),
            (OffScheme::WideZone, 0.24),
        ],
        shells: &[
            (Shell::Cover2, 0.17),
            (Shell::Cover3, 0.38),
            (Shell::ManPressure, 0.21),
            (Shell::Quarters, 0.24),
        ],
    },
    // NFL
    Chart {
        team: 0.9,
        rooms: &[
            r(Position::QB, &[83.0, 75.2, 71.1], 2.1, 3.9, (0.48, 0.14)),
            r(Position::RB, &[80.0, 74.9, 72.3], 2.4, 2.3, (0.44, 0.24)),
            r(Position::WR, &[83.6, 79.7, 77.1, 75.0, 72.9], 1.4, 2.2, (0.48, 0.25)),
            r(Position::TE, &[81.6, 76.1, 74.0], 2.2, 2.7, (0.44, 0.24)),
            r(Position::OT, &[85.2, 79.9, 76.8, 74.6], 2.6, 2.4, (0.45, 0.00)),
            r(Position::IOL, &[83.5, 79.9, 77.2, 74.2], 3.0, 1.8, (0.45, 0.00)),
            r(Position::EDGE, &[82.3, 78.2, 75.6, 73.2, 71.2], 2.5, 1.8, (0.45, 0.00)),
            r(Position::DT, &[81.9, 77.2, 73.1, 71.4], 3.6, 1.8, (0.45, 0.00)),
            r(Position::LB, &[81.4, 76.4, 73.3, 71.1, 69.4], 2.2, 2.5, (0.45, 0.00)),
            r(Position::CB, &[82.3, 78.2, 74.5, 72.1], 2.3, 2.3, (0.55, 0.21)),
            r(Position::S, &[81.1, 77.0, 73.5], 2.3, 2.0, (0.53, 0.21)),
            r(Position::K, &[82.5], 0.0, 6.1, (0.45, 0.00)),
            r(Position::P, &[81.4], 0.0, 4.7, (0.45, 0.00)),
            r(Position::LS, &[84.6], 0.0, 3.7, (0.45, 0.00)),
        ],
        staff: &[
            (15.53, 1.61), // offense skill
            (15.87, 2.18), // offense reading
            (15.03, 2.63), // offense situational
            (15.29, 2.21), // offense adaptation
            (15.94, 2.65), // offense creativity
            (10.42, 2.84), // offense aggressiveness
            (0.04, 0.37), // offense nerve
            (15.18, 1.89), // defense skill
            (15.07, 2.51), // defense reading
            (14.66, 2.89), // defense situational
            (15.02, 2.53), // defense adaptation
            (15.12, 2.92), // defense creativity
            (11.15, 3.23), // defense aggressiveness
            (0.05, 0.42), // defense nerve
            (16.88, 1.64), // game management
            (17.67, 1.75), // strictness
            (17.51, 1.50), // film study
            (0.71, 0.15), // line chemistry
            (10.89, 3.67), // style: risk
            (7.84, 2.38), // style: freedom
            (10.69, 2.68), // style: physical
            (9.94, 2.56), // style: ball hunting
            (8.69, 2.55), // style: mould
            (9.66, 3.20), // sportsmanship
            (17.46, 1.66), // motivation
            (10.18, 3.78), // temper
        ],
        schemes: &[
            (OffScheme::AirRaid, 0.31),
            (OffScheme::PowerGap, 0.17),
            (OffScheme::SpreadOption, 0.11),
            (OffScheme::WestCoast, 0.22),
            (OffScheme::WideZone, 0.19),
        ],
        shells: &[
            (Shell::Cover2, 0.19),
            (Shell::Cover3, 0.33),
            (Shell::ManPressure, 0.22),
            (Shell::Quarters, 0.27),
        ],
    },
];
