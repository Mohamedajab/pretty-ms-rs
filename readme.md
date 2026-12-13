# pretty-ms-rs

[![CI](https://github.com/Mohamedajab/pretty-ms-rs/actions/workflows/main.yml/badge.svg)](https://github.com/Mohamedajab/pretty-ms-rs/actions/workflows/main.yml)
[![MIT](https://img.shields.io/badge/license-MIT-blue.svg)](license)

**Turn milliseconds into time people can read.**

A Rust library and command-line tool for formatting elapsed time in logs,
timers, build output, and dashboards. Show a short duration, a digital clock,
or a precise breakdown down to nanoseconds.

```text
1337000000 ms  →  15d 11h 23m 20s
95500 ms      →  1:35.5
100.400080 ms →  100ms 400µs 80ns
```

All 13 formatting options are available in Rust. Formatting uses integer
arithmetic with `num-bigint` and `num-traits`. No network access or JavaScript
runtime is needed. Includes 5,915 saved compatibility cases plus parser and CLI tests.

## Install

With a stable Rust toolchain:

```sh
cargo install pretty-ms-rs --locked
```

Prebuilt binaries for Linux, macOS, and Windows are built by the
[release workflow](https://github.com/Mohamedajab/pretty-ms-rs/actions/workflows/release.yml)
and attached to [releases](https://github.com/Mohamedajab/pretty-ms-rs/releases).
[Published crate](https://crates.io/crates/pretty-ms-rs) · [API documentation](https://docs.rs/pretty-ms-rs).

## CLI

```sh
pretty-ms 1337000000                  # 15d 11h 23m 20s
pretty-ms --colon 95500               # 1:35.5
pretty-ms --verbose 1337              # 1.3 seconds
pretty-ms --compact 1337000000        # 15d
pretty-ms --sub-ms 100.400080          # 100ms 400µs 80ns
pretty-ms --seconds-digits 3 1005      # 1.005s
pretty-ms --sub-seconds 900           # 0.9s
pretty-ms --verbose -- -1337          # -1.3 seconds
pretty-ms --help
```

CLI input is exact signed decimal milliseconds, including scientific notation.
Errors go to stderr and return exit code 2. Successful output is one line.

## Library

```sh
cargo add pretty-ms-rs
```

```rust
use pretty_ms::{format_duration, format_milliseconds, pretty_ms, Options};
use std::time::Duration;

assert_eq!(pretty_ms(1337.0, &Options::default()).unwrap(), "1.3s");
let clock = Options { colon_notation: true, ..Options::default() };
assert_eq!(format_milliseconds("95500", &clock).unwrap(), "1:35.5");
let precise = Options { format_sub_milliseconds: true, ..Options::default() };
assert_eq!(format_duration(Duration::new(1, 123_456_789), &precise),
           "1s 123ms 456µs 789ns");
```

`format_milliseconds(&str, &Options)` preserves every decimal digit and supports
integers beyond `u128`. `pretty_ms(f64, &Options)` rejects non-finite input and
reads fractional floats to 15 significant digits to absorb floating point noise.
Integer floats retain their exact represented value. `format_duration` preserves
all nanoseconds, including `Duration::MAX`.

## Options

| Rust field | CLI flag | Default / behavior |
|---|---|---|
| `seconds_decimal_digits` | `--seconds-digits N` | 1; floor seconds |
| `milliseconds_decimal_digits` | `--milliseconds-digits N` | 0; round half up |
| `keep_decimals_on_whole_seconds` | `--keep-decimals` | false |
| `compact` | `--compact` | false; first unit, zero decimal digits |
| `unit_count` | `--units N` | `None`; maximum units, at least one |
| `verbose` | `--verbose` | false; full unit names |
| `separate_milliseconds` | `--separate-ms` | false |
| `format_sub_milliseconds` | `--sub-ms` | false; floor to nanoseconds |
| `colon_notation` | `--colon` | false; clock notation |
| `hide_year` | `--hide-year` | false; years become days |
| `hide_year_and_days` | `--hide-year-and-days` | false; days become hours |
| `hide_seconds` | `--hide-seconds` | false; retains seconds below one minute |
| `sub_seconds_as_decimals` | `--sub-seconds` | false; retains ms below the precision step |

Colon notation overrides compact, verbose, unit count, separate milliseconds,
and sub-millisecond formatting. With hidden seconds its last fields read as
hours:minutes; durations below a minute retain seconds. Days after a year are
padded to three digits. A year is exactly 365 days; months and calendar dates
are not supported.

Seconds are floored: `1999ms` becomes `1.9s`. Milliseconds round half up but
cannot carry into a second or drop a nonzero sub-second duration to zero.
Sub-millisecond mode floors, so values below a nanosecond become `0ms`.
Zero never receives a minus sign.

Rust digit counts are `u8` and capped at 100; CLI digit counts outside 0–100 are
errors. Decimal text accepts at most 10,000 bytes and exponent magnitude 10,000
to bound allocations. JavaScript-specific invalid option types have no Rust
equivalent. CLI exact decimal parsing intentionally avoids float rounding.

## Share a code example

Use [Frostshot](https://github.com/Mohamedajab/frostshot) to turn a pretty-ms-rs snippet into a PNG, SVG or WebP image, with syntax highlighting and a bundled font. [See the example](https://github.com/Mohamedajab/frostshot/tree/main/examples).

## Develop

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

CI runs on Linux, macOS, and Windows. Compatibility fixtures are fixed outputs
from commit `a0410bb189906b25000fc118ce06ba84c07971c6`, sampled deterministically
from 166,087 formatter calls in 59 passing JavaScript tests. Rust tests also
exercise exact parsing, `Duration::MAX`, CLI output, and invalid input.

## License

[MIT](license).

