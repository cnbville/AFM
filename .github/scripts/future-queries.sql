-- schema
select name, sql from sqlite_master where type='table' and (name like 'bars%' or name in ('high_schools','high_schools__seasons','coaches','coaches__history','coaches__recent','hs_season'))
-- high school head jobs ended by year and why
select "to" y, ended, count(*) n from coaches__history where role like '%HeadCoach%' and employer__HighSchool is not null and "to">=2012 group by 1,2 order by 1,3 desc
-- schools
select count(*) from high_schools
-- a few stints
select * from coaches__history limit 5
-- a few bar rows
select * from bars__hs__seasons where year>=2030 limit 10
-- ladder
select * from bars__ladder where year=2033 limit 12
