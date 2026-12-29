# Jobs

`job::spawn` runs one `Job` on its `Schedule` until the shutdown starts.

## Schedule

- `Daily { hour }` runs each day at that hour, Hong Kong time. At the run time, the wait is one day.
- `Weekdays { first_hour, last_hour }` runs at each full hour from `first_hour` to `last_hour`, Monday to Friday, Hong Kong time. At a run time, the wait is to the next run time. A public holiday is not skipped. When no hour is in the range, the wait is one week.
- `Every(interval)` waits the interval after the end of each run, so two runs of one job do not overlap.
- The first wait comes from the schedule. When `runs_at_start` gives `true`, the first run is at once. The default is `false`, so a start does not run a job again for a time that the process was stopped at.
- A job has no lock and no retry. A project that runs as more than one process must add its own lock. A run that fails waits for the next time of the schedule.

## Run events

- `Ok(Some(event))` records the event of the job. The job gives the action and the context. The framework sets the latency after the run, so the job cannot replace the latency.
- `Ok(None)` is a run that did nothing, and it records no event.
- `Err` records the error event `JOB/{NAME}Failed` with the full exception.
- Each run is in a request scope with the ID of its event. See `logging-operation-events.md`. Thus the `db` and `redis` events of a run hold that ID in `request_id`, and the job event holds the `db_count`, `db_ms`, `redis_count`, and `redis_ms` totals. Trade-off: the field name is `request_id` for a run, because a second name needs a change of the event format. After `Ok(None)`, the operation events hold an ID with no job event.

## Shutdown

- A job that waits stops when the shutdown starts.
- `app::run` does not wait for a job, so the end of the process cuts a run that is in progress. Thus a run must be safe to cut and safe to do again. Trade-off: a run is not sure to complete, but a slow run does not keep the process open.
- A panic in a run stops that job until the next start, because the framework does not catch it.
