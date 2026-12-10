-- L1 round 5: NFL games in the game log
select season, stream, level, kind, count(*) from log_games group by season, stream, level, kind order by season, stream, kind
select season, kind, week, home, away, home_pts, away_pts, json_extract(line, '$[0]') spread, neutral, round from log_games where level = 'nfl' or stream = 'nfl' or league = 'NFL' order by season, week
