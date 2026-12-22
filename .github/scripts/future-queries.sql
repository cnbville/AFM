-- J01 a sample of college league games
select season, home, away, divisions, level, kind, conference_game from log_games where season=2030 and conference_game=1 limit 5
-- J02 SEC, Big Ten, Sun Belt league games by season
select g.season, a.conference c, count(*) n, group_concat(p.real_name||'>'||q.real_name,';') g from log_games g join programs p on p._row=g.home join programs q on q._row=g.away join programs__seasons a on a._parent=p._row and a.year=g.season join programs__seasons b on b._parent=q._row and b.year=g.season and b.conference=a.conference where a.division='FBS' and b.division='FBS' and g.level like '%ollege%' and a.conference in ('SEC','Big Ten','MAC') and g.season>=2026 group by 1,2
-- J03 levels
select level, kind, count(*) n from log_games group by 1,2 order by 3 desc limit 30
-- J04 new programs: seasons after the start
select q.real_name n, q.division d, q.state s, q.conference c, count(*) yrs, sum(y.wins) w, sum(y.losses) l, sum(y.conference_title) ct, sum(y.national_title) nt, min(y.year) f from new_teams__programs t join programs q on q._row=t.program join programs__seasons y on y._parent=q._row and y.year>=2027 group by q._row order by d
-- J05 independents' seasons: games played and playoff trips
select y.year, y.division d, count(*) n, round(avg(y.wins+y.losses),1) g, round(avg(y.wins*1.0/(y.wins+y.losses)),3) wp, sum(y.conference_title) ct from programs__seasons y where y.conference='Independent' and y.year>=2027 group by 1,2
-- J06 high schools closed or shrunk: enrollment spread and boys
select national, count(*) n, avg(enrollment) e from high_schools group by 1
-- J07 class sizes by year in the state rows
select sql from sqlite_master where name in ('states','high_schools')
-- J08 national champions' boys: high school state titles 2026 on
select t.c titles, count(*) schools from (select _parent, sum(state_title) c from high_schools__seasons where year>=2026 group by 1) t group by 1 order by 1
-- J09 Hall by position, all classes
select _3 pos, count(*) n from nfl_book__hall group by 1
