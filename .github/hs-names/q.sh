sqlite3 -csv -header "$B" "select _row,name,state,real,private,enrollment,classification,area_money,prestige,chain__start,chain__form,national from high_schools" | gzip -9 > $D/schools.csv.gz
sqlite3 -csv -header "$B" "select _parent as h,year,wins,losses,state_title as t,playoff_wins as pw from high_schools__seasons" | gzip -9 > $D/seasons.csv.gz
sqlite3 -csv -header "$B" "select _parent as h,_0 as year,round(_1,3) as p from high_schools__chain__years where _0>=2010" | gzip -9 > $D/years.csv.gz
ls -la $D
