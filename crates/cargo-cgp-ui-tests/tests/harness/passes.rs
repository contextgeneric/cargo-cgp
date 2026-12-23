//! Tests for the checks that compare passes ([`cargo_cgp_ui_tests::passes`]) and for the JSON
//! reduction.

use std::fs;
use std::time::Duration;

use cargo_cgp_ui_tests::directives::parse;
use cargo_cgp_ui_tests::passes::{
    Baseline, cgp_codes, diagnostic_blocks, expand_status_check, header_check, pass_through_check,
    reduce_json, status_check, timeout_check,
};
use cargo_cgp_ui_tests::snapshot::Outcome;

fn is_ok(outcome: &Outcome) -> bool {
    matches!(outcome, Outcome::Ok)
}

fn mismatch(outcome: Outcome) -> String {
    match outcome {
        Outcome::Mismatch(text) => text,
        _ => panic!("expected a mismatch"),
    }
}

/// Property: `expand_status_check` is `Ok` iff the exit status and the reported errors agree. The
/// first failing input is the shape of a bug `cargo cgp expand` had: an error, then exit 0.
#[test]
fn an_expansions_status_must_match_its_reported_errors() {
    let error = "error[E0425]: cannot find type `Missing` in this scope\n";
    assert!(is_ok(&expand_status_check(true, "")));
    assert!(is_ok(&expand_status_check(true, "warning: unused\n")));
    assert!(is_ok(&expand_status_check(false, error)));
    let text = mismatch(expand_status_check(true, error));
    assert!(text.contains("reported an error but exited 0"), "{text}");
    let text = mismatch(expand_status_check(false, ""));
    assert!(text.contains("failed without reporting an error"), "{text}");
}

// Property: `timeout_check` is `Ok` iff no command timed out, and its report names each one that
//   did, with the deadline.
#[test]
fn a_timed_out_command_fails_the_fixture() {
    let deadline = Duration::from_secs(600);
    assert!(is_ok(&timeout_check(&[("cargo check", false)], deadline)));
    let text = mismatch(timeout_check(
        &[
            ("cargo check", false),
            ("cargo cgp check", true),
            ("cargo cgp expand", true),
        ],
        deadline,
    ));
    assert_eq!(
        text,
        "  --- timeout: `cargo cgp check`, `cargo cgp expand` did not finish within 600 s ---\n"
    );
}

#[test]
fn agreeing_exit_statuses_pass() {
    assert!(is_ok(&status_check(true, true)));
    assert!(is_ok(&status_check(false, false)));
}

#[test]
fn disagreeing_exit_statuses_fail() {
    let text = mismatch(status_check(false, true));
    assert!(
        text.contains("plain `cargo check` fails but `cargo cgp check` compiles"),
        "{text}"
    );
    assert!(!is_ok(&status_check(true, false)));
}

// Property: the postcondition of `Baseline::from_snapshot`, for a clean compile, a warning whose
//   text names an error, a coded error after a warning, and a compiler crash.
#[test]
fn a_snapshot_records_a_failure_iff_it_holds_an_error() {
    let compiles = |snapshot: &str| Baseline::from_snapshot(snapshot.to_owned()).success;
    assert!(compiles("\n"));
    assert!(compiles(
        "warning: unused variable: `error`\n  | error here\n"
    ));
    assert!(!compiles(
        "warning: unused\n\nerror[E0308]: mismatched types\n"
    ));
    assert!(!compiles("error: the compiler unexpectedly panicked\n"));
}

// Concern: a fixture whose `.rust.stderr` was deleted could be checked against an empty baseline,
//   which reads as a clean compile.
// Handled: `Baseline::read_committed` reports the missing file instead of a baseline.
#[test]
fn a_missing_committed_baseline_is_reported() {
    let fixture = std::env::temp_dir().join(format!("cgp-ui-baseline-{}.rs", std::process::id()));
    let snapshot = fixture.with_extension("rust.stderr");
    let _ = fs::remove_file(&snapshot);
    let Err(missing) = Baseline::read_committed(&fixture) else {
        panic!("a missing snapshot gives no baseline");
    };
    let text = mismatch(missing);
    assert!(text.contains("rust: missing snapshot"), "{text}");

    fs::write(&snapshot, "error: a\n").unwrap();
    let baseline = Baseline::read_committed(&fixture);
    let _ = fs::remove_file(&snapshot);
    assert!(baseline.is_ok_and(|baseline| !baseline.success && baseline.stderr == "error: a\n"));
}

#[test]
fn pass_through_requires_equal_output() {
    assert!(is_ok(&pass_through_check("error: a\n", "error: a", None)));
    let text = mismatch(pass_through_check(
        "expected `a::Foo`",
        "expected `Foo`",
        None,
    ));
    assert!(
        text.contains("- expected `a::Foo`") && text.contains("+ expected `Foo`"),
        "{text}"
    );
}

const FIRST: &str = "error[E0308]: mismatched types\n --> src/main.rs:3:5\n  |\n3 |     x\n";
const SECOND: &str = "error[E0425]: cannot find value `y`\n --> src/main.rs:9:5\n";
const FOOTER: &str = "For more information about an error, try `rustc --explain E0308`.\n";

// Property: the postcondition of `diagnostic_blocks`: the same diagnostics in another order give
//   equal results, and one shown twice differs from it shown once.
#[test]
fn diagnostic_blocks_ignore_order_but_count_repeats() {
    let rustc = format!("{FIRST}\n{SECOND}\n{FOOTER}");
    let reordered = format!("{SECOND}\n{FIRST}\n{FOOTER}");
    let repeated = format!("{FIRST}\n{FIRST}\n{SECOND}\n{FOOTER}");
    assert_eq!(diagnostic_blocks(&rustc), diagnostic_blocks(&reordered));
    assert_ne!(diagnostic_blocks(&rustc), diagnostic_blocks(&repeated));
    assert_eq!(diagnostic_blocks(&rustc).len(), 3);
}

// Property: the pass-through check accepts the tool's output in another order than rustc's, and
//   rejects one that drops a repeat rustc printed.
#[test]
fn pass_through_compares_the_diagnostics_in_any_order() {
    let rustc = format!("{FIRST}\n{FIRST}\n{SECOND}\n{FOOTER}");
    let reordered = format!("{SECOND}\n{FIRST}\n{FIRST}\n{FOOTER}");
    let merged = format!("{FIRST}\n{SECOND}\n{FOOTER}");
    assert!(is_ok(&pass_through_check(&rustc, &reordered, None)));
    assert!(!is_ok(&pass_through_check(&rustc, &merged, None)));
    assert!(is_ok(&pass_through_check(
        &rustc,
        &merged,
        Some("merges a repeat")
    )));
}

#[test]
fn a_rewrites_falsely_marker_expects_a_difference() {
    assert!(is_ok(&pass_through_check("a", "b", Some("strips paths"))));
    let text = mismatch(pass_through_check("a", "a", Some("strips paths")));
    assert!(
        text.contains("remove the `//@rewrites-falsely: strips paths` marker"),
        "{text}"
    );
}

#[test]
fn reduces_cargo_json_to_compiler_messages() {
    let stream = r#"{"reason":"compiler-artifact","package_id":"cgp"}
{"reason":"compiler-message","message":{"level":"error","code":{"code":"E0277","explanation":"long"},"message":"[CGP-E001] headline","rendered":"full text","spans":[{"file_name":"src/main.rs","line_start":3,"column_start":5,"is_primary":true,"label":"here"}],"children":[{"level":"note","message":"root cause: x","spans":[]}]}}
{"reason":"build-finished","success":false}"#;
    let reduced = reduce_json(stream);
    let value: serde_json::Value = serde_json::from_str(&reduced).unwrap();
    assert_eq!(
        value,
        serde_json::json!([{
            "level": "error",
            "code": "E0277",
            "message": "[CGP-E001] headline",
            "spans": [{"file": "src/main.rs", "line": 3, "column": 5, "primary": true, "label": "here"}],
            "children": [{"level": "note", "message": "root cause: x", "spans": []}],
        }])
    );
}

#[test]
fn keeps_a_suggestions_end_replacement_and_applicability() {
    let stream = r#"{"reason":"compiler-message","message":{"level":"error","code":null,"message":"m","spans":[],"children":[{"level":"help","message":"import it","spans":[{"file_name":"src/main.rs","line_start":1,"column_start":1,"is_primary":true,"label":null,"line_end":1,"column_end":1,"suggested_replacement":"use a::B;\n","suggestion_applicability":"MachineApplicable"}]}]}}"#;
    let value: serde_json::Value = serde_json::from_str(&reduce_json(stream)).unwrap();
    assert_eq!(
        value[0]["children"][0]["spans"],
        serde_json::json!([{
            "file": "src/main.rs",
            "line": 1,
            "column": 1,
            "primary": true,
            "label": null,
            "end_line": 1,
            "end_column": 1,
            "replacement": "use a::B;\n",
            "applicability": "MachineApplicable",
        }])
    );
}

#[test]
fn collects_the_distinct_codes_in_order() {
    let output =
        "error[E0277]: [CGP-E001] x\n  [CGP-E110] y\n  [CGP-E101] z [CGP-E110]\n CGP-E1 short";
    assert_eq!(cgp_codes(output), ["CGP-E001", "CGP-E101", "CGP-E110"]);
}

#[test]
fn the_header_must_list_the_output_codes_exactly() {
    let header = parse(
        "//@quality: acceptable\n//@codes: CGP-E001 CGP-E110\n",
        "demo.rs",
    );
    assert!(is_ok(&header_check(
        false,
        &header,
        "[CGP-E110] then [CGP-E001]"
    )));
    let text = mismatch(header_check(false, &header, "[CGP-E001] only"));
    assert!(
        text.contains("`//@codes: CGP-E001 CGP-E110` but the output carries CGP-E001"),
        "{text}"
    );
}

#[test]
fn an_error_fixture_must_declare_its_header() {
    let text = mismatch(header_check(false, &parse("fn main() {}\n", "demo.rs"), ""));
    assert!(
        text.contains("no `//@quality:` directive") && text.contains("no `//@codes:` directive"),
        "{text}"
    );
    assert!(is_ok(&header_check(
        true,
        &parse("fn main() {}\n", "demo.rs"),
        ""
    )));
}

#[test]
fn codes_none_requires_an_uncoded_output() {
    let header = parse("//@quality: usability\n//@codes: none\n", "demo.rs");
    assert!(is_ok(&header_check(false, &header, "error[E0425]: plain")));
    assert!(!is_ok(&header_check(false, &header, "[CGP-E020] coded")));
}
