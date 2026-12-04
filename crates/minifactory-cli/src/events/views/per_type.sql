-- How many events of each type, the most frequent first.
select type, count(*) as events, min(time) as first, max(time) as last
from events
group by type
order by events desc, type
