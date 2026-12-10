-- schema round 1 (thread "Build three new full world seeds")
select name from sqlite_master where type='table' and (name like '%game%' or name like '%event%' or name like '%histor%' or name like '%owner%' or name like '%champ%' or name like 'nfl%' or name like 'clubs%' or name like 'stats%' or name like 'news%' or name like 'awards%') order by 1
select m.name, group_concat(p.name, ', ') from sqlite_master m, pragma_table_info(m.name) p where m.type='table' and m.name in ('stats__seasons','engine_stats','college__games','college_prev__games','nfl_seasons','nfl','clubs','calendar__history','news','programs','programs__seasons','coaches','nfl__games','finance__league','market__years','event_history','event_history__1','people__pro__seasons','alumni__pro__seasons','people','alumni','nfl_games','nfl_prev__games','hs__games') group by m.name
select * from stats__seasons limit 3
select * from engine_stats limit 60
select * from college__games limit 2
select * from nfl_seasons limit 2
select rule, level, nfl_team, substr(text,1,140) from calendar__history where text like '%sale%' or text like '%general manager%' limit 6
