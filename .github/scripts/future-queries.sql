-- H00 programs columns
select cols from catalog where tbl='programs'
-- H01 every FBS program's pull parts
select q.real_name n, q.conference c, q.state st, s.code, round(q.fans,3) f, round(q.prestige,3) p, round(q.tradition,3) t, q.enrollment e from programs q left join states s on s._row=q.state where q.division='FBS' order by c, n
-- H02 clubs that move: every event
select event__when__date d, event__text t from log_events where event__text like '%relocat%' or event__text like '%move to San Diego%' or event__text like '%move to Oakland%' or event__text like '%moves to Oakland%' or event__text like '%moves to San Diego%' or event__text like '%owners approve%' limit 60
-- H03 media deals and leagues' moves
select event__when__date d, event__text t from log_events where event__text like '%media deal%' or event__text like '%joins the%' or event__text like '%leaves the%' or event__text like '%leave the%' limit 120
-- H04 stored deals
select * from finance__deals
-- H05 college title share by league, 2026 on
select conference c, sum(national_title) t, count(*) n from programs__seasons where division='FBS' and year>=2026 group by 1
-- H06 the movers' records before and after
select q.real_name n, y.year, y.conference c, y.wins w, y.losses l, round(y.strength,1) s from programs__seasons y join programs q on q._row=y._parent where q.real_name in ('Rice','UTEP','Air Force','Army','South Florida','East Carolina','San Diego State','Temple') and y.year>=2024 order by 1,2
-- H07 strength of schedule rivalry: how many different opponents a school meets over six seasons of league play
select 1
