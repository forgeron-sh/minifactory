//! Reading the warehouse: DuckDB over the raw and the compacted files, through one view,
//! `events`, that every query and every view reads.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use crate::engine::Engine;
use crate::{EventsError, Warehouse};

/// The columns of a raw line, as DuckDB reads them. Times stay text in the files and are
/// cast in the view, so a compacted day holds exactly what its lines held.
pub(crate) const RAW_COLUMNS: &str = "{specversion: 'VARCHAR', id: 'VARCHAR', source: 'VARCHAR', type: 'VARCHAR', time: 'VARCHAR', recordedtime: 'VARCHAR', subject: 'VARCHAR', datacontenttype: 'VARCHAR', dataschema: 'VARCHAR', dataref: 'VARCHAR', project: 'VARCHAR', mission: 'VARCHAR', session: 'VARCHAR', role: 'VARCHAR', actor: 'VARCHAR', cliversion: 'VARCHAR', instrversion: 'VARCHAR', model: 'VARCHAR', scrubbed: 'INTEGER', data: 'JSON'}";

const COLUMN_NAMES: &str = "specversion, id, source, type, time, recordedtime, subject, datacontenttype, dataschema, dataref, project, mission, session, role, actor, cliversion, instrversion, model, scrubbed, data";

/// A SQL string literal.
pub(crate) fn literal(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

pub(crate) fn path_list(files: &[PathBuf]) -> String {
    let items: Vec<String> = files
        .iter()
        .map(|file| literal(&file.to_string_lossy()))
        .collect();
    format!("[{}]", items.join(", "))
}

/// The select over raw files, with their columns as written.
pub(crate) fn raw_select(files: &[PathBuf]) -> String {
    format!(
        "select {COLUMN_NAMES} from read_json({}, format = 'newline_delimited', columns = {RAW_COLUMNS}, ignore_errors = true)",
        path_list(files)
    )
}

/// The select over Parquet files, with their columns as written.
pub(crate) fn parquet_select(files: &[PathBuf]) -> String {
    format!(
        "select {COLUMN_NAMES} from read_parquet({}, union_by_name = true)",
        path_list(files)
    )
}

/// The rows of a query: its columns, in order, and each row as JSON values.
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
}

impl Warehouse {
    /// DuckDB with the view `events` over this warehouse's files. A source and an id
    /// seen twice are one event.
    pub fn connect(&self) -> Result<Engine, EventsError> {
        self.engine(false)
    }

    /// Like `connect`, for a query a caller sends: it may read this warehouse's files and
    /// nothing else, and cannot write, attach or change a setting, so the answer to a
    /// `COPY` or an `ATTACH` is a refusal and the files stay as they were.
    pub fn connect_readonly(&self, limit: Duration) -> Result<Engine, EventsError> {
        Ok(self.engine(true)?.with_limit(limit))
    }

    /// The answer to `sql` from a client: one `SELECT` and nothing else, on the locked
    /// connection of [`Warehouse::connect_readonly`]. DuckDB itself says whether the text
    /// is one select, so no statement, comment or dot command can ride along with it.
    pub fn query_readonly(&self, sql: &str, limit: Duration) -> Result<Table, EventsError> {
        let sql = sql.trim().trim_end_matches(';').trim();
        if sql.lines().any(|line| line.trim_start().starts_with('.')) {
            return Err(EventsError::Query(
                "a line of the query starts with a dot".to_owned(),
            ));
        }
        let check = Engine::default().with_limit(limit).table(&format!(
            "select cast(j->'error' as varchar) as failed, json_array_length(j->'statements') as n \
             from (select json_serialize_sql({}) as j)",
            literal(sql)
        ))?;
        let one_select = check.rows.first().is_some_and(|row| {
            matches!(row.as_slice(), [Value::String(failed), Value::Number(n)]
                if failed == "false" && n.as_u64() == Some(1))
        });
        if !one_select {
            return Err(EventsError::Query(
                "the query is not one SELECT statement".to_owned(),
            ));
        }
        self.connect_readonly(limit)?.table(sql)
    }

    fn engine(&self, locked: bool) -> Result<Engine, EventsError> {
        let raw = self.raw_files()?;
        let parquet = self.parquet_files()?;
        let mut parts = Vec::new();
        if !raw.is_empty() {
            parts.push(raw_select(&raw));
        }
        if !parquet.is_empty() {
            parts.push(parquet_select(&parquet));
        }
        let all = if parts.is_empty() {
            empty_select()
        } else {
            parts.join(" union all by name ")
        };
        // The view is bound before the lock, which then allows only the warehouse's files.
        let lock = if locked {
            format!(
                "\nset allowed_directories = [{}];\nset enable_external_access = false;\nset lock_configuration = true;",
                literal(&self.root().to_string_lossy())
            )
        } else {
            String::new()
        };
        Ok(Engine::with_prelude(format!(
            "create view events as \
             select specversion, id, source, type, \
                    cast(time as timestamptz) as time, \
                    cast(recordedtime as timestamptz) as recordedtime, \
                    subject, datacontenttype, dataschema, dataref, project, mission, session, \
                    role, actor, cliversion, instrversion, model, \
                    coalesce(scrubbed, 0) as scrubbed, cast(data as json) as data \
             from ({all}) \
             where id is not null and source is not null \
             qualify row_number() over (partition by source, id order by recordedtime desc nulls last) = 1;{lock}"
        )))
    }

    /// The answer to `sql`, which reads the view `events`.
    pub fn query(&self, sql: &str) -> Result<Table, EventsError> {
        self.connect()?.table(sql)
    }

    /// The ids already held for `source`.
    pub fn known_ids(&self, source: &str) -> Result<HashSet<String>, EventsError> {
        let table = self.connect()?.table(&format!(
            "select id from events where source = {}",
            literal(source)
        ))?;
        Ok(table
            .rows
            .iter()
            .filter_map(|row| row.first().and_then(Value::as_str))
            .map(str::to_owned)
            .collect())
    }
}

fn empty_select() -> String {
    let columns: Vec<String> = COLUMN_NAMES
        .split(", ")
        .map(|name| match name {
            "scrubbed" => "cast(null as integer) as scrubbed".to_owned(),
            "data" => "cast(null as json) as data".to_owned(),
            other => format!("cast(null as varchar) as {other}"),
        })
        .collect();
    format!("select {} where false", columns.join(", "))
}

/// The SQL of a view: `<dir>/<name>.sql`, else one of `builtin`, else a refusal naming
/// the name and `dir`.
pub fn view_sql(name: &str, dir: &Path, builtin: &[(&str, &str)]) -> Result<String, EventsError> {
    let file = dir.join(format!("{name}.sql"));
    match std::fs::read_to_string(&file) {
        Ok(text) => return Ok(text),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(EventsError::io("read", &file)(err)),
    }
    builtin
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, sql)| (*sql).to_owned())
        .ok_or_else(|| EventsError::UnknownView {
            name: name.to_owned(),
            dir: dir.to_path_buf(),
        })
}

/// Whether the argument of `events query` names a view rather than holding SQL.
pub fn is_view_name(text: &str) -> bool {
    let mut chars = text.chars();
    chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}
