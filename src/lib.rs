//! Format durations from years to nanoseconds with exact decimal arithmetic.
//!
//! ```
//! use pretty_ms::{format_milliseconds, pretty_ms, Options};
//! assert_eq!(pretty_ms(1337.0, &Options::default()).unwrap(), "1.3s");
//! let options = Options { colon_notation: true, ..Options::default() };
//! assert_eq!(format_milliseconds("95500", &options).unwrap(), "1:35.5");
//! ```

use num_bigint::BigUint;
use num_traits::{One, Zero};
use std::{error::Error, fmt, time::Duration};

/// Formatting controls. Colon notation overrides compact, verbose, unit count,
/// separate milliseconds and sub-millisecond formatting. A year is 365 days.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    /// Digits after the seconds point, floored; capped at 100. Default: 1.
    pub seconds_decimal_digits: u8,
    /// Digits after the milliseconds point, rounded half up; capped at 100.
    pub milliseconds_decimal_digits: u8,
    pub keep_decimals_on_whole_seconds: bool,
    /// Show one unit and use zero decimal digits.
    pub compact: bool,
    /// Maximum units; zero is treated as one. None means all units.
    pub unit_count: Option<usize>,
    pub verbose: bool,
    pub separate_milliseconds: bool,
    pub format_sub_milliseconds: bool,
    pub colon_notation: bool,
    pub hide_year: bool,
    pub hide_year_and_days: bool,
    /// Keep seconds for durations under one minute.
    pub hide_seconds: bool,
    /// Use decimal seconds below one second when the precision can show them.
    pub sub_seconds_as_decimals: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            seconds_decimal_digits: 1,
            milliseconds_decimal_digits: 0,
            keep_decimals_on_whole_seconds: false,
            compact: false,
            unit_count: None,
            verbose: false,
            separate_milliseconds: false,
            format_sub_milliseconds: false,
            colon_notation: false,
            hide_year: false,
            hide_year_and_days: false,
            hide_seconds: false,
            sub_seconds_as_decimals: false,
        }
    }
}

/// Invalid or excessive input. Decimal text is limited to 10,000 bytes and
/// exponent magnitude 10,000 to bound allocations from untrusted input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidMilliseconds;

impl fmt::Display for InvalidMilliseconds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "expected finite decimal milliseconds (at most 10000 bytes, exponent -10000..10000)",
        )
    }
}

impl Error for InvalidMilliseconds {}

fn power(digits: u32) -> BigUint {
    BigUint::from(10u32).pow(digits)
}

struct Exact {
    value: BigUint,
    scale: BigUint,
    negative: bool,
}

impl Exact {
    fn parse(input: &str) -> Result<Self, InvalidMilliseconds> {
        if input.is_empty() || input.len() > 10_000 {
            return Err(InvalidMilliseconds);
        }
        let negative = input.starts_with('-');
        let unsigned = input.strip_prefix(['-', '+']).unwrap_or(input);
        let mut parts = unsigned.split(['e', 'E']);
        let mantissa = parts.next().ok_or(InvalidMilliseconds)?;
        let exponent = parts
            .next()
            .map_or(Ok(0), |s| s.parse::<i32>())
            .map_err(|_| InvalidMilliseconds)?;
        if parts.next().is_some() || !(-10_000..=10_000).contains(&exponent) {
            return Err(InvalidMilliseconds);
        }
        let mut decimal = mantissa.split('.');
        let whole = decimal.next().unwrap_or_default();
        let fraction = decimal.next().unwrap_or_default();
        if decimal.next().is_some()
            || (whole.is_empty() && fraction.is_empty())
            || !whole
                .bytes()
                .chain(fraction.bytes())
                .all(|c| c.is_ascii_digit())
        {
            return Err(InvalidMilliseconds);
        }
        let mut value = BigUint::parse_bytes(format!("{whole}{fraction}").as_bytes(), 10)
            .ok_or(InvalidMilliseconds)?;
        let digits = fraction.len() as i32 - exponent;
        let scale = if digits < 0 {
            value *= power((-digits) as u32);
            BigUint::one()
        } else {
            power(digits as u32)
        };
        Ok(Self {
            value,
            scale,
            negative,
        })
    }
}

/// Format a finite float. Fractional inputs are read to 15 significant digits
/// to absorb floating point noise. Integer floats retain their exact value.
/// Use [`format_milliseconds`] for exact decimal or very large integer input.
pub fn pretty_ms(milliseconds: f64, options: &Options) -> Result<String, InvalidMilliseconds> {
    if !milliseconds.is_finite() {
        return Err(InvalidMilliseconds);
    }
    if milliseconds.fract() == 0.0 {
        return format_milliseconds(&format!("{milliseconds:.0}"), options);
    }
    // Round the exact binary fraction half up; Rust's float formatter uses
    // ties-to-even, which differs at decimal midpoints such as 1e11 + 0.0625.
    let bits = milliseconds.abs().to_bits();
    let raw_exponent = ((bits >> 52) & 0x7ff) as i32;
    let mantissa = (bits & ((1u64 << 52) - 1)) | if raw_exponent == 0 { 0 } else { 1u64 << 52 };
    let binary_exponent = if raw_exponent == 0 {
        -1074
    } else {
        raw_exponent - 1075
    };
    let mut numerator = BigUint::from(mantissa);
    let mut denominator = BigUint::one();
    if binary_exponent < 0 {
        denominator <<= (-binary_exponent) as usize;
    } else {
        numerator <<= binary_exponent as usize;
    }
    let scientific = format!("{:e}", milliseconds.abs());
    let exponent: i32 = scientific.split_once('e').unwrap().1.parse().unwrap();
    let digits = 14 - exponent;
    if digits >= 0 {
        numerator *= power(digits as u32);
    } else {
        denominator *= power((-digits) as u32);
    }
    let steps = (numerator * 2u32 + &denominator) / (denominator * 2u32);
    let (value, scale) = if digits >= 0 {
        (steps, power(digits as u32))
    } else {
        (steps * power((-digits) as u32), BigUint::one())
    };
    Ok(render(
        Exact {
            value,
            scale,
            negative: milliseconds < 0.0,
        },
        options,
    ))
}

/// Format exact decimal milliseconds, including signed integers and scientific
/// notation. Decimal text is never converted to a float.
pub fn format_milliseconds(
    milliseconds: &str,
    options: &Options,
) -> Result<String, InvalidMilliseconds> {
    Ok(render(Exact::parse(milliseconds)?, options))
}

/// Format a standard duration without losing nanoseconds or overflowing u64.
pub fn format_duration(duration: Duration, options: &Options) -> String {
    render(
        Exact {
            value: BigUint::from(duration.as_nanos()),
            scale: BigUint::from(1_000_000u32),
            negative: false,
        },
        options,
    )
}

fn fixed(steps: &BigUint, digits: u8) -> String {
    let text = steps.to_string();
    if digits == 0 {
        return text;
    }
    let width = digits as usize + 1;
    let padded = format!("{:0>width$}", text);
    let split = padded.len() - digits as usize;
    format!("{}.{}", &padded[..split], &padded[split..])
}

fn add(result: &mut Vec<String>, text: String, long: &str, short: &str, options: &Options) {
    let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
    let zero = !text.bytes().any(|c| matches!(c, b'1'..=b'9'));
    let one = whole == "1" && fraction.bytes().all(|c| c == b'0');
    let always = options.colon_notation && (short == "m" || (short == "h" && options.hide_seconds));
    if !always && (result.is_empty() || !options.colon_notation) && zero {
        return;
    }
    let output = if options.colon_notation {
        let width: usize = if result.is_empty() {
            1
        } else if short == "d" {
            3
        } else {
            2
        };
        format!("{}{text}", "0".repeat(width.saturating_sub(whole.len())))
    } else if options.verbose {
        format!("{text} {long}{}", if one { "" } else { "s" })
    } else {
        format!("{text}{short}")
    };
    result.push(output);
}

fn render(exact: Exact, options: &Options) -> String {
    let mut options = options.clone();
    if options.colon_notation {
        options.compact = false;
        options.format_sub_milliseconds = false;
        options.separate_milliseconds = false;
        options.verbose = false;
        options.unit_count = None;
    }
    if options.compact {
        options.unit_count = Some(1);
        options.seconds_decimal_digits = 0;
        options.milliseconds_decimal_digits = 0;
    }
    let Exact {
        value,
        scale,
        negative,
    } = exact;
    let second = &scale * 1000u32;
    let minute = &second * 60u32;
    let hour = &minute * 60u32;
    let day = &hour * 24u32;
    let days = &value / &day;
    let hours = (&value % &day) / &hour;
    let mut result = Vec::new();
    if options.hide_year_and_days {
        add(
            &mut result,
            (&days * 24u32 + &hours).to_string(),
            "hour",
            "h",
            &options,
        );
    } else {
        if options.hide_year {
            add(&mut result, days.to_string(), "day", "d", &options);
        } else {
            add(
                &mut result,
                (&days / 365u32).to_string(),
                "year",
                "y",
                &options,
            );
            add(
                &mut result,
                (&days % 365u32).to_string(),
                "day",
                "d",
                &options,
            );
        }
        add(&mut result, hours.to_string(), "hour", "h", &options);
    }
    add(
        &mut result,
        ((&value % &hour) / &minute).to_string(),
        "minute",
        "m",
        &options,
    );
    let digits = options.seconds_decimal_digits.min(100);
    let steps_per_second = power(digits.into());
    let hide_seconds = options.hide_seconds && value >= minute;
    let decimal_seconds =
        options.sub_seconds_as_decimals && !hide_seconds && &value * &steps_per_second >= second;
    if !hide_seconds {
        let within_minute = &value % &minute;
        if options.separate_milliseconds
            || options.format_sub_milliseconds
            || (!decimal_seconds && !options.colon_notation && value < second)
        {
            add(
                &mut result,
                (&within_minute / &second).to_string(),
                "second",
                "s",
                &options,
            );
            if options.format_sub_milliseconds {
                let nanos = ((&value % &scale) * 1_000_000u32) / &scale;
                add(
                    &mut result,
                    ((&value % &second) / &scale).to_string(),
                    "millisecond",
                    "ms",
                    &options,
                );
                add(
                    &mut result,
                    (&nanos / 1000u32).to_string(),
                    "microsecond",
                    "µs",
                    &options,
                );
                add(
                    &mut result,
                    (&nanos % 1000u32).to_string(),
                    "nanosecond",
                    "ns",
                    &options,
                );
            } else {
                let digits = options.milliseconds_decimal_digits.min(100);
                let steps_per_ms = power(digits.into());
                let mut steps =
                    ((&value % &second) * &steps_per_ms * 2u32 + &scale) / (&scale * 2u32);
                if steps.is_zero() && !value.is_zero() && value < second {
                    steps = BigUint::one();
                }
                let maximum = &steps_per_ms * 1000u32 - 1u32;
                steps = steps.min(maximum);
                add(
                    &mut result,
                    fixed(&steps, digits),
                    "millisecond",
                    "ms",
                    &options,
                );
            }
        } else {
            let steps = within_minute * steps_per_second / &second;
            let mut text = fixed(&steps, digits);
            if !options.keep_decimals_on_whole_seconds
                && text
                    .split_once('.')
                    .is_some_and(|(_, f)| f.bytes().all(|c| c == b'0'))
            {
                text.truncate(text.find('.').unwrap());
            }
            add(&mut result, text, "second", "s", &options);
        }
    }
    if let Some(count) = options.unit_count {
        result.truncate(count.max(1));
    }
    let output = if result.is_empty() {
        if options.verbose {
            "0 milliseconds".to_owned()
        } else {
            "0ms".to_owned()
        }
    } else {
        result.join(if options.colon_notation { ":" } else { " " })
    };
    if negative && output.bytes().any(|c| matches!(c, b'1'..=b'9')) {
        format!("-{output}")
    } else {
        output
    }
}
