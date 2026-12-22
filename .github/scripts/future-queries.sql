-- U01 NFL league leaders by year, men in both alumni and people read once
with s as (select year, stats__sacks sk, stats__pass_td pt, stats__pass_yds py, stats__rec_yds ry, stats__rec_td rt, stats__rush_yds ru, stats__fg_made fg from alumni__pro__seasons union all select year, stats__sacks, stats__pass_td, stats__pass_yds, stats__rec_yds, stats__rec_td, stats__rush_yds, stats__fg_made from people__pro__seasons) select year, round(max(sk),1) sacks, max(pt) pass_td, round(max(py)) pass_yds, round(max(ry)) rec_yds, max(rt) rec_td, round(max(ru)) rush_yds from s group by year
-- U02 second best and fifth best by year
with s as (select year, stats__sacks sk, stats__pass_td pt, stats__rec_yds ry, stats__rush_yds ru from alumni__pro__seasons union all select year, stats__sacks, stats__pass_td, stats__rec_yds, stats__rush_yds from people__pro__seasons), a as (select year, sk, row_number() over (partition by year order by sk desc) r from s), b as (select year, pt, row_number() over (partition by year order by pt desc) r from s), c as (select year, ry, row_number() over (partition by year order by ry desc) r from s) select a.year, max(case when a.r=2 then sk end) sk2, max(case when a.r=5 then sk end) sk5, max(case when a.r=20 then sk end) sk20, (select pt from b where b.year=a.year and b.r=5) td5, (select round(ry) from c where c.year=a.year and c.r=5) rec5 from a where a.r<=20 group by a.year
-- U03 the league's best men by year: the top overall and the 5th, 50th, 500th
with h as (select _parent p, year from alumni__pro__seasons where games>=8) select 1
-- U04 who had 25 sacks or more in a season
select a.name, a.player__position pos, s.year, s.games, s.stats__sacks sk, s.stats__snaps_def sn, s.team, a.player__original_potential op from alumni__pro__seasons s join alumni a on a._row=s._parent where s.stats__sacks>=24 order by s.stats__sacks desc limit 40
-- U05 their ratings by season
select a.name, h.age, h.position, round(h.overall_start,1) o0, round(h.overall,1) o1, h.level from alumni__player__history h join alumni a on a._row=h._parent where a.name in ('Patricia Bright','Bobby Linzy','Thomas Elwood Jr.','Tyrone Bethea','Winford Moore') order by a.name,h.age
-- U06 overall of men in the pros by age-year from the yearly history, 1984 pool against later: top 32 by position
select substr(cols,1,3000) c from catalog where tbl='alumni__pro__seasons'
-- U07 sacks a team game by year
with s as (select year, stats__sacks sk from alumni__pro__seasons union all select year, stats__sacks from people__pro__seasons) select year, round(sum(sk),0) sacks from s group by year
-- U08 high school champions with the most titles: who they are
with k as (select _parent p, sum(state_title<>0) t, sum(case when year>=2014 then state_title<>0 end) t2, sum(wins) w, sum(losses) l from high_schools__seasons group by _parent) select h.state, h.name, h.real, h.national, h.private, h.enrollment, h.classification, round(h.prestige,2) pr, k.t, k.t2, k.w, k.l, (select count(*) from high_schools x where x.state=h.state and x.classification=h.classification) in_class from k join high_schools h on h._row=k.p order by k.t desc limit 70
-- U09 high school prestige spread and national schools' titles
select national, count(*) n, round(avg(prestige),3) pr, round(min(prestige),3) lo, round(max(prestige),3) hi from high_schools group by national
-- U10 share of titles won by schools by prestige band, engine years
with k as (select _parent p, sum(state_title<>0) t from high_schools__seasons where year>=2014 group by _parent) select cast(h.prestige*10 as int) band, count(*) schools, sum(t) titles from k join high_schools h on h._row=k.p group by band
-- U11 how often last year's champion repeats, engine years
with c as (select _parent p, year y from high_schools__seasons where state_title<>0) select a.y, count(*) champs, sum(exists(select 1 from c b where b.p=a.p and b.y=a.y-1)) repeat from c a where a.y>=1997 group by a.y
-- U12 lower division championship seasons by founding: Florida's Sun Conference schools
select coalesce(real_name,fictional_name) n, division, conference, state, (select sum(national_title<>0) from programs__seasons s where s._parent=q._row) nat, round(prestige,3) pr, round(prestige_start,3) p0, enrollment, academic_tier from programs q where division in ('NAIA') order by nat desc limit 25
-- U13 talent by state for NAIA: average strength and prestige
select q.state, count(*) n, round(avg(prestige),4) pr, round(avg((select avg(strength) from programs__seasons s where s._parent=q._row and s.year>=2015)),2) st from programs q where q.division='NAIA' group by q.state order by st desc
-- U14 JUCO the same
select q.state, count(*) n, round(avg(prestige),4) pr, round(avg((select avg(strength) from programs__seasons s where s._parent=q._row and s.year>=2015)),2) st from programs q where q.division='JUCO' group by q.state order by st desc
-- U15 NFL club value and price by year
select year, round(avg(value)/1e9,3) val, round(avg(price),1) price, round(avg(attendance*1.0/max(home_games,1))) crowd, round(avg(capacity)) cap from finance__nfl__seasons where year>=1996 group by year
