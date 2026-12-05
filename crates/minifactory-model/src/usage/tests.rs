//! MIS-0245 milestone 1: the usage record, the price table and valuation.

use super::*;

// 2026-12-10T00:00:00Z and 2026-12-20T00:00:00Z.
const DEC_10: i64 = 1_796_860_800_000;
const DEC_20: i64 = 1_797_724_800_000;

const TABLE: &str = r#"
currency = "USD"

[[price]]
provider = "anthropic"
model = "m"
effective_from = "2026-12-01"
input = 3.0
output = 15.0
cache_read = 0.3
cache_write_5m = 3.75
cache_write_1h = 6.0
fast_multiplier = 2.0

[[price]]
provider = "anthropic"
model = "slow"
effective_from = "2026-12-01"
input = 1.0
output = 1.0
cache_read = 1.0
cache_write_5m = 1.0
cache_write_1h = 1.0

[[extra]]
provider = "anthropic"
unit = "session_hour"
effective_from = "2026-12-01"
price = 0.08
"#;

fn record(model: &str, at_ms: i64, billing: Billing) -> UsageRecord {
    UsageRecord {
        session: "SES-0001".to_owned(),
        job: None,
        mission: None,
        at_ms,
        account: None,
        provider: "anthropic".to_owned(),
        model: model.to_owned(),
        speed: Speed::Standard,
        billing,
        billing_source: BillingSource::Account,
        tokens: Tokens {
            input: 1_000_000,
            output: 100_000,
            cache_read: 2_000_000,
            cache_write_5m: 400_000,
            cache_write_1h: 50_000,
        },
        reported_cost_micros: None,
        extra: Vec::new(),
    }
}

fn table() -> PriceTable {
    PriceTable::parse(TABLE).unwrap()
}

#[test]
fn a_record_is_worth_its_tokens_times_the_price_of_each_kind() {
    // 1M x 3 + 0.1M x 15 + 2M x 0.3 + 0.4M x 3.75 + 0.05M x 6, in millionths of a dollar.
    let expected = 3_000_000 + 1_500_000 + 600_000 + 1_500_000 + 300_000;
    assert_eq!(
        table().value(&record("m", DEC_10, Billing::Metered)),
        Valuation::Valued(expected)
    );
}

#[test]
fn a_later_price_row_does_not_revalue_a_record_before_it() {
    let mut text = TABLE.to_owned();
    text.push_str(
        r#"
[[price]]
provider = "anthropic"
model = "m"
effective_from = "2026-12-15"
input = 6.0
output = 30.0
cache_read = 0.6
cache_write_5m = 7.5
cache_write_1h = 12.0
"#,
    );
    let table = PriceTable::parse(&text).unwrap();
    let before = table.value(&record("m", DEC_10, Billing::Metered));
    assert_eq!(
        before,
        self::table().value(&record("m", DEC_10, Billing::Metered))
    );
    let after = table.value(&record("m", DEC_20, Billing::Metered));
    assert_eq!(after, Valuation::Valued(2 * 6_900_000));
}

#[test]
fn a_model_with_no_price_is_unpriced_and_a_new_row_values_it_on_the_next_read() {
    let unknown = record("new-model", DEC_10, Billing::Metered);
    let table = table();
    assert!(table.unpriced(&unknown));
    assert_eq!(table.value(&unknown).micros(), None);
    let totals = Totals::of([&unknown], &table);
    assert_eq!(totals.tokens.total(), 3_550_000);
    assert_eq!((totals.unpriced_records, totals.value_micros), (1, 0));

    let mut text = TABLE.to_owned();
    text.push_str(
        "\n[[price]]\nprovider = \"anthropic\"\nmodel = \"new-model\"\neffective_from = \"2026-12-01\"\ninput = 1.0\noutput = 1.0\ncache_read = 1.0\ncache_write_5m = 1.0\ncache_write_1h = 1.0\n",
    );
    let later = PriceTable::parse(&text).unwrap();
    assert_eq!(later.value(&unknown), Valuation::Valued(3_550_000));
}

#[test]
fn a_record_before_the_first_row_is_unpriced() {
    // 2026-11-01.
    assert!(table().unpriced(&record("m", 1_793_491_200_000, Billing::Metered)));
}

#[test]
fn spend_is_the_value_when_metered_and_zero_under_a_subscription() {
    let table = table();
    let metered = record("m", DEC_10, Billing::Metered);
    let covered = record("m", DEC_10, Billing::Subscription);
    assert_eq!(table.spend(&metered), table.value(&metered));
    assert_eq!(table.spend(&covered), Valuation::Valued(0));
    assert_eq!(table.value(&covered), table.value(&metered));
}

#[test]
fn an_unpriced_metered_record_has_no_spend_but_a_subscription_one_is_zero() {
    let table = table();
    assert_eq!(
        table.spend(&record("none", DEC_10, Billing::Metered)),
        Valuation::Unpriced
    );
    assert_eq!(
        table.spend(&record("none", DEC_10, Billing::Subscription)),
        Valuation::Valued(0)
    );
}

#[test]
fn fast_mode_multiplies_every_kind_and_needs_a_multiplier() {
    let table = table();
    let mut fast = record("m", DEC_10, Billing::Metered);
    let standard = table.value(&fast).micros().unwrap();
    fast.speed = Speed::Fast;
    assert_eq!(table.value(&fast), Valuation::Valued(2 * standard));
    let mut no_fast = record("slow", DEC_10, Billing::Metered);
    no_fast.speed = Speed::Fast;
    assert_eq!(table.value(&no_fast), Valuation::Unpriced);
}

#[test]
fn an_extra_charge_is_priced_by_its_unit_and_an_unknown_unit_leaves_the_record_unpriced() {
    let table = table();
    let mut cloud = record("m", DEC_10, Billing::Metered);
    let base = table.value(&cloud).micros().unwrap();
    // One and a half session-hours at 0.08 a hour.
    cloud.extra = vec![Extra {
        unit: "session_hour".to_owned(),
        milli_quantity: 1500,
    }];
    assert_eq!(table.value(&cloud), Valuation::Valued(base + 120_000));
    cloud.extra = vec![Extra {
        unit: "gpu_minute".to_owned(),
        milli_quantity: 1000,
    }];
    assert_eq!(table.value(&cloud), Valuation::Unpriced);
}

#[test]
fn a_mixed_session_keeps_each_billing_apart_and_the_total_is_their_sum() {
    let table = table();
    let covered = record("m", DEC_10, Billing::Subscription);
    let mut fast = record("m", DEC_10, Billing::Metered);
    fast.speed = Speed::Fast;
    let totals = Totals::of([&covered, &fast], &table);
    let one = table.value(&covered).micros().unwrap();
    assert_eq!(totals.subscription_value_micros, one);
    assert_eq!(totals.metered_value_micros, 2 * one);
    assert_eq!(totals.value_micros, 3 * one);
    assert_eq!(totals.spend_micros, 2 * one);
    assert_eq!(totals.subscription_tokens, covered.tokens);
    assert_eq!(totals.fast_tokens, fast.tokens);
    assert_eq!(totals.tokens.total(), 2 * covered.tokens.total());
}

#[test]
fn a_session_cost_is_the_sum_of_its_records_with_the_busiest_model() {
    let mut a = record("m", DEC_10, Billing::Subscription);
    a.reported_cost_micros = Some(10);
    let mut b = record("slow", DEC_10, Billing::Metered);
    b.tokens.output = 900_000;
    b.reported_cost_micros = Some(5);
    let cost = session_cost([&a, &b]).unwrap();
    assert_eq!(cost.model.as_deref(), Some("slow"));
    assert_eq!(cost.input_tokens, 2_000_000);
    assert_eq!(cost.output_tokens, 1_000_000);
    assert_eq!(cost.cached_input_tokens, 4_000_000);
    assert_eq!(cost.cache_creation_tokens, 900_000);
    assert_eq!(cost.cost_micros_usd, 15);
    assert_eq!(session_cost(std::iter::empty()), None);
}

#[test]
fn a_bad_table_is_refused_with_its_cause() {
    for text in [
        "currency = \"USD\"\n[[price]]\nprovider = \"a\"\nmodel = \"m\"\neffective_from = \"soon\"\ninput = 1.0\noutput = 1.0\ncache_read = 1.0\ncache_write_5m = 1.0\ncache_write_1h = 1.0\n",
        "currency = \"USD\"\n[[price]]\nprovider = \"a\"\nmodel = \"m\"\neffective_from = \"2026-12-01\"\ninput = -1.0\noutput = 1.0\ncache_read = 1.0\ncache_write_5m = 1.0\ncache_write_1h = 1.0\n",
        "currency = \"USD\"\nsurprise = 1\n",
    ] {
        assert!(PriceTable::parse(text).is_err(), "{text}");
    }
    let twice = format!("{TABLE}{}", TABLE.replace("currency = \"USD\"", ""));
    assert!(matches!(
        PriceTable::parse(&twice),
        Err(PriceError::Duplicate { .. })
    ));
}

#[test]
fn the_shipped_table_parses_and_prices_a_current_model() {
    let table = PriceTable::bundled().unwrap();
    assert_eq!(table.currency(), "USD");
    let mut sonnet = record("claude-sonnet-5-5", DEC_10, Billing::Metered);
    sonnet.tokens = Tokens {
        input: 1_000_000,
        output: 1_000_000,
        ..Tokens::default()
    };
    // The pricing page: 2 in, 10 out, per million tokens.
    assert_eq!(table.value(&sonnet), Valuation::Valued(12_000_000));
}

#[test]
fn a_record_survives_its_json_form() {
    let mut r = record("m", DEC_10, Billing::Metered);
    r.extra = vec![Extra {
        unit: "session_hour".to_owned(),
        milli_quantity: 5,
    }];
    let json = serde_json::to_string(&r).unwrap();
    assert_eq!(serde_json::from_str::<UsageRecord>(&json).unwrap(), r);
}
