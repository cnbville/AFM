-- L1 champions: schema
select 'nfl_seasons', group_concat(name, ', ') from pragma_table_info('nfl_seasons')
select 'nfl_champions', group_concat(name, ', ') from pragma_table_info('nfl_champions')
select 'people__pro__seasons', group_concat(name, ', ') from pragma_table_info('people__pro__seasons')
select 'people__player__history', group_concat(name, ', ') from pragma_table_info('people__player__history')
select 'people', substr(group_concat(name, ', '),1,3000) from pragma_table_info('people')
select 'log_clubs', group_concat(name, ', ') from pragma_table_info('log_clubs')
select key, substr(value,1,200) from book_meta
-- L1 champions by year with record, coach and how many clubs won more
select c._0 year, c._1 team, s.wins, s.losses, s.ties, s.coach, (select count(*) from nfl_seasons t where t.year = c._0 and t.wins > s.wins) more_wins, (select n.wins from nfl_seasons n where n.year = c._0 + 1 and n.team = c._1) next_wins from nfl_champions c left join nfl_seasons s on s.year = c._0 and s.team = c._1 order by 1
-- L1 titles by club and by coach
select _1 team, count(*) titles, group_concat(_0, ' ') years from nfl_champions group by _1 order by titles desc
select s.coach, count(*) titles, group_concat(c._0, ' ') years from nfl_champions c join nfl_seasons s on s.year = c._0 and s.team = c._1 group by s.coach order by titles desc limit 12
-- L1 per season: win share sd, 13+ and 3- win clubs, most wins, playoff rounds present
with s as (select year, team, (wins + 0.5 * ties) * 1.0 / (wins + losses + ties) w, wins from nfl_seasons where wins + losses + ties > 0) select year, count(*) n, round(sqrt(avg(w * w) - avg(w) * avg(w)), 3) sd, sum(wins >= 13) w13, sum(wins <= 3) w3, max(wins) mx from s group by year order by year
-- L1 year to year win share correlation, pooled and mean of seasons, by era
with s as (select year, team, (wins + 0.5 * ties) * 1.0 / (wins + losses + ties) w from nfl_seasons where wins + losses + ties > 0), pr as (select b.year, a.w x, b.w y from s a join s b on b.team = a.team and b.year = a.year + 1), co as (select year, (avg(x * y) - avg(x) * avg(y)) / sqrt((avg(x * x) - avg(x) * avg(x)) * (avg(y * y) - avg(y) * avg(y))) r from pr group by year having count(*) > 5) select case when year < 2010 then 'a <2010' when year < 2020 then 'b 2010s' when year < 2026 then 'c 2020-25' else 'd 2026+' end era, count(*) seasons, round(avg(r), 3) mean_r from co group by 1 union all select 'all', count(*), round(avg(r), 3) from co
-- L1 win share two and three seasons on (persistence of the top)
with s as (select year, team, (wins + 0.5 * ties) * 1.0 / (wins + losses + ties) w, wins from nfl_seasons where wins + losses + ties > 0), r as (select year, team, w, rank() over (partition by year order by w desc) rk from s) select case when r.rk = 1 then '1 best' when r.rk <= 4 then '2 top 2-4' when r.rk <= 8 then '3 top 5-8' else '4 rest' end grp, count(*) n, round(avg(r.w), 3) w0, round(avg(n1.w), 3) w1, round(avg(n2.w), 3) w2, round(avg(n3.w), 3) w3 from r left join s n1 on n1.team = r.team and n1.year = r.year + 1 left join s n2 on n2.team = r.team and n2.year = r.year + 2 left join s n3 on n3.team = r.team and n3.year = r.year + 3 group by 1 order by 1
-- L1 how far the champion's club went the next season (round 0 out, 5 champion)
select n.round, count(*) from nfl_champions c join nfl_seasons n on n.year = c._0 + 1 and n.team = c._1 group by n.round
-- L1 playoff: share of titles by regular-season wins rank
with r as (select year, team, wins, rank() over (partition by year order by wins desc) rk from nfl_seasons) select case when r.rk = 1 then 'most wins (tied incl)' when r.rk <= 3 then 'rank 2-3' when r.rk <= 6 then 'rank 4-6' else 'rank 7+' end grp, count(*) from nfl_champions c join r on r.year = c._0 and r.team = c._1 group by 1
-- L1 one log_clubs row's shape
select season, team, length(more('log_clubs', _more)) len from log_clubs order by season limit 3
select substr(more('log_clubs', _more), 1, 3000) from log_clubs where season = 2025 limit 1
