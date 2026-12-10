-- round 2: realism read queries (dev run on seed 321)
select m.name, group_concat(p.name, ', ') from sqlite_master m, pragma_table_info(m.name) p where m.type='table' and m.name in ('programs','programs__prestige_history','nfl_season__results','nfl_prev__results','nfl_champions','nfl','coaches__history','log_history') group by m.name
select * from nfl_season__results limit 2
select * from nfl_champions limit 3
select * from programs__prestige_history limit 3
select kind, count(*) n, min(year), max(year) from news group by kind order by n desc limit 40
select m.name from sqlite_master m, pragma_table_info(m.name) p where m.type='table' and p.name='text' and m.name not like 'calendar__events%' and m.name not like '%refs'
-- scoring and team spread by division, 2016-2025 (team seasons)
with ps as (select s.year, coalesce(s.division, h._2, p.division) div, s.totals__games g, s.totals__points_for pf, s.totals__points_against pa from programs__seasons s join programs p on p._row = s._parent left join programs__history h on h._parent = s._parent and s.year between h._0 and h._1) select div, count(*) n, round(sum(pf)*1.0/sum(g),2) ppg, round(sqrt(avg(((pf-pa)*1.0/g)*((pf-pa)*1.0/g)) - avg((pf-pa)*1.0/g)*avg((pf-pa)*1.0/g)),2) margin_sd from ps where year between 2016 and 2025 and g > 0 group by div order by n desc
-- FBS champions by year
with ps as (select s.year, coalesce(s.division, h._2, p.division) div, s.national_title nt, coalesce(p.real_name, p.fictional_name) name, coalesce(s.conference, h._3, p.conference) conf from programs__seasons s join programs p on p._row = s._parent left join programs__history h on h._parent = s._parent and s.year between h._0 and h._1) select year, name, conf from ps where div = 'FBS' and nt and nt <> 0 order by year
-- home teams in college games 2024-25 (regular season, not neutral, same division)
with g as (select home, away, division, kind, conference, site__state st, played__score sc, played__home_won hw from college__games union all select home, away, division, kind, conference, site__state, played__score, played__home_won from college_prev__games) select g.division, g.conference conf_game, count(*) n, round(avg(hw),3) home_win, round(avg(json_extract(sc,'$[0]') - json_extract(sc,'$[1]')),2) margin, round(avg(json_extract(sc,'$[0]') + json_extract(sc,'$[1]'))/2,2) ppg from g join programs ph on ph._row = g.home join programs pa on pa._row = g.away where g.kind = 'Regular' and coalesce(g.st,'') = '' and sc is not null and ph.division = pa.division group by g.division, g.conference order by n desc limit 14
-- 1,000-yard receivers and rushers at FBS by season
select year, count(distinct program) teams, sum(json_extract(s,'$[27]') >= 1000) rec1000, sum(json_extract(s,'$[17]') >= 1000) rush1000, max(json_extract(s,'$[27]')) top_rec from stats__seasons where division = 'FBS' and year >= 2012 group by year order by year
-- 1,000-yard receivers in the NFL by season (people and alumni, a man's teams added)
with r as (select _parent pid, year, sum(stats__rec_yds) y from people__pro__seasons group by _parent, year union all select -1 - _parent, year, sum(stats__rec_yds) from alumni__pro__seasons group by _parent, year) select year, sum(y >= 1000) n1000, sum(y >= 1500) n1500, max(y) top from r where year >= 2012 group by year order by year
-- NFL head coach changes a year
with x as (select year, team, coach, lag(coach) over (partition by team order by year) prev from nfl_seasons) select year, sum(coach <> prev) changes from x where prev is not null and year >= 2006 group by year order by year
-- NFL club sales and the head coach two seasons on
with s as (select nfl_team t, cast(strftime('%Y', date(when__date*86400,'unixepoch')) as int) y, date(when__date*86400,'unixepoch') d from calendar__history where text like '%approve the sale%') select s.d, (select name from nfl where _row = s.t) club, (select coach from nfl_seasons where team = s.t and year = s.y) c0, (select coach from nfl_seasons where team = s.t and year = s.y + 1) c1, (select coach from nfl_seasons where team = s.t and year = s.y + 2) c2, (select office__gm__since from clubs where _row = s.t) gm_since from s order by s.d
select office__gm__since since, count(*) clubs, sum(office__gm_changes) changes from clubs group by 1 order by 1
