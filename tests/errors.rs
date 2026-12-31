use rstest::rstest;
use std::process::Command;

const NONEXISTENT_PATH: &str = "nonexistent-path-for-error-test";

#[rstest]
#[case::colored_when_forced(&[("CLICOLOR_FORCE", "1")], true)]
#[case::plain_when_piped(&[], false)]
#[case::plain_when_no_color_set(&[("NO_COLOR", "1"), ("CLICOLOR_FORCE", "1")], false)]
fn error_output_color_handling(#[case] envs: &[(&str, &str)], #[case] expect_ansi: bool) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_onefetch"));
    cmd.arg(NONEXISTENT_PATH)
        .env_remove("NO_COLOR")
        .env_remove("CLICOLOR")
        .env_remove("CLICOLOR_FORCE");
    for (key, value) in envs {
        cmd.env(key, value);
    }

    let output = cmd.output().expect("failed to execute onefetch");
    assert!(!output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Failed to access a directory"),
        "expected error message in stderr, got:\n{stderr}"
    );
    assert_eq!(
        stderr.contains("\x1b["),
        expect_ansi,
        "unexpected ANSI escape code presence in stderr:\n{stderr}"
    );
}
