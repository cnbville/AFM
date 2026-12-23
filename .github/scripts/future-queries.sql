-- F01 programs, leagues and independents by year and division
with ps as (select s.year y, coalesce(s.division,h._2,q.division) d, coalesce(s.conference,h._3,q.conference) c from programs__seasons s join programs q on q._row=s._parent left join programs__history h on h._parent=s._parent and s.year between h._0 and h._1 where s.wins+s.losses>0) select y,d,count(*) n,count(distinct c) leagues,sum(c='Independent') independents from ps where y in (2005,2015,2024,2025,2026,2028,2030,2032,2034,2035,2040,2044,2045) group by y,d
-- F02 every applied change
select * from changes__applied
-- F04 size of each FBS league by year
with ps as (select s.year y, coalesce(s.conference,h._3,q.conference) c from programs__seasons s join programs q on q._row=s._parent left join programs__history h on h._parent=s._parent and s.year between h._0 and h._1 where coalesce(s.division,h._2,q.division)='FBS' and s.wins+s.losses>0) select c, sum(y=2025) y25, sum(y=2027) y27, sum(y=2030) y30, sum(y=2035) y35, sum(y=2040) y40, sum(y=2045) y45 from ps group by c
-- F05 champions by division
with ps as (select s.year y, coalesce(s.division,h._2,q.division) d, s.national_title nt, coalesce(q.real_name,q.fictional_name) n, s.wins w, s.losses l from programs__seasons s join programs q on q._row=s._parent left join programs__history h on h._parent=s._parent and s.year between h._0 and h._1 where s.year>=2020) select d, group_concat(y||' '||n||' '||w||'-'||l,'; ') from (select * from ps where nt<>0 order by d,y) group by d
-- F06 NFL money by year
with y as (select _parent t, year, l from finance__nfl__years), s as (select t, year, (select sum(value) from json_each(l) where key<10) inc, (select sum(value) from json_each(l) where key>=10) cost, json_extract(l,'$[10]') cash from y) select year, count(*) clubs, round(avg(inc)/1e6,1) income, round(avg(cost)/1e6,1) cost, round(avg(inc-cost)/1e6,1) profit, round(min(inc-cost)/1e6,1) worst, round(max(inc-cost)/1e6,1) best, round(avg(cash)/1e6,1) players from s where year>=2019 group by year
-- F08 college money by year and division, line by line for FBS
with s as (select q.division d, y.year, (select sum(value) from json_each(y.l) where key<11) inc, (select sum(value) from json_each(y.l) where key>=11) cost from finance__college__years y join finance__college c on c._row=y._parent join programs q on q._row=c._row where y.year>=2019) select d, year, round(avg(inc)/1e6,2) income, round(avg(cost)/1e6,2) cost, sum(inc<cost) losers, count(*) n from s group by d,year
-- F12 awards by position from 2015
select _1 a, _0 y, _3 who from nfl_book__awards where _1 in ('MVP','Defensive Player of the Year') and _0>=2020 order by _1,_0
-- F13 NFL records with their years
select stat, career, round(value) v, holder, year from nfl_book__records
-- F16 NFL clubs and names, cities
select n._row, n.name, c.home__name, c.home__capacity, c.home__opened, round(c.value/1e9,2) v, c.votes_lost from nfl n join finance__nfl c on c._row=n._row
-- F18 prestige by division and year: mean, spread, top, moved
select q.division d, h._0 y, count(*) n, round(avg(h._1),3) m, round(max(h._1),3) hi, round(sqrt(avg(h._1*h._1)-avg(h._1)*avg(h._1)),4) sd from programs__prestige_history h join programs q on q._row=h._parent where h._0 in (1996,2005,2015,2025,2030,2035,2040,2045) group by 1,2
-- H01 every FBS program's pull parts
select q.real_name n, q.conference c, q.state st, s.code, round(q.fans,3) f, round(q.prestige,3) p, round(q.tradition,3) t, q.enrollment e from programs q left join states s on s._row=q.state where q.division='FBS' order by c, n
-- H03 media deals and leagues' moves
select event__when__date d, event__text t from log_events where event__text like '%media deal%' or event__text like '%joins the%' or event__text like '%leaves the%' or event__text like '%leave the%' limit 120
-- H05 college title share by league, 2026 on
select conference c, sum(national_title) t, count(*) n from programs__seasons where division='FBS' and year>=2026 group by 1
-- J02 SEC, Big Ten, Sun Belt league games by season
select g.season, a.conference c, count(*) n, group_concat(p.real_name||'>'||q.real_name,';') g from log_games g join programs p on p._row=g.home join programs q on q._row=g.away join programs__seasons a on a._parent=p._row and a.year=g.season join programs__seasons b on b._parent=q._row and b.year=g.season and b.conference=a.conference where a.division='FBS' and b.division='FBS' and g.level like '%ollege%' and a.conference in ('SEC','Big Ten','MAC') and g.season>=2026 group by 1,2
-- J04 new programs: seasons after the start
select q.real_name n, q.division d, q.state s, q.conference c, count(*) yrs, sum(y.wins) w, sum(y.losses) l, sum(y.conference_title) ct, sum(y.national_title) nt, min(y.year) f from new_teams__programs t join programs q on q._row=t.program join programs__seasons y on y._parent=q._row and y.year>=2027 group by q._row order by d
-- J05 independents' seasons: games played and playoff trips
select y.year, y.division d, count(*) n, round(avg(y.wins+y.losses),1) g, round(avg(y.wins*1.0/(y.wins+y.losses)),3) wp, sum(y.conference_title) ct from programs__seasons y where y.conference='Independent' and y.year>=2027 group by 1,2
-- J08 national champions' boys: high school state titles 2026 on
select t.c titles, count(*) schools from (select _parent, sum(state_title) c from high_schools__seasons where year>=2026 group by 1) t group by 1 order by 1
-- J09 Hall by position, all classes
select _3 pos, count(*) n from nfl_book__hall group by 1
-- stop
