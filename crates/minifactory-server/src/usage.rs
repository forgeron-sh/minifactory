//! Usage as the warehouse holds it (DEC-0112): the records of `usage.recorded` events and
//! views of them. A view groups the records and values each group at read time from a
//! price table, so adding or correcting a price revalues the past and nothing valued is
//! ever stored.

use std::collections::BTreeMap;

use minifactory_model::SessionCost;
use minifactory_model::event::registry::USAGE_RECORDED;
use minifactory_model::event::time::day_of;
use minifactory_model::usage::{Billing, PriceTable, Totals, UsageRecord, session_cost};

use crate::error::ServerError;
use crate::warehouse::Warehouse;

/// What a view groups the records by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageBy {
    Session,
    Model,
    /// `subscription` or `metered`.
    Billing,
    /// The UTC day, `YYYY-MM-DD`.
    Day,
}

/// One group of a view: its key and the sums of its records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageRow {
    pub key: String,
    pub totals: Totals,
}

impl Warehouse {
    /// The usage records the warehouse holds, oldest first. A line that is not a record is
    /// skipped: the event type is registered, so one only arrives malformed by corruption.
    pub fn usage_records(&self) -> Result<Vec<UsageRecord>, ServerError> {
        let table = self.query(&format!(
            "select cast(data as varchar) as data from events where type = '{USAGE_RECORDED}'"
        ))?;
        let mut records: Vec<UsageRecord> = table
            .rows
            .iter()
            .filter_map(|row| row.first())
            .filter_map(|cell| match cell {
                serde_json::Value::String(text) => serde_json::from_str(text).ok(),
                other => serde_json::from_value(other.clone()).ok(),
            })
            .collect();
        records.sort_by(|a, b| {
            a.at_ms
                .cmp(&b.at_ms)
                .then_with(|| a.session.cmp(&b.session))
        });
        Ok(records)
    }

    /// The records grouped by `by`, each group valued at the prices of `table`, in key order.
    pub fn usage_view(
        &self,
        by: UsageBy,
        table: &PriceTable,
    ) -> Result<Vec<UsageRow>, ServerError> {
        let mut groups: BTreeMap<String, Vec<UsageRecord>> = BTreeMap::new();
        for record in self.usage_records()? {
            let key = match by {
                UsageBy::Session => record.session.clone(),
                UsageBy::Model => format!("{}/{}", record.provider, record.model),
                UsageBy::Billing => match record.billing {
                    Billing::Subscription => "subscription".to_owned(),
                    Billing::Metered => "metered".to_owned(),
                },
                UsageBy::Day => day_of(record.at_ms),
            };
            groups.entry(key).or_default().push(record);
        }
        Ok(groups
            .into_iter()
            .map(|(key, records)| UsageRow {
                totals: Totals::of(&records, table),
                key,
            })
            .collect())
    }

    /// The sums the session record keeps, as a view of the session's usage records.
    pub fn session_usage(&self, session: &str) -> Result<Option<SessionCost>, ServerError> {
        let records = self.usage_records()?;
        Ok(session_cost(
            records.iter().filter(|r| r.session == session),
        ))
    }
}
