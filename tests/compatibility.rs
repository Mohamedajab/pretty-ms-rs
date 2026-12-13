use pretty_ms::{format_duration, format_milliseconds, pretty_ms, Options};
use serde_json::Value;
use std::time::Duration;

fn options(value: &Value) -> Options {
    let flag = |name: &str| value[name].as_bool().unwrap_or(false);
    Options {
        seconds_decimal_digits: value["secondsDecimalDigits"].as_u64().unwrap_or(1) as u8,
        milliseconds_decimal_digits: value["millisecondsDecimalDigits"].as_u64().unwrap_or(0) as u8,
        unit_count: value["unitCount"].as_u64().map(|n| n as usize),
        keep_decimals_on_whole_seconds: flag("keepDecimalsOnWholeSeconds"),
        compact: flag("compact"),
        verbose: flag("verbose"),
        separate_milliseconds: flag("separateMilliseconds"),
        format_sub_milliseconds: flag("formatSubMilliseconds"),
        colon_notation: flag("colonNotation"),
        hide_year: flag("hideYear"),
        hide_year_and_days: flag("hideYearAndDays"),
        hide_seconds: flag("hideSeconds"),
        sub_seconds_as_decimals: flag("subSecondsAsDecimals"),
    }
}

#[test]
fn javascript_compatibility() {
    // Fixed reference outputs from a0410bb189906b25000fc118ce06ba84c07971c6.
    let fixtures: Vec<Value> = serde_json::from_str(include_str!("fixtures.json")).unwrap();
    assert_eq!(fixtures.len(), 5915);
    for (index, case) in fixtures.iter().enumerate() {
        let config = options(&case["options"]);
        let actual = if case["kind"] == "exact" {
            format_milliseconds(case["value"].as_str().unwrap(), &config)
        } else {
            pretty_ms(case["value"].as_f64().unwrap(), &config)
        };
        assert_eq!(
            actual.unwrap(),
            case["expected"].as_str().unwrap(),
            "case {index}: {case}"
        );
    }
}

#[test]
fn exact_inputs_and_duration() {
    let config = Options {
        format_sub_milliseconds: true,
        ..Options::default()
    };
    assert_eq!(
        format_milliseconds("1.000999999999999999", &config).unwrap(),
        "1ms 999ns"
    );
    assert_eq!(
        format_duration(Duration::new(1, 123_456_789), &config),
        "1s 123ms 456µs 789ns"
    );
    assert_eq!(
        format_duration(Duration::MAX, &config),
        format_milliseconds("18446744073709551615999.999999", &config).unwrap()
    );
    let default = Options::default();
    assert_eq!(format_milliseconds("-0", &default).unwrap(), "0ms");
    assert_eq!(format_milliseconds("+1.337e3", &default).unwrap(), "1.3s");
    assert_eq!(format_milliseconds(".5", &default).unwrap(), "1ms");
    assert_eq!(format_milliseconds("1.", &default).unwrap(), "1ms");
    assert!(format_milliseconds("1e1000", &default).unwrap().len() > 900);
}

#[test]
fn reject_invalid_input_without_panicking() {
    let config = Options::default();
    for input in [
        "",
        " ",
        "1 2",
        "NaN",
        "inf",
        "--1",
        "1.2.3",
        "1e",
        "1e2e3",
        ".",
        "e1",
        "1e10001",
        "1e-10001",
        "1e2147483647",
        "−1",
    ] {
        assert!(format_milliseconds(input, &config).is_err(), "{input}");
    }
    assert!(format_milliseconds(&"1".repeat(10_001), &config).is_err());
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(pretty_ms(value, &config).is_err());
    }
}

#[test]
fn float_decimal_midpoints_round_half_up() {
    let config = Options {
        separate_milliseconds: true,
        milliseconds_decimal_digits: 3,
        ..Options::default()
    };
    assert_eq!(
        pretty_ms(100_000_000_000.062_5, &config).unwrap(),
        format_milliseconds("100000000000.063", &config).unwrap()
    );
    assert_eq!(
        pretty_ms(-100_000_000_000.062_5, &config).unwrap(),
        format_milliseconds("-100000000000.063", &config).unwrap()
    );
    assert_eq!(
        pretty_ms(f64::from_bits(1), &Options::default()).unwrap(),
        "1ms"
    );
    assert!(pretty_ms(f64::MAX, &Options::default()).is_ok());
}
