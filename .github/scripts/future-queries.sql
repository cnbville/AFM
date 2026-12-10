-- kicker careers (audit item 18): schema
select 'people', group_concat(name, ', ') from pragma_table_info('people')
select 'alumni', group_concat(name, ', ') from pragma_table_info('alumni')
select 'people__pro__seasons', group_concat(name, ', ') from pragma_table_info('people__pro__seasons')
select 'alumni__pro__seasons', group_concat(name, ', ') from pragma_table_info('alumni__pro__seasons')
select 'people__player__history', group_concat(name, ', ') from pragma_table_info('people__player__history')
select name from sqlite_master where type = 'table' and (name like 'alumni%' or name like 'people%' or name like '%free%' or name like 'clubs%') order by 1
select (select year from world) as world_year
-- samples
select x.stage, x.player__age, s.year, s.team, s.games, s.starts, s.stats__fg_att, s.stats__fg_made, s.stats__xp_att, s.stats__xp_made, s.pay from people x join people__pro__seasons s on s._parent = x._row where x.player__position = 'K' and s.year = 2025 limit 6
select a.position, a.pick, a.pro__draft, a.class_of, s.year, s.team, s.games, s.stats__fg_att, s.stats__fg_made from alumni a join alumni__pro__seasons s on s._parent = a._row where a.position = 'K' and a.pick is not null limit 6
select x.stage, count(*) from people x where x.player__position = 'K' group by 1
select count(*), sum(a.pick is not null) from alumni a where a.position = 'K'
-- @start world (seed 451): the same counts
@start select (select year from world), (select count(*) from alumni where position = 'K'), (select count(*) from alumni where position = 'K' and pick is not null)
