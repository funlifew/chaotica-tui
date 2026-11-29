use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_chaotica-tui"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn version_and_help_work_without_tty() {
    let version = run(&["--version"]);
    assert!(version.status.success());
    assert!(String::from_utf8_lossy(&version.stdout).contains(env!("CARGO_PKG_VERSION")));
    let help = run(&["--help"]);
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("--self-test"));
}

#[test]
fn catalog_commands_list_all_available_presets() {
    let systems = run(&["--list-systems"]);
    let themes = run(&["--list-themes"]);
    assert!(systems.status.success() && themes.status.success());
    assert_eq!(String::from_utf8_lossy(&systems.stdout).lines().count(), 12);
    assert_eq!(String::from_utf8_lossy(&themes.stdout).lines().count(), 10);
}

#[test]
fn invalid_options_fail_without_entering_raw_mode() {
    for args in [
        &["--system", "missing"][..],
        &["--theme"][..],
        &["--bogus"][..],
    ] {
        let output = run(args);
        assert!(!output.status.success());
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn binary_self_test_exercises_every_system_and_theme() {
    let output = run(&["--self-test"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout)
            .contains("Self-test passed: 12 systems, 10 themes.")
    );
}
