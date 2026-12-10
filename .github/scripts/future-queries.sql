-- L1 round 4: the game log's columns and counts
select 'log_games', group_concat(name, ', ') from pragma_table_info('log_games')
select * from log_games limit 2
