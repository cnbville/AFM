-- F00 log tables' columns
select tbl, rows, substr(cols,1,700) c from catalog where tbl in ('log_games','log_programs','log_news','log_world','log_events','log_nfl','changes__applied','realign','log_exits','log_people') or tbl glob 'changes*' or tbl glob 'rivalr*' or tbl glob 'new_teams*'
-- F01 programs, leagues and independents by year and division
with ps as (select s.year y, coalesce(s.division,h._2,q.division) d, coalesce(s.conference,h._3,q.conference) c from programs__seasons s join programs q on q._row=s._parent left join programs__history h on h._parent=s._parent and s.year between h._0 and h._1 where s.wins+s.losses>0) select y,d,count(*) n,count(distinct c) leagues,sum(c='Independent') independents from ps where y in (2005,2015,2024,2025,2026,2028,2030,2032,2034,2035,2040,2044,2045) group by y,d
-- F02 every applied change
select * from changes__applied
-- F03 conference moves told in the calendar's rule changes
select substr(text,1,200) t, min(year) y from news where text like '%accepts an invitation%' or text like '%officially%' group by t order by y limit 80
-- F04 size of each FBS league by year
with ps as (select s.year y, coalesce(s.conference,h._3,q.conference) c from programs__seasons s join programs q on q._row=s._parent left join programs__history h on h._parent=s._parent and s.year between h._0 and h._1 where coalesce(s.division,h._2,q.division)='FBS' and s.wins+s.losses>0) select c, sum(y=2025) y25, sum(y=2027) y27, sum(y=2030) y30, sum(y=2035) y35, sum(y=2040) y40, sum(y=2045) y45 from ps group by c
-- F05 champions by division
with ps as (select s.year y, coalesce(s.division,h._2,q.division) d, s.national_title nt, coalesce(q.real_name,q.fictional_name) n, s.wins w, s.losses l from programs__seasons s join programs q on q._row=s._parent left join programs__history h on h._parent=s._parent and s.year between h._0 and h._1 where s.year>=2020) select d, group_concat(y||' '||n||' '||w||'-'||l,'; ') from (select * from ps where nt<>0 order by d,y) group by d
-- F06 NFL money by year
with y as (select _parent t, year, l from finance__nfl__years), s as (select t, year, (select sum(value) from json_each(l) where key<10) inc, (select sum(value) from json_each(l) where key>=10) cost, json_extract(l,'$[10]') cash from y) select year, count(*) clubs, round(avg(inc)/1e6,1) income, round(avg(cost)/1e6,1) cost, round(avg(inc-cost)/1e6,1) profit, round(min(inc-cost)/1e6,1) worst, round(max(inc-cost)/1e6,1) best, round(avg(cash)/1e6,1) players from s where year>=2019 group by year
-- F07 NFL value, price, crowd
select year, round(avg(value)/1e9,3) val, round(min(value)/1e9,2) lo, round(max(value)/1e9,2) hi, round(avg(price),1) price, round(avg(waitlist)) wait, round(avg(attendance*1.0/max(home_games,1))) crowd from finance__nfl__seasons where year>=2019 group by year
-- F08 college money by year and division, line by line for FBS
with s as (select q.division d, y.year, (select sum(value) from json_each(y.l) where key<11) inc, (select sum(value) from json_each(y.l) where key>=11) cost from finance__college__years y join finance__college c on c._row=y._parent join programs q on q._row=c._row where y.year>=2019) select d, year, round(avg(inc)/1e6,2) income, round(avg(cost)/1e6,2) cost, sum(inc<cost) losers, count(*) n from s group by d,year
-- F09 FBS money lines
select y.year, j.key line, round(avg(j.value)/1e6,2) m from finance__college__years y join finance__college c on c._row=y._parent join programs q on q._row=c._row, json_each(y.l) j where q.division='FBS' and y.year in (2024,2025,2027,2030,2035,2040,2045) group by y.year, j.key
-- F10 reserves by division
select q.division d, s.year, round(avg(s.reserves)/1e6,2) res, round(min(s.reserves)/1e6,1) lo, round(max(s.reserves)/1e6,1) hi, sum(s.reserves<0) neg, count(*) n from finance__college__seasons s join finance__college c on c._row=s._parent join programs q on q._row=c._row where s.year in (2005,2015,2024,2026,2030,2035,2040,2045) group by 1,2
-- F11 league opponents: how many years between meetings, 2027 on, FBS leagues
with g as (select season y, min(home,away) a, max(home,away) b from log_games where stream='college' and season between 2027 and 2035 and coalesce(kind,'regular')='regular'), m as (select distinct s.year y, s._parent p, coalesce(s.conference,q.conference) c from programs__seasons s join programs q on q._row=s._parent where s.year between 2027 and 2035 and coalesce(s.division,q.division)='FBS'), pr as (select x.c, x.p a, z.p b, count(*) yrs from m x join m z on x.y=z.y and x.c=z.c and x.p<z.p where x.c<>'Independent' group by 1,2,3), k as (select pr.*, (select count(distinct y) from g where (g.a=pr.a-1 and g.b=pr.b-1)) met from pr where yrs=9) select c, met, count(*) pairs from k group by c, met
-- F12 awards by position from 2015
select _1 a, _0 y, _3 who from nfl_book__awards where _1 in ('MVP','Defensive Player of the Year') and _0>=2020 order by _1,_0
-- F13 NFL records with their years
select stat, career, round(value) v, holder, year from nfl_book__records
-- F14 pro hall classes by year
select _0 y, count(*) n, group_concat(_3) from nfl_book__hall group by y
-- F15 rule book
select * from rules
-- F16 NFL clubs and names, cities
select n._row, n.name, c.home__name, c.home__capacity, c.home__opened, round(c.value/1e9,2) v, c.votes_lost from nfl n join finance__nfl c on c._row=n._row
-- F17 projects of the NFL
select * from finance__projects where owner__Nfl is not null
-- F18 prestige by division and year: mean, spread, top, moved
select q.division d, h._0 y, count(*) n, round(avg(h._1),3) m, round(max(h._1),3) hi, round(sqrt(avg(h._1*h._1)-avg(h._1)*avg(h._1)),4) sd from programs__prestige_history h join programs q on q._row=h._parent where h._0 in (1996,2005,2015,2025,2030,2035,2040,2045) group by 1,2
-- F19 coaches' pay by year from the money lines: line numbers beyond 10 for the NFL
select y.year, j.key line, round(avg(j.value)/1e6,2) m from finance__nfl__years y, json_each(y.l) j where y.year in (2024,2025,2028,2030,2035,2040,2045) group by y.year, j.key
-- G01 today's pros: the best rating at each skill by position (index in Attr::ALL), the 20th best, the 100th
with v as (select player__position pos, j.key k, j.value v, row_number() over (partition by player__position, j.key order by j.value desc) rn from people, json_each(player__attributes) j where stage='Pro' and player__position in ('QB','RB','WR','TE','EDGE','DT','CB','K')) select pos, k, round(max(v)) best, round(max(case when rn=20 then v end)) r20, round(max(case when rn=100 then v end)) r100, count(*) n from v group by pos, k having best>=88 order by pos, best desc
-- G02 log_games columns
select sql from sqlite_master where name='log_games'
-- G03 FBS league strength by year
select y.conference c, y.year, count(*) n, round(avg(y.strength),1) s, sum(y.national_title) t from programs__seasons y where y.division='FBS' and y.year in (1996,2005,2015,2025,2030,2035,2040,2045) group by 1,2
-- G04 programs with no seasons in the last year that had one the year before
select q.real_name, q.division, max(y.year) last from programs q join programs__seasons y on y._parent=q._row group by q._row having last<(select max(year) from programs__seasons)
-- G05 today's pros: strength (3) and speed (0) of the blockers and the men they block, median
with v as (select player__position pos, j.key k, j.value v, row_number() over (partition by player__position, j.key order by j.value desc) rn, count(*) over (partition by player__position, j.key) n from people, json_each(player__attributes) j where stage='Pro' and player__position in ('OT','IOL','DT','EDGE','LB','CB','S','WR') and j.key in (0,1,3,33,34,29,30,37)) select pos, k, n, round(max(v)) best, round(max(case when rn=n/20 then v end)) top5, round(max(case when rn=n/2 then v end)) med from v group by pos, k
-- G06 overall of today's pros
with v as (select player__position pos, overall v, row_number() over (partition by player__position order by overall desc) rn, count(*) over (partition by player__position) n from people where stage='Pro') select pos, n, round(max(v),1) best, round(max(case when rn=n/20 then v end),1) top5, round(max(case when rn=n/2 then v end),1) med from v group by pos
