-- L1 round 3: every playoff club by season with its record and how far it went
select year, team, wins, losses, ties, round from nfl_seasons where round > 0 order by year, round desc, wins desc
-- L1 round 3: playoff games kept in the book's game log (last seasons)
select name from sqlite_master where type = 'table' and name like 'log_games%'
select count(*), min(_0), max(_0) from log_games
