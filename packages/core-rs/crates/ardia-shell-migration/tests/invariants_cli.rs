//! Invariants for the migration CLI parser: it refuses a run without --from-rnw; it refuses unknown and
//! repeated arguments; it refuses one folder without the other; it refuses an empty folder argument;
//! and it refuses a run that sets ARDIA_DATA_DIR but names no folders. Hand-picked cases covering each
//! rule, since the parser's inputs are the command line.
use ardia_shell_migration::cli::{parse, Command, Environment};

fn env() -> Environment {
    Environment {
        local_app_data: Some("C:\\Users\\u\\AppData\\Local".into()),
        roaming_app_data: Some("C:\\Users\\u\\AppData\\Roaming".into()),
        ardia_data_dir: None,
    }
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn a_run_without_from_rnw_is_refused() {
    assert!(parse(&args(&[]), &env()).is_err());
    assert!(parse(&args(&["--test-instance"]), &env()).is_err());
}

#[test]
fn unknown_and_repeated_arguments_are_refused() {
    assert!(parse(&args(&["--from-rnw", "--bogus"]), &env()).is_err());
    assert!(parse(&args(&["--from-rnw", "--rnw-data", "a", "--rnw-data", "b", "--webui-data", "c"]), &env()).is_err());
    assert!(parse(&args(&["--from-rnw", "--webui-data", "a", "--webui-data", "b", "--rnw-data", "c"]), &env()).is_err());
}

#[test]
fn one_folder_without_the_other_is_refused() {
    assert!(parse(&args(&["--from-rnw", "--rnw-data", "a"]), &env()).is_err());
    assert!(parse(&args(&["--from-rnw", "--webui-data", "b"]), &env()).is_err());
}

#[test]
fn an_empty_folder_argument_is_refused() {
    assert!(parse(&args(&["--from-rnw", "--rnw-data", "", "--webui-data", "b"]), &env()).is_err());
    assert!(parse(&args(&["--from-rnw", "--rnw-data"]), &env()).is_err());
}

#[test]
fn ardia_data_dir_with_no_explicit_folders_is_refused() {
    let mut e = env();
    e.ardia_data_dir = Some("D:\\other".into());
    assert!(parse(&args(&["--from-rnw"]), &e).is_err());
}

#[test]
fn explicit_folders_parse_to_a_migrate_command() {
    let cmd = parse(&args(&["--from-rnw", "--rnw-data", "r", "--webui-data", "w"]), &env()).unwrap();
    assert!(matches!(cmd, Command::Migrate(_)));
    let chromium = parse(
        &args(&["--from-rnw", "--chromium-profiles", "--rnw-data", "r", "--webui-data", "w"]),
        &env(),
    )
    .unwrap();
    assert!(matches!(chromium, Command::MigrateChromium(_)));
}
