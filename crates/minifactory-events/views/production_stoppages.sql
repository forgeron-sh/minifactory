-- STOPPAGES over 30 days: what stopped a mission, how often and the hours lost, the largest first.
-- A mission's events, each opening the phase the mission is in until its next event.
-- `held` is a stoppage and `merging` waits on the host, so neither is a station.
with m as (
  select mission, time as ts, id,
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
      over (partition by mission order by ts, id rows between unbounded preceding and 1 preceding) as before
  from marked
),
phased as (
  select *, case when kind = 'released' then before else mark end as phase from carried
),
seg as (
  select mission, phase, ts as start_at,
         lead(ts) over (partition by mission order by ts, id) as stop_at
  from phased where phase is not null
),
done as (
  select mission, min(ts) as merged_at from m where kind = 'merged' group by mission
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
    min(ts) filter (where kind = 'started') as started_at,
    min(ts) filter (where kind = 'review_requested') as first_review_requested,
    min(ts) filter (where kind = 'human_requested') as human_at,
    arg_min(kind, ts) filter (where kind in ('checks_passed', 'checks_failed')) as first_check,
    arg_min(verdict, ts) filter (where kind = 'verdict') as first_verdict
  from m group by mission
),
flags as (
  select a.mission,
    not exists (select 1 from m h where h.mission = a.mission and h.kind = 'held'
                and h.ts < a.started_at) as queue_ok,
    not exists (select 1 from m h where h.mission = a.mission and h.kind = 'held'
                and h.ts > a.started_at and h.ts < a.first_review_requested) as coding_ok,
    coalesce(a.first_check = 'checks_passed', false) as checks_ok,
    coalesce(a.first_verdict = 'valid', false) as review_ok,
    not exists (select 1 from m h where h.mission = a.mission
                and h.kind in ('contradicted', 'conflicted') and h.ts > a.human_at) as human_ok
  from agg a join win using (mission)
)
,
q as (
  select subject, time as ts, json_extract_string(data, '$.event') as kind
  from events where type = 'dev.minifactory.question.recorded.v1' and subject is not null
),
stops as (
  select 'waiting on the human gate' as cause, h.ts,
         (select min(a.ts) from m a where a.mission = h.mission and a.kind = 'human_approved' and a.ts > h.ts) as resumed
  from m h where h.kind = 'human_requested'
  union all
  select 'questions to the human', c.ts,
         (select min(a.ts) from q a where a.subject = c.subject and a.ts >= c.ts
            and a.kind in ('answered', 'answered_from_record', 'assumed'))
  from q c where c.kind = 'created'
  union all
  select 'sent back by the checks', h.ts,
         (select min(a.ts) from m a where a.mission = h.mission and a.kind = 'review_requested' and a.ts > h.ts)
  from m h where h.kind = 'checks_failed'
  union all
  select 'fix rounds', h.ts,
         (select min(a.ts) from m a where a.mission = h.mission and a.kind = 'review_requested' and a.ts > h.ts)
  from m h where h.kind = 'verdict' and h.verdict = 'not_valid'
  union all
  select 'assumed answers contradicted', h.ts,
         (select min(a.ts) from m a where a.mission = h.mission and a.kind = 'review_requested' and a.ts > h.ts)
  from m h where h.kind = 'contradicted'
),
causes as (
  select * from (values (1, 'waiting on the human gate'), (2, 'questions to the human'),
                        (3, 'sent back by the checks'), (4, 'fix rounds'),
                        (5, 'assumed answers contradicted')) as t(ord, cause)
)
select c.cause, count(s.ts) as stoppages,
       coalesce(sum(epoch(coalesce(s.resumed, now()) - s.ts)) / 3600.0, 0) as hours_lost
from causes c
left join stops s on s.cause = c.cause and s.ts >= now() - interval 30 day
group by c.cause, c.ord
order by hours_lost desc, c.ord
