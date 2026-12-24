sqlite3 "$B" ".tables" | tr -s ' ' '\n' | grep -v '^$' | paste -sd' '
for t in $(sqlite3 "$B" "select name from sqlite_master where type in ('table','view') and (name like '%school%' or name like '%hs%' or name like '%chain%')"); do echo "== $t"; sqlite3 "$B" "select sql from sqlite_master where name='$t'" | head -c 3000; sqlite3 "$B" "select count(*) from $t"; done
