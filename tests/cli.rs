use std::process::Command;

#[test]
fn cli_formats_exact_input() {
    for (args, expected) in [
        (vec!["1337000000"], "15d 11h 23m 20s\n"),
        (vec!["--colon", "95500"], "1:35.5\n"),
        (vec!["--sub-ms", "100.400080"], "100ms 400µs 80ns\n"),
        (vec!["--verbose", "--", "-1337"], "-1.3 seconds\n"),
        (vec!["--seconds-digits", "3", "1005"], "1.005s\n"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_pretty-ms"))
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8(output.stdout)
                .unwrap()
                .replace("\r\n", "\n"),
            expected
        );
    }
}

#[test]
fn cli_errors_are_actionable() {
    for args in [
        vec![],
        vec!["NaN"],
        vec!["--seconds-digits"],
        vec!["--units", "-1"],
        vec!["--milliseconds-digits", "101", "1"],
        vec!["1", "2"],
        vec!["--unknown", "1"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_pretty-ms"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(!output.stderr.is_empty());
        assert!(output.stdout.is_empty());
    }
    for flag in ["--help", "--version"] {
        assert!(Command::new(env!("CARGO_BIN_EXE_pretty-ms"))
            .arg(flag)
            .output()
            .unwrap()
            .status
            .success());
    }
}
