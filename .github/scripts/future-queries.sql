-- S01 tables and columns
select tbl, rows, substr(cols,1,1500) c from catalog where tbl in ('programs','high_schools') or tbl glob 'high_schools__*' or tbl glob 'stats__books*' or tbl glob 'stats__h*' or tbl glob 'nfl_book*' or tbl glob 'finance__*' or tbl glob 'changes*' or tbl glob 'rules*' or tbl glob 'states*' or tbl in ('news','nfl_champions','nfl_seasons','nfl','clubs','realign','programs__seasons','programs__history','programs__season_records','programs__prestige_history')
-- N01 programs banned or cut in 2025 by division (era)
select division, count(*) n, sum(era__ban_until>=2025) banned, sum(era__cut_until>=2025 and era__cut>0) cut from programs group by division
-- N02 champions by home state and level
with ps as (select s.year y, coalesce(s.division,h._2,q.division) d, s.national_title nt, q.state st from programs__seasons s join programs q on q._row=s._parent left join programs__history h on h._parent=s._parent and s.year between h._0 and h._1) select d, group_concat(st||' '||n, ', ') from (select d, st, count(*) n from ps where nt and nt<>0 group by d,st order by d,n desc) group by d
-- N03 D3 and NAIA strength: win share held 10 years, best 20 programs by wins since 2000
with ps as (select s._parent p, s.year y, coalesce(s.division,h._2,q.division) d, s.wins w, s.losses l, s.national_title nt, s.conference_title ct, coalesce(q.real_name,q.fictional_name) n from programs__seasons s join programs q on q._row=s._parent left join programs__history h on h._parent=s._parent and s.year between h._0 and h._1 where s.year>=2000), t as (select d, n, sum(w) w, sum(l) l, sum(nt<>0) nt, sum(ct<>0) ct, row_number() over (partition by d order by sum(w)*1.0/sum(w+l) desc) r from ps group by d,p) select d, group_concat(n||' '||w||'-'||l||' ('||nt||' nat, '||ct||' conf)','; ') from (select * from t where r<=8 order by d,r) group by d
-- N04 conference titles: share won by the league's best program, by division, leagues with 15+ seasons
with ps as (select s._parent p, s.year y, coalesce(s.division,h._2,q.division) d, coalesce(s.conference,h._3,q.conference) c, s.conference_title ct from programs__seasons s join programs q on q._row=s._parent left join programs__history h on h._parent=s._parent and s.year between h._0 and h._1), k as (select d,c,p,sum(ct<>0) t from ps group by d,c,p), l as (select d,c,max(t) m,sum(t) s,count(*) n,sum(t>0) winners from k group by d,c having s>=15) select d, count(*) leagues, round(avg(m*1.0/s),3) best_share, round(avg(winners*1.0/n),2) members_with_a_title, max(m) from l group by d
-- N05 longest losing and winning programs since 2005: share of programs under .200 and over .800 over 20 years
with ps as (select s._parent p, coalesce(s.division,q.division) d, sum(s.wins) w, sum(s.losses) l from programs__seasons s join programs q on q._row=s._parent where s.year>=2005 group by 1,2) select d, count(*) n, round(sqrt(avg(1.0*w/(w+l)*w/(w+l))-avg(1.0*w/(w+l))*avg(1.0*w/(w+l))),3) sd, round(max(1.0*w/(w+l)),3) hi, round(min(1.0*w/(w+l)),3) lo from ps where w+l>=150 group by d
-- N06 high school state champions: repeat and dynasties
select count(*) seasons, sum(state_title<>0) titles from high_schools__seasons
-- N07 high school: titles by school, the most
with k as (select _parent p, sum(state_title<>0) t, count(*) n from high_schools__seasons group by _parent) select t titles, count(*) schools from k group by t order by t
-- N08 high school hold of win share, lags 1,2,5,10
with s as (select _parent p, year y, wins*1.0/(wins+losses) w from high_schools__seasons where wins+losses>=7), pr as (select a.w a,b.w b,b.y-a.y lag from s a join s b on a.p=b.p and b.y-a.y in (1,2,5,10)) select lag,count(*) n,round((avg(a*b)-avg(a)*avg(b))/sqrt((avg(a*a)-avg(a)*avg(a))*(avg(b*b)-avg(b)*avg(b))),3) r from pr group by lag
-- N09 high school season win share by year: spread, unbeaten, winless
select year, count(*) n, round(sqrt(avg(1.0*wins/(wins+losses)*wins/(wins+losses))-0.25),3) sd, sum(losses=0) unbeaten, sum(wins=0) winless, round(avg(json_extract(points,'$[0]')*1.0/(wins+losses)),1) ppg from high_schools__seasons where wins+losses>0 group by year
-- N10 awards by name and position
select * from stats__honors__awards limit 5
-- N11 the hall
select * from stats__hall order by year desc limit 40
-- N12 the NFL hall by year and position
select * from nfl_book__hall limit 200
-- N13 NFL records
select * from nfl_book__records
-- N14 NFL awards
select _1 a, _0 y, _3 who from nfl_book__awards where _1 in ('MVP','Defensive Player of the Year','Offensive Player of the Year') order by _1,_0
-- N15 books
select * from stats__books limit 5
-- N16 bowls and playoffs
panels 12 %bowl%
panels 12 %record%
panels 8 %conference title%
panels 8 %dynast%
panels 8 %hall of fame%
