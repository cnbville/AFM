-- R01 NFL records broken, every one
select _0 y,_1 what,_2 who,round(_3,0) v from nfl_book__broken order by _1,_0
-- R02 tables that hold pro seasons
select tbl, rows, substr(cols,1,900) c from catalog where tbl glob '*pro*seasons*' or tbl glob 'alumni*' or tbl glob '*retired*' or tbl glob 'stats__careers*' or tbl glob 'stats__*lines*'
-- R03 every stats table
select tbl, rows, substr(cols,1,300) c from catalog where tbl glob 'stats__*'
-- R04 college book keys by scope, FBS season marks
select _key, _0__value v, _0__name who, _0__year y, _0__games g, _1__value v2, _1__year y2, _2__value v3, _2__year y3 from stats__books where _key like '%Season%' and (_key like '%"Division":"FBS"%' or _key like '%National%' or _key like '%"Division":["FBS%') limit 60
-- R05 kinds of keys
select substr(_key,1,24) k, count(*) n from stats__books group by k order by n desc limit 60
-- R06 when the state high school season records were set (engine years only would be 2014 on)
select _0__year y, count(*) n from stats__books where _key like '%State%' group by y order by y
-- R07 when the college records were set, division and conference books, season marks
select _0__year y, count(*) n, sum(_key like '%"Season"%') season, sum(_key like '%"Game"%') game from stats__books where _key not like '%State%' group by y order by y
-- R08 pro hall by position
select _3 pos, count(*) n from nfl_book__hall group by pos order by n desc
-- R09 awards by year count and position (college)
select a._1 award, h.pos, count(*) n from stats__honors__awards a join stats__honors h on h._row=a._parent group by 1,2 order by 1,3 desc
-- R10 high school hold on the engine years only
with s as (select _parent p, year y, wins*1.0/(wins+losses) w from high_schools__seasons where wins+losses>=7 and year>=2014), pr as (select a.w a,b.w b,b.y-a.y lag from s a join s b on a.p=b.p and b.y-a.y in (1,2,3,5,10)) select lag,count(*) n,round((avg(a*b)-avg(a)*avg(b))/sqrt((avg(a*a)-avg(a)*avg(a))*(avg(b*b)-avg(b)*avg(b))),3) r from pr group by lag
-- R11 high school prestige and enrollment against title count on engine years
with k as (select _parent p, sum(state_title<>0) t from high_schools__seasons where year>=2014 group by _parent) select t, count(*) n, round(avg(h.enrollment)) enroll, round(avg(h.prestige),1) prestige, round(avg(h.private),2) private, round(avg(h.area_money),1) money from k join high_schools h on h._row=k.p group by t order by t
-- R12 high school classifications per state and schools per class
select state, count(*) n, count(distinct classification) classes from high_schools group by state order by n desc
-- R13 NFL money by year: average income, costs, profit, value
with y as (select _parent t, year, l from finance__nfl__years), s as (select t, year, (select sum(value) from json_each(l) where key<10) inc, (select sum(value) from json_each(l) where key>=10) cost from y) select year, round(avg(inc)/1e6,1) income, round(avg(cost)/1e6,1) cost, round(avg(inc-cost)/1e6,1) profit, sum(inc<cost) losers from s where year>=1996 group by year
-- R14 college money by year and division
with s as (select q.division d, y.year, (select sum(value) from json_each(y.l) where key<11) inc, (select sum(value) from json_each(y.l) where key>=11) cost from finance__college__years y join finance__college c on c._row=y._parent join programs q on q._row=c._row where y.year in (1996,2005,2015,2019,2024,2025)) select d, year, round(avg(inc)/1e6,2) income, round(avg(cost)/1e6,2) cost, sum(inc<cost) losers, count(*) n from s group by d,year
-- R15 attendance against capacity by division (stadium cols)
select q.division d, s.year, round(avg(s.attendance*1.0/max(s.home_games,1))) crowd, round(avg(s.sellouts*1.0/max(s.home_games,1)),3) sellout, round(avg(s.price),1) price, round(avg(s.reserves)/1e6,2) reserves from finance__college__seasons s join finance__college c on c._row=s._parent join programs q on q._row=c._row where s.year in (1996,2005,2015,2024,2025) group by 1,2
-- R16 finance projects by kind and owner
select kind, case when owner__College is null then 'NFL' else 'college' end o, count(*) n, sum(capacity>0) with_seats, min(opens), max(opens), sum(done) from finance__projects group by 1,2
-- R17 programs with seasons before their first real year
with f as (select _parent p, min(year) y from programs__seasons where wins+losses>0 group by _parent), h as (select _parent p, min(_0) y from programs__history group by _parent) select q.division d, count(*) n, sum(h.y is null) no_history, sum(f.y<=1996) from_start, sum(f.y>1996) later from programs q join f on f.p=q._row left join h on h.p=q._row group by d
page panel G26.records
page panel G7.records
page panel G27.state_books
page panel G6.series
page panel G23.mix
page panel S28.hall
