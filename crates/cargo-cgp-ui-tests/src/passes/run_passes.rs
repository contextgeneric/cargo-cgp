//! Running every pass and check for one fixture.

use std::path::Path;

use crate::directives::Directives;
use crate::options::Options;
use crate::passes::baseline::Baseline;
use crate::passes::checks::{
    expand_status_check, header_check, pass_through_check, status_check, timeout_check,
};
use crate::passes::pass_paths::Paths;
use crate::passes::snapshot_passes::{cgp_stderr_pass, expand_pass, json_pass, rust_stderr_pass};
use crate::snapshot::Outcome;
use crate::{harness, normalize};

/// Run the passes and checks for one fixture and return each one's label and outcome: the rust
/// pass records the plain-compiler `.rust.stderr` baseline, the cgp pass owns the tool's
/// `.cgp.stderr`, the expand pass owns the `.expand.rs` generated code, the status check compares
/// the two compilers' exit statuses, the timeout check reports a command killed at its deadline,
/// and, where they apply, the pass-through check and the JSON pass.
///
/// Under `--committed-baseline` the rust pass is left out, and the status and pass-through checks
/// read plain `cargo check`'s side from the committed `.rust.stderr`. A missing one is reported in
/// the pass's place, and those two checks are then left out.
///
/// `tool_env` is the environment of the tool's passes, from [`harness::tool_env`]. Under a
/// parallel `--threads`, a fixture marked `//@varies-under-threads:` skips the tool's snapshot
/// comparisons and keeps every check.
pub fn run_passes(
    options: &Options,
    fixture: &Path,
    name: &str,
    directives: &Directives,
    tool_env: &[(String, String)],
    paths: &Paths<'_>,
) -> Vec<(&'static str, Outcome)> {
    let timeout = options.timeout;
    let (rust_outcome, baseline, rust_timed_out) = if options.committed_baseline {
        match Baseline::read_committed(fixture) {
            Ok(baseline) => (None, Some(baseline), false),
            Err(missing) => (Some(missing), None, false),
        }
    } else {
        let rust = harness::run_fixture_rust(paths.harness_crate, fixture, timeout);
        let outcome = rust_stderr_pass(&rust, fixture, paths, options.bless);
        let baseline = Baseline::from_run(&rust, paths);
        (Some(outcome), Some(baseline), rust.timed_out)
    };
    let cgp = harness::run_fixture(paths.harness_crate, fixture, tool_env, timeout);
    let expand = harness::run_fixture_expand(paths.harness_crate, fixture, tool_env, timeout);

    let skip_tool_snapshots =
        options.threads.is_parallel() && directives.varies_under_threads.is_some();
    let cgp_outcome = if skip_tool_snapshots {
        Outcome::Ok
    } else {
        cgp_stderr_pass(&cgp, fixture, paths, options.bless)
    };

    let mut outcomes = Vec::new();
    outcomes.extend(rust_outcome.map(|outcome| ("rust", outcome)));
    outcomes.extend([
        ("cgp", cgp_outcome),
        (
            "expand",
            expand_pass(&expand.expansion, fixture, paths, options.bless),
        ),
    ]);
    if let Some(baseline) = &baseline {
        outcomes.push(("status", status_check(baseline.success, cgp.success)));
    }
    outcomes.push((
        "expand status",
        expand_status_check(expand.run.success, &expand.run.stderr),
    ));

    let exempt = ["ok/", "pass-through/", "robustness/"]
        .iter()
        .any(|dir| name.starts_with(dir));
    let tool_output = normalize::normalize(
        &cgp.stderr,
        paths.harness_crate,
        paths.cgp_root,
        paths.sysroot,
    );
    outcomes.push(("header", header_check(exempt, directives, &tool_output)));

    if let Some(baseline) = &baseline
        && name.starts_with("pass-through/")
    {
        // The tool's output is normalized as the baseline is, so only the diagnostics can differ.
        let tool_output = normalize::normalize_baseline(
            &cgp.stderr,
            paths.harness_crate,
            paths.cgp_root,
            paths.sysroot,
        );
        outcomes.push((
            "pass-through",
            pass_through_check(
                &baseline.stderr,
                &tool_output,
                directives.rewrites_falsely.as_deref(),
            ),
        ));
    }

    let mut json_timed_out = false;
    if directives.json {
        let (outcome, timed_out) = json_pass(
            fixture,
            tool_env,
            paths,
            options.bless,
            skip_tool_snapshots,
            timeout,
        );
        json_timed_out = timed_out;
        outcomes.push(("json", outcome));
    }

    let commands = [
        ("cargo check", rust_timed_out),
        ("cargo cgp check", cgp.timed_out),
        ("cargo cgp expand", expand.run.timed_out),
        ("cargo cgp check --message-format=json", json_timed_out),
    ];
    outcomes.push(("timeout", timeout_check(&commands, timeout)));

    outcomes
}
