//! Tests for output normalization ([`cargo_cgp_ui_tests::normalize::normalize`]).

use std::path::PathBuf;

use cargo_cgp_ui_tests::normalize::{normalize, normalize_baseline};

fn harness_dir() -> PathBuf {
    PathBuf::from("/home/x/proj/target/ui-harness")
}

fn cgp_root() -> PathBuf {
    PathBuf::from("/home/x/cgp")
}

fn sysroot() -> PathBuf {
    PathBuf::from("/home/x/.rustup/toolchains/nightly-2026-09-14-aarch64-unknown-linux-gnu")
}

#[test]
fn replaces_paths_and_drops_noise_lines() {
    let raw = "\
error: boom
  --> /home/x/cgp/crates/core/cgp-field/src/traits/has_field.rs:50:1
   = note: the full name for the type has been written to '/home/x/proj/target/ui-harness/target/debug/deps/ui-abc.long-type-9.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = help: keep this
error: could not compile `ui` (bin \"ui\") due to 1 previous error";
    let out = normalize(raw, &harness_dir(), &cgp_root(), &sysroot());
    assert_eq!(
        out,
        "\
error: boom
  --> $CGP/crates/core/cgp-field/src/traits/has_field.rs:50:1
   = help: keep this"
    );
}

// Property: for all paths under the sibling `cgp-crates` checkout, normalization writes
// `$CGP_CRATES`, not `$CGP` followed by the rest of the directory's name.
// Concern: the `cgp` checkout's path is a prefix of the `cgp-crates` checkout's path, so replacing
// `$CGP` first would turn `/home/x/cgp-crates/…` into `$CGP-crates/…`.
// Handled: `replace_paths` replaces the `cgp-crates` root before the `cgp` root.
#[test]
fn replaces_the_cgp_crates_checkout_before_the_cgp_checkout() {
    let raw = "\
  --> /home/x/cgp-crates/crates/error/cgp-error-std/src/impls/raise_boxed.rs:75:1
  --> /home/x/cgp/crates/core/cgp-error/src/traits/can_raise_error.rs:10:1";
    assert_eq!(
        normalize(raw, &harness_dir(), &cgp_root(), &sysroot()),
        "\
  --> $CGP_CRATES/crates/error/cgp-error-std/src/impls/raise_boxed.rs:75:1
  --> $CGP/crates/core/cgp-error/src/traits/can_raise_error.rs:10:1"
    );
}

// Property: for all paths under the directory of the auxiliary crates, normalization writes `$AUX`,
// wherever the target directory is.
// Concern: that directory stands beside the throwaway crate and not in it, so `$DIR` leaves it, and
// the snapshot holds a path that only one machine has.
// Handled: `replace_paths` derives it from the throwaway crate's directory.
#[test]
fn replaces_the_directory_of_the_auxiliary_crates() {
    let raw = "\
  --> /home/x/target/ui-harness/aux/cgp-test-crate-a/src/lib.rs:96:9
  --> /home/x/target/ui-harness/worker-3/src/main.rs:4:1";
    let worker_dir = PathBuf::from("/home/x/target/ui-harness/worker-3");
    assert_eq!(
        normalize(raw, &worker_dir, &cgp_root(), &sysroot()),
        "\
  --> $AUX/cgp-test-crate-a/src/lib.rs:96:9
  --> $DIR/src/main.rs:4:1"
    );
}

#[test]
fn collapses_chars_spines_regardless_of_truncation() {
    // The baseline renders a field-name spine non-deterministically: sometimes spelled to `Nil`,
    // sometimes truncated to `_` at a varying depth. Every form must collapse to one placeholder.
    let full = "`HasField<Symbol<4, Chars<'m', Chars<'a', Chars<'s', Chars<'s', Nil>>>>>>`";
    let truncated_deep = "`HasField<Symbol<4, Chars<'m', Chars<'a', Chars<'s', Chars<'s', _>>>>>>`";
    let truncated_shallow = "`HasField<Symbol<4, Chars<'m', Chars<'a', _>>>>`";
    let expected = "`HasField<Symbol<4, Chars<..>>>`";
    for input in [full, truncated_deep, truncated_shallow] {
        assert_eq!(
            normalize_baseline(input, &harness_dir(), &cgp_root(), &sysroot()),
            expected
        );
    }
}

#[test]
fn collapses_qualified_and_multiple_spines() {
    // The baseline's primary "is not implemented" line prints the fully-qualified
    // `cgp::prelude::Chars` path; the prefix (no angle brackets) is kept, only the spine
    // collapses, and each spine on the line collapses.
    let input = "`HasField<Symbol<1, cgp::prelude::Chars<'a', cgp::prelude::Chars<'b', Nil>>>>` \
                 and `HasField<Symbol<1, cgp::prelude::Chars<'c', _>>>`";
    let expected = "`HasField<Symbol<1, cgp::prelude::Chars<..>>>` and `HasField<Symbol<1, cgp::prelude::Chars<..>>>`";
    assert_eq!(
        normalize_baseline(input, &harness_dir(), &cgp_root(), &sysroot()),
        expected
    );
}

#[test]
fn replaces_the_sysroot_in_a_standard_library_note() {
    // A diagnostic that points into the standard library names a path holding the user's home
    // directory, the pinned nightly, and the host target triple, none of which may reach a
    // snapshot. Whether rustc can show the source line depends on the `rust-src` component, which
    // `rust-toolchain.toml` pins for exactly that reason; the path itself is normalized here.
    let raw = "\
note: required by an implicit `Sized` bound in `Option`
   --> /home/x/.rustup/toolchains/nightly-2026-09-14-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/option.rs:598:17";
    assert_eq!(
        normalize(raw, &harness_dir(), &cgp_root(), &sysroot()),
        "\
note: required by an implicit `Sized` bound in `Option`
   --> $SYSROOT/lib/rustlib/src/rust/library/core/src/option.rs:598:17"
    );
}

#[test]
fn the_tool_output_keeps_a_chars_spine() {
    // A raw spine in the tool's output means its resugaring declined, so the tool pass must not
    // collapse it the way the baseline's run-to-run truncation is collapsed.
    let spine = "`HasField<Symbol<1, Chars<'a', Nil>>>`";
    assert_eq!(
        normalize(spine, &harness_dir(), &cgp_root(), &sysroot()),
        spine
    );
}

#[test]
fn drops_the_coverage_failure_line() {
    // Under coverage instrumentation cargo adds its own failure line for the compiler process.
    let raw = "\
error: boom
error: process didn't exit successfully: `/home/x/rustc --crate-name ui` (exit status: 1)";
    assert_eq!(
        normalize(raw, &harness_dir(), &cgp_root(), &sysroot()),
        "error: boom"
    );
}

#[test]
fn replaces_the_thread_id_of_a_panic() {
    let raw = "\
thread 'rustc' (3683731) panicked at /rustc-dev/abc/compiler/rustc_errors/src/lib.rs:1506:17:
aborting after 2 errors
thread 'main' (12) panicked at src/main.rs:1:1:
thread 'rustc' panicked at src/main.rs:1:1:
note: thread 'rustc' (3683731) panicked";
    let out = normalize(raw, &harness_dir(), &cgp_root(), &sysroot());
    assert_eq!(
        out,
        "\
thread 'rustc' ($TID) panicked at /rustc-dev/abc/compiler/rustc_errors/src/lib.rs:1506:17:
aborting after 2 errors
thread 'main' ($TID) panicked at src/main.rs:1:1:
thread 'rustc' panicked at src/main.rs:1:1:
note: thread 'rustc' (3683731) panicked"
    );
}

#[test]
fn replaces_the_host_and_driver_version_of_a_crash_report() {
    // A crash report names the host rustc was built for and the driver's version, neither of which
    // may reach a snapshot: the first differs per machine, and the second ahead of a release. The
    // compiler's own version stays, so a toolchain bump still shows in the diff.
    let raw = "\
note: rustc 1.101.0-nightly (32dba69d6 2026-10-09) running on x86_64-unknown-linux-gnu
note: cargo-cgp-driver version: 9.9.9
note: rustc 1.101.0-nightly stands as written";
    assert_eq!(
        normalize(raw, &harness_dir(), &cgp_root(), &sysroot()),
        "\
note: rustc 1.101.0-nightly (32dba69d6 2026-10-09) running on $HOST
note: cargo-cgp-driver version: $VERSION
note: rustc 1.101.0-nightly stands as written"
    );
}

#[test]
fn drops_the_incremental_flag_from_a_compiler_flags_note() {
    // Property: a crash report's compiler flags read the same whatever `CARGO_INCREMENTAL` the
    // caller set, because the variable is an environment setting rather than diagnostic content
    // and the workspace's CI sets it to `0` while a developer's shell leaves cargo's default on.
    // Rustc renders the flag either with its own `-C` or bare after another `-C` value.
    let expected = "note: compiler flags: --crate-type bin -C embed-bitcode=no -C debuginfo=2 -Z treat-err-as-bug=2";
    for input in [
        "note: compiler flags: --crate-type bin -C embed-bitcode=no -C debuginfo=2 -C incremental=[REDACTED] -Z treat-err-as-bug=2",
        "note: compiler flags: --crate-type bin -C embed-bitcode=no -C debuginfo=2 incremental=[REDACTED] -Z treat-err-as-bug=2",
    ] {
        assert_eq!(
            normalize(input, &harness_dir(), &cgp_root(), &sysroot()),
            expected,
            "{input}"
        );
    }
    // A flag last in the list would otherwise leave the space before it at the line's end, which
    // the snapshot compares.
    assert_eq!(
        normalize(
            "note: compiler flags: --crate-type bin -C incremental=[REDACTED]",
            &harness_dir(),
            &cgp_root(),
            &sysroot()
        ),
        "note: compiler flags: --crate-type bin"
    );
}

#[test]
fn drops_the_thread_count_from_a_compiler_flags_note() {
    // Property: a crash report's compiler flags read the same with one thread, a count, and
    // rustc's default, because `-Z threads=…` comes from the harness's `--threads` mode, which
    // every snapshot must hold under. The other `-Z` flag stays.
    let expected = "note: compiler flags: --crate-type bin -C debuginfo=2 -Z treat-err-as-bug=2";
    for input in [
        "note: compiler flags: --crate-type bin -C debuginfo=2 -Z treat-err-as-bug=2 -Z threads=1",
        "note: compiler flags: --crate-type bin -C debuginfo=2 -Z threads=8 -Z treat-err-as-bug=2",
        "note: compiler flags: --crate-type bin -C debuginfo=2 -C incremental=[REDACTED] -Z treat-err-as-bug=2 -Z threads=8",
        expected,
    ] {
        assert_eq!(
            normalize(input, &harness_dir(), &cgp_root(), &sysroot()),
            expected,
            "{input}"
        );
    }
}

#[test]
fn keeps_a_mention_of_incremental_outside_a_compiler_flags_note() {
    // The rewrite is scoped to the crash report's flag line, so a diagnostic that talks about the
    // incremental cache keeps its wording.
    let input = "note: the incremental cache entry is stale";
    assert_eq!(
        normalize(input, &harness_dir(), &cgp_root(), &sysroot()),
        input
    );
}
