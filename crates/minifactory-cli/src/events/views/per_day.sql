-- How many events each UTC day, by source.
select strftime(time, '%Y-%m-%d') as day, source, count(*) as events
from events
group by 1, 2
order by 1, 2
