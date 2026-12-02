-- landings on an FBS roster by year and where he came from (world label Y = the cycle after season Y)
select year, "from", count(*) n, sum(from_program <> to_program) other_program, count(distinct id) players, sum(returned) returned_flag, sum(fell_through) fell from recruiting_log__portal where "to" = 'FBS' and year between 2021 and 2035 group by year, "from" order by year, "from"
-- landings on an FBS roster, all origins, by year
select year, count(*) landings, sum("from" = 'FBS') from_fbs, sum("from" <> 'FBS') from_below, sum("from" = 'JUCO') from_juco, sum("from" in ('FCS','D2','D3','NAIA')) from_college_below from recruiting_log__portal where "to" = 'FBS' and year between 2021 and 2035 group by year order by year
-- every landing anywhere, by destination, by year (the log_history portal_landed to compare)
select year, "to", count(*) n from recruiting_log__portal where "to" is not null and year between 2024 and 2030 group by year, "to" order by year, "to"
-- FBS landings by the month he decided
select year, substr(decided, 1, 7) ym, count(*) n from recruiting_log__portal where "to" = 'FBS' and year in (2024, 2025, 2026) group by 1, 2 order by 1, 2
-- FBS landings by why he entered
select year, why, count(*) n from recruiting_log__portal where "to" = 'FBS' and year in (2024, 2025, 2026, 2030) group by 1, 2 order by 1, 2
-- how many entrants ever left their program in the log (all divisions entering) and how many landed
select year, count(*) entrants, sum("to" is not null) landed, sum("to" = 'FBS') to_fbs from recruiting_log__portal where year between 2024 and 2030 group by year order by year
-- the book's own landing checks and panels
select id, title, unit, real, world from checks where id like 'C40%' or title like '%land%' or title like '%transfer%' order by id
select id, title from panels where title like '%land%' or title like '%transfer%' or id like 'C40%' order by id
-- what log_history counts as landed
select year, portal_entries, portal_landed, portal_returned, portal_unplaced_at_camp, portal_landed_after from log_history where year between 2024 and 2030 order by year
