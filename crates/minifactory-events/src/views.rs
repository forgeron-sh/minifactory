//! The SQL views of the production pages, over the view `events`. Each is one `SELECT`
//! that `events query <name>` and the server's read-only query accept as it is; a file of
//! the same name in the user's views directory wins (see [`crate::query::view_sql`]).
//!
//! Times are read against `now()` and days are UTC days, so a view answers for the moment
//! it runs. A mission's phases come from its events in order: each event opens the phase
//! the mission is in until its next one, and a hold is a stoppage, not time at a station.

/// The views of Production, in the order of the page.
pub const PRODUCTION: &[(&str, &str)] = &[
    (
        "production_line",
        include_str!("../views/production_line.sql"),
    ),
    (
        "production_summary",
        include_str!("../views/production_summary.sql"),
    ),
    (
        "production_output",
        include_str!("../views/production_output.sql"),
    ),
    (
        "production_lead_time",
        include_str!("../views/production_lead_time.sql"),
    ),
    (
        "production_activity",
        include_str!("../views/production_activity.sql"),
    ),
    (
        "production_stoppages",
        include_str!("../views/production_stoppages.sql"),
    ),
    (
        "production_answers",
        include_str!("../views/production_answers.sql"),
    ),
    (
        "production_time",
        include_str!("../views/production_time.sql"),
    ),
    (
        "production_missions",
        include_str!("../views/production_missions.sql"),
    ),
];
