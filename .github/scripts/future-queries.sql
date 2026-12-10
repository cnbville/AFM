-- L1 round 6: NFL games 2029-2031
select season, kind, week, home, away, home_pts, away_pts, json_extract(line, '$[0]') spread, neutral, round from log_games where level = 'nfl' and kind <> 'preseason' and season between 2029 and 2031 order by season, week
-- L1 round 6: NFL games 2032-2034
select season, kind, week, home, away, home_pts, away_pts, json_extract(line, '$[0]') spread, neutral, round from log_games where level = 'nfl' and kind <> 'preseason' and season between 2032 and 2034 order by season, week
