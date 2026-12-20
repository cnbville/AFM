# Team short names: how it works today
Checked against main at 5c8c2eb on 2026-12-20.

Every screen that writes a team in a few letters (the commit reveal's hats, a crest, a chart's foot in the game plan, the find race's buttons) asks one function for them.

## Quick answers
- Where do a team's letters come from? `views::short_name` (`crates/afm-game/src/views.rs`): the team's real letters from `data/real-world/team_abbreviations.csv` where the file has the team, else a rule (`rule_short`).
- Which schools have real letters? All 670 FBS, FCS, Division II and Division III schools, as ESPN's standings pages wrote them on 2026-12-20 ("OSU", "OKST", "ORST", "MSU", "MSST", "UTC"). No two share them (`views.rs`, test `every_ncaa_school_has_its_own_letters`).
- Which don't? NAIA schools and junior colleges (ESPN has no page for them) and the fictional schools of a fictional world: they take the rule.
- How does a club get its letters? By its full name first, for the clubs that share a home ("NYG", "NYJ", "LAR", "LAC", the Los Angeles Raiders "RAI"), then by its home as `franchise::split_name` cuts it ("JAX", "KC", "STL" for both St. Louis clubs, "PHO", "OAK", "SD", "WAS").
- Do the old homes have letters? Yes: St. Louis, Phoenix, Oakland and San Diego are in the file, so an old club's letters follow its name that season.
- What about a fictional club? It keeps its real home, so it takes that home's letters ("Jacksonville" anything is "JAX"); a fictional New York or Los Angeles club takes the rule.
- Other leagues? The CFL's nine homes ("WPG", "SSK", "CGY", "MTL") and the UFL's homes the rule gets wrong ("BHAM", "MICH", "ARL", "DC", "SA", "MEM") are in the file; every other league's home takes the rule ("ORL").
- Can two teams on one page still read alike? Only where the rule makes both, below Division III or in a minor league. The find race's buttons still part any two that clash (`crates/afm-game/src/lane_find/race.rs`, `unique_shorts`).

## The rule
For a team the file doesn't have (`views.rs`, `rule_short`):
- A club: the first three letters of a one-word home ("ORL"), else its initials ("SA"); New York and Los Angeles add the nickname's first letter ("NYS").
- A school: a name in capitals stays ("UCLA"), so does one of four letters or fewer ("IOWA"); a State takes its initials and "SU", an A&M its initials and "AMU"; two words or more their initials ("HCC" for Hinds CC); one word its first three letters ("TAY"). A state in brackets is left out.

## Where the knobs are
- `data/real-world/team_abbreviations.csv`: one row a team, with its source: a school by its name in colleges.csv (kind college), a club by its full name (kind club) or a home (kind city).

## Related pages
- [logos.md](logos.md): logos and the drawn mark.
