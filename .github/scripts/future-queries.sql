-- round 3: decode NFL results, tallies, checks dump (dev run on seed 321)
select count(*) n, round(avg(_2 = _0),3) first_won, round(avg(_2 = _1),3) second_won, sum(_2 = -1) unplayed, min(_2), max(_2) from nfl_prev__results
select name from sqlite_master where type='table' and name like 'tallies%' and name not like '%refs' order by 1
select m.name, group_concat(p.name, ', ') from sqlite_master m, pragma_table_info(m.name) p where m.type='table' and (m.name like 'tallies__games%' or m.name like 'tallies__squads%' or m.name = 'nfl_units') group by m.name
select * from tallies__games__dated limit 2
select page, count(*) n, sum(mark = 'near') near, sum(mark = 'off') off, sum(mark = 'far') far, sum(world is null) no_world from checks group by page order by n desc
select mark, count(*) from checks group by mark
select id, mark, round(world,3) w, round(real,3) r, unit, substr(title,1,70) title from checks where page in ('games','money','coaches','nfl','programs','world','recruiting') order by page, id
