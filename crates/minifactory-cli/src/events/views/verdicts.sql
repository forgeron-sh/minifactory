-- The review verdicts of each mission, from the `cli` source.
select mission, count(*) filter (where data->'record'->'event'->'verdict'->>'verdict' = 'valid') as valid,
       count(*) filter (where data->'record'->'event'->'verdict'->>'verdict' <> 'valid') as not_valid
from events
where type = 'dev.minifactory.mission.recorded.v1' and data->>'event' = 'verdict'
group by mission
order by mission
