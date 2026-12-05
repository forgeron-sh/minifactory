//! What a session used and what it was worth (DEC-0112).
//!
//! A session has many [`UsageRecord`]s: one per model, billing and speed. A record holds
//! exact token counts and never a price. [`PriceTable::value`] gives its worth at the price
//! in force on its day, computed when read, so a corrected or added price revalues the past.
//! Tokens stay tokens and money stays money: nothing here turns one into the other.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::SessionCost;
use crate::event::time::day_of;

#[cfg(test)]
mod tests;

/// The type of the event that carries a usage record.
pub use crate::event::registry::USAGE_RECORDED;

/// The price table shipped with Minifactory, `catalog/prices.toml`.
pub const BUNDLED_PRICES: &str = include_str!("../../../catalog/prices.toml");

const MILLION: u128 = 1_000_000;

/// Who pays for a span of usage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Billing {
    /// Covered by a subscription: real spend is zero.
    Subscription,
    /// Billed per use: real spend is the value.
    Metered,
}

/// Where a record's `billing` comes from, so a later reader knows which was a guess.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BillingSource {
    /// The account's default, because the agent said nothing about the span.
    Account,
    /// The agent's own report for the span.
    Reported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Speed {
    #[default]
    Standard,
    Fast,
}

/// Token counts, as the agent reports them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Tokens {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    /// Written to the 5-minute cache. An agent that does not split its cache writes by
    /// lifetime reports them here, the default lifetime.
    pub cache_write_5m: u64,
    pub cache_write_1h: u64,
}

impl Tokens {
    /// Every kind added, saturating: a sum of counts is never a reason to stop.
    pub fn total(&self) -> u64 {
        [
            self.input,
            self.output,
            self.cache_read,
            self.cache_write_5m,
            self.cache_write_1h,
        ]
        .into_iter()
        .fold(0, u64::saturating_add)
    }

    pub fn add(&mut self, other: &Tokens) {
        self.input = self.input.saturating_add(other.input);
        self.output = self.output.saturating_add(other.output);
        self.cache_read = self.cache_read.saturating_add(other.cache_read);
        self.cache_write_5m = self.cache_write_5m.saturating_add(other.cache_write_5m);
        self.cache_write_1h = self.cache_write_1h.saturating_add(other.cache_write_1h);
    }
}

/// A charge that is not a token: the session-hours of a Managed Agents session, say.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Extra {
    /// The price table's name for the unit, such as `session_hour`.
    pub unit: String,
    /// Thousandths of the unit, an integer so sums are exact.
    pub milli_quantity: u64,
}

/// The tokens of one model, in one billing, at one speed, over a span ending at `at_ms`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageRecord {
    pub session: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mission: Option<String>,
    /// The end of the span, in milliseconds since the epoch.
    pub at_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    pub provider: String,
    pub model: String,
    #[serde(default)]
    pub speed: Speed,
    pub billing: Billing,
    pub billing_source: BillingSource,
    #[serde(flatten)]
    pub tokens: Tokens,
    /// The agent's own figure in millionths of a currency unit, kept to compare with the
    /// valued cost and never used as the cost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reported_cost_micros: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<Extra>,
}

impl UsageRecord {
    /// The UTC day of the record, which picks its price row.
    pub fn day(&self) -> String {
        day_of(self.at_ms)
    }
}

/// What one record is worth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Valuation {
    /// Millionths of the table's currency.
    Valued(u64),
    /// No price covers the record. Its tokens still count.
    Unpriced,
}

impl Valuation {
    pub fn micros(self) -> Option<u64> {
        match self {
            Valuation::Valued(micros) => Some(micros),
            Valuation::Unpriced => None,
        }
    }
}

/// One period of a model's price. Prices are millionths of a currency unit per million
/// tokens, which makes the worth in millionths equal to tokens times the price in units.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Price {
    provider: String,
    model: String,
    effective_from: String,
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write_5m: u64,
    cache_write_1h: u64,
    /// Thousandths: `2000` doubles every token kind. Absent for a model with no fast mode.
    fast_multiplier: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ExtraPrice {
    provider: String,
    unit: String,
    effective_from: String,
    /// Millionths of a currency unit per unit.
    price: u64,
}

/// The prices of `catalog/prices.toml`, every period kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceTable {
    currency: String,
    prices: Vec<Price>,
    extras: Vec<ExtraPrice>,
}

/// Why a price table cannot be read.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PriceError {
    #[error("the price table is not valid TOML for this schema: {0}")]
    Syntax(String),
    #[error("{what} has no valid price: {value} is negative or not a number")]
    Amount { what: String, value: String },
    #[error("{what}: {date:?} is not a day like 2026-12-05")]
    Date { what: String, date: String },
    #[error("{what} appears twice with the same effective_from")]
    Duplicate { what: String },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTable {
    currency: String,
    #[serde(default)]
    price: Vec<RawPrice>,
    #[serde(default)]
    extra: Vec<RawExtra>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPrice {
    provider: String,
    model: String,
    effective_from: String,
    input: f64,
    output: f64,
    cache_read: f64,
    cache_write_5m: f64,
    cache_write_1h: f64,
    fast_multiplier: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawExtra {
    provider: String,
    unit: String,
    effective_from: String,
    price: f64,
}

/// A non-negative finite number scaled by `scale` and rounded.
fn scaled(value: f64, scale: f64, what: &str) -> Result<u64, PriceError> {
    if !value.is_finite() || value < 0.0 {
        return Err(PriceError::Amount {
            what: what.to_owned(),
            value: value.to_string(),
        });
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "checked finite and non-negative above; a price is far below 2^64 millionths"
    )]
    let rounded = (value * scale).round() as u64;
    Ok(rounded)
}

fn check_day(date: &str, what: &str) -> Result<(), PriceError> {
    crate::event::time::parse_day(date)
        .map(|_| ())
        .ok_or_else(|| PriceError::Date {
            what: what.to_owned(),
            date: date.to_owned(),
        })
}

impl PriceTable {
    /// Reads a table from the text of `catalog/prices.toml`.
    pub fn parse(text: &str) -> Result<Self, PriceError> {
        let raw: RawTable = toml::from_str(text).map_err(|e| PriceError::Syntax(e.to_string()))?;
        let mut seen = BTreeSet::new();
        let mut prices = Vec::new();
        for row in raw.price {
            let what = format!("{} {}", row.provider, row.model);
            check_day(&row.effective_from, &what)?;
            if !seen.insert((
                row.provider.clone(),
                row.model.clone(),
                row.effective_from.clone(),
            )) {
                return Err(PriceError::Duplicate { what });
            }
            let fast_multiplier = match row.fast_multiplier {
                Some(factor) => Some(scaled(factor, 1000.0, &what)?),
                None => None,
            };
            prices.push(Price {
                input: scaled(row.input, 1e6, &what)?,
                output: scaled(row.output, 1e6, &what)?,
                cache_read: scaled(row.cache_read, 1e6, &what)?,
                cache_write_5m: scaled(row.cache_write_5m, 1e6, &what)?,
                cache_write_1h: scaled(row.cache_write_1h, 1e6, &what)?,
                fast_multiplier,
                provider: row.provider,
                model: row.model,
                effective_from: row.effective_from,
            });
        }
        let mut seen = BTreeSet::new();
        let mut extras = Vec::new();
        for row in raw.extra {
            let what = format!("{} {}", row.provider, row.unit);
            check_day(&row.effective_from, &what)?;
            if !seen.insert((
                row.provider.clone(),
                row.unit.clone(),
                row.effective_from.clone(),
            )) {
                return Err(PriceError::Duplicate { what });
            }
            extras.push(ExtraPrice {
                price: scaled(row.price, 1e6, &what)?,
                provider: row.provider,
                unit: row.unit,
                effective_from: row.effective_from,
            });
        }
        Ok(Self {
            currency: raw.currency,
            prices,
            extras,
        })
    }

    /// The table shipped with Minifactory.
    pub fn bundled() -> Result<Self, PriceError> {
        Self::parse(BUNDLED_PRICES)
    }

    pub fn currency(&self) -> &str {
        &self.currency
    }

    /// The row of the model in force on `day`: the latest `effective_from` not after it.
    fn price_for(&self, record: &UsageRecord, day: &str) -> Option<&Price> {
        self.prices
            .iter()
            .filter(|p| {
                p.provider == record.provider
                    && p.model == record.model
                    && p.effective_from.as_str() <= day
            })
            .max_by(|a, b| a.effective_from.cmp(&b.effective_from))
    }

    fn extra_for(&self, provider: &str, unit: &str, day: &str) -> Option<&ExtraPrice> {
        self.extras
            .iter()
            .filter(|p| {
                p.provider == provider && p.unit == unit && p.effective_from.as_str() <= day
            })
            .max_by(|a, b| a.effective_from.cmp(&b.effective_from))
    }

    /// What the record is worth at list price, whoever pays: tokens times the price of the
    /// row in force on its day, in millionths of the table's currency. A fast record needs
    /// a `fast_multiplier` and every extra charge needs a price, otherwise the whole record
    /// is unpriced: a part guessed would read as a total.
    pub fn value(&self, record: &UsageRecord) -> Valuation {
        let day = record.day();
        let Some(price) = self.price_for(record, &day) else {
            return Valuation::Unpriced;
        };
        let t = &record.tokens;
        let tokens: u128 = [
            (t.input, price.input),
            (t.output, price.output),
            (t.cache_read, price.cache_read),
            (t.cache_write_5m, price.cache_write_5m),
            (t.cache_write_1h, price.cache_write_1h),
        ]
        .into_iter()
        .map(|(count, per_million)| {
            rounded_div(u128::from(count) * u128::from(per_million), MILLION)
        })
        .sum();
        let tokens = match record.speed {
            Speed::Standard => tokens,
            Speed::Fast => match price.fast_multiplier {
                Some(thousandths) => rounded_div(tokens * u128::from(thousandths), 1000),
                None => return Valuation::Unpriced,
            },
        };
        let mut total = tokens;
        for charge in &record.extra {
            let Some(extra) = self.extra_for(&record.provider, &charge.unit, &day) else {
                return Valuation::Unpriced;
            };
            total += rounded_div(
                u128::from(charge.milli_quantity) * u128::from(extra.price),
                1000,
            );
        }
        Valuation::Valued(u64::try_from(total).unwrap_or(u64::MAX))
    }

    /// What was really paid: the value when the record is `metered`, zero when a
    /// subscription covers it. A subscription is never converted into money.
    pub fn spend(&self, record: &UsageRecord) -> Valuation {
        match record.billing {
            Billing::Subscription => Valuation::Valued(0),
            Billing::Metered => self.value(record),
        }
    }

    /// Whether no price covers the record.
    pub fn unpriced(&self, record: &UsageRecord) -> bool {
        self.value(record) == Valuation::Unpriced
    }
}

fn rounded_div(numerator: u128, denominator: u128) -> u128 {
    (numerator + denominator / 2) / denominator
}

/// The sums over a set of records, each kept apart from the others.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Totals {
    pub tokens: Tokens,
    pub subscription_tokens: Tokens,
    pub metered_tokens: Tokens,
    pub fast_tokens: Tokens,
    /// Millionths of the table's currency, over priced records only.
    pub value_micros: u64,
    pub subscription_value_micros: u64,
    pub metered_value_micros: u64,
    pub spend_micros: u64,
    /// Records no price covers: their tokens are in `tokens`, their worth is nowhere.
    pub unpriced_records: u64,
}

impl Totals {
    pub fn of<'a>(records: impl IntoIterator<Item = &'a UsageRecord>, table: &PriceTable) -> Self {
        let mut totals = Totals::default();
        for record in records {
            totals.tokens.add(&record.tokens);
            match record.billing {
                Billing::Subscription => totals.subscription_tokens.add(&record.tokens),
                Billing::Metered => totals.metered_tokens.add(&record.tokens),
            }
            match record.speed {
                Speed::Fast => totals.fast_tokens.add(&record.tokens),
                Speed::Standard => {}
            }
            match table.value(record) {
                Valuation::Unpriced => totals.unpriced_records += 1,
                Valuation::Valued(micros) => {
                    totals.value_micros = totals.value_micros.saturating_add(micros);
                    match record.billing {
                        Billing::Subscription => {
                            totals.subscription_value_micros =
                                totals.subscription_value_micros.saturating_add(micros);
                        }
                        Billing::Metered => {
                            totals.metered_value_micros =
                                totals.metered_value_micros.saturating_add(micros);
                            totals.spend_micros = totals.spend_micros.saturating_add(micros);
                        }
                    }
                }
            }
        }
        totals
    }
}

/// The session record's sums, as a view of its usage records: the model that produced the
/// most output (the first by name on a tie), tokens, and the cost the agent reported.
/// `None` when there is no record, so a session with no telemetry has no cost, not zero.
pub fn session_cost<'a>(records: impl IntoIterator<Item = &'a UsageRecord>) -> Option<SessionCost> {
    let mut cost = SessionCost::default();
    let mut seen = false;
    let mut by_model: std::collections::BTreeMap<&str, u64> = std::collections::BTreeMap::new();
    for record in records {
        seen = true;
        let t = &record.tokens;
        cost.input_tokens = cost.input_tokens.saturating_add(t.input);
        cost.output_tokens = cost.output_tokens.saturating_add(t.output);
        cost.cached_input_tokens = cost.cached_input_tokens.saturating_add(t.cache_read);
        cost.cache_creation_tokens = cost
            .cache_creation_tokens
            .saturating_add(t.cache_write_5m)
            .saturating_add(t.cache_write_1h);
        cost.cost_micros_usd = cost
            .cost_micros_usd
            .saturating_add(record.reported_cost_micros.unwrap_or(0));
        if !record.model.is_empty() {
            let used = by_model.entry(record.model.as_str()).or_insert(0);
            *used = used.saturating_add(t.output);
        }
    }
    if !seen {
        return None;
    }
    cost.model = by_model
        .iter()
        .fold(None::<(&str, u64)>, |best, (model, used)| match best {
            Some((_, most)) if most >= *used => best,
            Some(_) | None => Some((model, *used)),
        })
        .map(|(model, _)| (*model).to_owned());
    Some(cost)
}
