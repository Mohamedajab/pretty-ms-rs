use pretty_ms::{format_milliseconds, Options};
use std::{env, process::ExitCode};

const HELP: &str = "pretty-ms — human-readable durations\n\nUsage: pretty-ms [OPTIONS] MILLISECONDS\n\nExamples:\n  pretty-ms 1337000000\n  pretty-ms --colon 95500\n  pretty-ms --sub-ms 100.400080\n  pretty-ms --verbose -- -1337\n\nOptions:\n  --compact                 Show the first unit\n  --verbose                 Spell out units\n  --colon                   Use clock notation\n  --separate-ms             Show milliseconds separately\n  --sub-ms                  Show microseconds and nanoseconds\n  --sub-seconds             Show sub-second values as decimal seconds\n  --keep-decimals            Keep decimals on whole seconds\n  --hide-year               Convert years to days\n  --hide-year-and-days      Convert years and days to hours\n  --hide-seconds            Hide seconds from durations >= one minute\n  --seconds-digits N        Seconds precision (0..100, default 1)\n  --milliseconds-digits N   Milliseconds precision (0..100, default 0)\n  --units N                 Maximum units (minimum 1)\n  -h, --help                Show help\n  -V, --version             Show version\n\nMILLISECONDS accepts signed decimal and scientific notation, exactly.\n";

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let mut options = Options::default();
    let mut value = None;
    let mut positional = false;
    while let Some(arg) = args.next() {
        if !positional {
            match arg.as_str() {
                "-h" | "--help" => {
                    print!("{HELP}");
                    return Ok(());
                }
                "-V" | "--version" => {
                    println!("pretty-ms {}", env!("CARGO_PKG_VERSION"));
                    return Ok(());
                }
                "--" => {
                    positional = true;
                    continue;
                }
                "--compact" => {
                    options.compact = true;
                    continue;
                }
                "--verbose" => {
                    options.verbose = true;
                    continue;
                }
                "--colon" => {
                    options.colon_notation = true;
                    continue;
                }
                "--separate-ms" => {
                    options.separate_milliseconds = true;
                    continue;
                }
                "--sub-ms" => {
                    options.format_sub_milliseconds = true;
                    continue;
                }
                "--sub-seconds" => {
                    options.sub_seconds_as_decimals = true;
                    continue;
                }
                "--keep-decimals" => {
                    options.keep_decimals_on_whole_seconds = true;
                    continue;
                }
                "--hide-year" => {
                    options.hide_year = true;
                    continue;
                }
                "--hide-year-and-days" => {
                    options.hide_year_and_days = true;
                    continue;
                }
                "--hide-seconds" => {
                    options.hide_seconds = true;
                    continue;
                }
                "--seconds-digits" | "--milliseconds-digits" | "--units" => {
                    let number = args
                        .next()
                        .ok_or_else(|| format!("{arg} requires a number"))?
                        .parse::<usize>()
                        .map_err(|_| format!("{arg} requires a nonnegative integer"))?;
                    match arg.as_str() {
                        "--units" => options.unit_count = Some(number),
                        "--seconds-digits" | "--milliseconds-digits" if number > 100 => {
                            return Err(format!("{arg} must be between 0 and 100"))
                        }
                        "--seconds-digits" => options.seconds_decimal_digits = number as u8,
                        _ => options.milliseconds_decimal_digits = number as u8,
                    }
                    continue;
                }
                flag if flag.starts_with("--") => return Err(format!("unknown option: {flag}")),
                _ => {}
            }
        }
        if value.replace(arg).is_some() {
            return Err("expected exactly one duration".into());
        }
    }
    let input = value.ok_or_else(|| "missing milliseconds; use --help for usage".to_owned())?;
    println!(
        "{}",
        format_milliseconds(&input, &options).map_err(|e| e.to_string())?
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("pretty-ms: {error}");
            ExitCode::from(2)
        }
    }
}
