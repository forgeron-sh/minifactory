-- 
-- A mission's events, each opening the phase the mission is in until its next event.
-- `held` is a stoppage and `merging` waits on the host, so neither is a station.
with m as (
  select mission, time as at, id,
         json_extract_string(data, '$.event') as kind,
         json_extract_string(data, '$.record.event.verdict.verdict') as verdict
  from events
  where type = 'dev.minifactory.mission.recorded.v1' and mission is not null
    and json_extract_string(data, '$.event') not in ('created', 'checks_recorded')
),
marked as (
  select *,
    case
      when kind = 'validated' then 'queue'
      when kind in ('started', 'checks_failed', 'contradicted', 'conflicted') then 'coding'
      when kind = 'verdict' and verdict = 'not_valid' then 'coding'
      when kind in ('review_requested', 'change_opened') then 'checks'
      when kind = 'checks_passed' then 'review'
      when kind = 'human_requested' or (kind = 'verdict' and verdict = 'valid') then 'human'
      when kind = 'human_approved' then 'merging'
      when kind = 'held' then 'held'
      when kind in ('merged', 'abandoned', 'resolved') then 'end'
    end as mark
  from m
),
carried as (
  select *,
    last_value(case when mark <> 'held' then mark end ignore nulls)
      over (partition by mission order by at, id rows between unbounded preceding and 1 preceding) as before
  from marked
),
phased as (
  select *, case when kind = 'released' then before else mark end as phase from carried
),
seg as (
  select mission, phase, at as start_at,
         lead(at) over (partition by mission order by at, id) as stop_at
  from phased where phase is not null
),
done as (
  select mission, min(at) as merged_at from m where kind = 'merged' group by mission
),
win as (
  select mission, merged_at from done where merged_at >= now() - interval 30 day
),
mins as (
  select s.mission, s.phase, sum(epoch(s.stop_at - s.start_at)) / 60.0 as minutes
  from seg s join win using (mission)
  where s.stop_at is not null and s.phase in ('queue', 'coding', 'checks', 'review', 'human')
  group by s.mission, s.phase
),
agg as (
  select mission,
    min(at) filter (where kind = 'started') as started_at,
    min(at) filter (where kind = 'review_requested') as first_review_requested,
    min(at) filter (where kind = 'human_requested') as human_at,
    arg_min(kind, at) filter (where kind in ('checks_passed', 'checks_failed')) as first_check,
    arg_min(verdict, at) filter (where kind = 'verdict') as first_verdict
  from m group by mission
),
flags as (
  select a.mission,
    not exists (select 1 from m h where h.mission = a.mission and h.kind = 'held'
                and h.at < a.started_at) as queue_ok,
    not exists (select 1 from m h where h.mission = a.mission and h.kind = 'held'
                and h.at > a.started_at and h.at < a.first_review_requested) as coding_ok,
    coalesce(a.first_check = 'checks_passed', false) as checks_ok,
    coalesce(a.first_verdict = 'valid', false) as review_ok,
    not exists (select 1 from m h where h.mission = a.mission
                and h.kind in ('contradicted', 'conflicted') and h.at > a.human_at) as human_ok
  from agg a join win using (mission)
)
