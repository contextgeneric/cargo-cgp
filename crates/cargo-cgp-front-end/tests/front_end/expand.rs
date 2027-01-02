//! Tests for the `expand` subcommand's helpers. `expand_run.rs` runs the command on a mock.

use std::fs;
use std::path::PathBuf;

use cargo_cgp_front_end::{
    CanReportError as _, CanTakeItem, ExpansionDir, expansion_exit_code, forwards_profile,
    read_expansion,
};

use crate::front_end::support::OsFrontEnd;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// A fresh parent directory under the system temp directory, unique to this test and process.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "cargo-cgp-expand-test-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("creating a scratch directory");
    dir
}

/// Property: for all cargo codes c, `expansion_exit_code(c, true) == c`, and
/// `expansion_exit_code(c, false)` is nonzero and equals c when c is nonzero. The inputs cover each
/// arm: a clean run, a compiler error that still printed an expansion (cargo's 101), an `--item`
/// miss (cargo's 0 with nothing printed), and a crate that failed before expanding.
#[test]
fn a_failure_is_reported_whether_or_not_an_expansion_came_back() {
    assert_eq!(expansion_exit_code(0, true), 0);
    assert_eq!(expansion_exit_code(101, true), 101);
    assert_eq!(expansion_exit_code(0, false), 1);
    assert_eq!(expansion_exit_code(101, false), 101);
}

#[test]
fn detects_a_forwarded_release_flag_in_either_form() {
    assert!(forwards_profile(&args(&["--lib", "--release"])));
    assert!(forwards_profile(&args(&["--lib", "-r"])));
}

#[test]
fn detects_a_forwarded_profile_in_either_form() {
    assert!(forwards_profile(&args(&["--profile", "dev"])));
    assert!(forwards_profile(&args(&["--profile=dev"])));
}

#[test]
fn no_profile_flag_leaves_the_default_to_be_added() {
    assert!(!forwards_profile(&args(&["--lib", "--features", "extra"])));
    // A target named `release` is a value, not the flag, so it must not count.
    assert!(!forwards_profile(&args(&["--bin", "release"])));
}

#[test]
fn each_expansion_gets_a_new_directory_removed_afterwards() {
    let parent = scratch("fresh");
    let first = ExpansionDir::create_in(&parent).expect("a directory");
    let second = ExpansionDir::create_in(&parent).expect("a second directory");

    assert_ne!(first.path(), second.path());
    assert!(first.output_path().starts_with(first.path()));
    let kept = first.path().to_path_buf();
    drop(first);
    assert!(
        !kept.exists(),
        "the directory should be removed with its handle"
    );
    drop(second);
    let _ = fs::remove_dir_all(&parent);
}

#[test]
fn a_name_another_process_holds_is_skipped_not_reused() {
    // Someone else's directory, or a symlink planted at the predictable name, must never become the
    // place the driver writes to.
    let parent = scratch("taken");
    let taken = parent.join(format!("cargo-cgp-expand-{}-0", std::process::id()));
    fs::create_dir(&taken).unwrap();
    fs::write(taken.join("expansion.rs"), "someone else's").unwrap();

    let dir = ExpansionDir::create_in(&parent).expect("a directory under another name");

    assert_ne!(dir.path(), taken);
    drop(dir);
    assert_eq!(
        fs::read_to_string(taken.join("expansion.rs")).unwrap(),
        "someone else's"
    );
    let _ = fs::remove_dir_all(&parent);
}

// Property: `create_in` gives up once 100 names are taken, with an error that names the parent, so
//   it never enters a directory that another run made.
#[test]
fn a_parent_with_every_name_taken_is_an_error() {
    let parent = scratch("all-taken");
    for attempt in 0..100 {
        let name = format!("cargo-cgp-expand-{}-{attempt}", std::process::id());
        fs::create_dir(parent.join(name)).unwrap();
    }

    let error = ExpansionDir::create_in(&parent)
        .err()
        .expect("no name is left to try");

    assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
    assert_eq!(
        error.to_string(),
        format!(
            "every directory name tried under {} is taken",
            parent.display()
        )
    );
    let _ = fs::remove_dir_all(&parent);
}

// Property: `create_in` returns any other failure at once, as the operating system gives it.
#[test]
fn a_missing_parent_is_the_systems_own_error() {
    let parent = scratch("no-parent");
    let error = ExpansionDir::create_in(&parent.join("absent"))
        .err()
        .expect("a directory needs its parent");
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    let _ = fs::remove_dir_all(&parent);
}

// Property: `read_expansion` gives the file's text as it stands, and `None` for a file that is
//   missing or blank, which the caller reports as no expansion.
#[test]
fn only_a_file_with_text_is_an_expansion() {
    let parent = scratch("read");
    let file = parent.join("expansion.rs");
    assert_eq!(read_expansion(&file), None);
    fs::write(&file, " \n\n").unwrap();
    assert_eq!(read_expansion(&file), None);
    fs::write(&file, "\nstruct App;\n").unwrap();
    assert_eq!(read_expansion(&file).as_deref(), Some("\nstruct App;\n"));
    let _ = fs::remove_dir_all(&parent);
}

#[cfg(unix)]
#[test]
fn only_this_user_can_enter_the_directory() {
    use std::os::unix::fs::PermissionsExt;

    let parent = scratch("private");
    let dir = ExpansionDir::create_in(&parent).expect("a directory");
    let mode = fs::metadata(dir.path()).unwrap().permissions().mode();

    assert_eq!(mode & 0o077, 0, "group and others get no access: {mode:o}");
    drop(dir);
    let _ = fs::remove_dir_all(&parent);
}

// Property: `take_item` gives the path of `--item X` and of `--item=X`, and forwards the rest.
#[test]
fn takes_the_item_filter_in_either_form() {
    let (forwarded, item) =
        OsFrontEnd::take_item(&args(&["--lib", "--item", "shapes::Rectangle"])).unwrap();
    assert_eq!(forwarded, ["--lib"]);
    assert_eq!(item.as_deref(), Some("shapes::Rectangle"));

    let (forwarded, item) = OsFrontEnd::take_item(&args(&["--item=shapes", "--lib"])).unwrap();
    assert_eq!(forwarded, ["--lib"]);
    assert_eq!(item.as_deref(), Some("shapes"));
}

// Property: arguments without `--item` are forwarded as they are, in order.
#[test]
fn everything_else_is_forwarded_untouched() {
    let given = args(&["-p", "app", "--lib", "--features", "extra"]);
    let (forwarded, item) = OsFrontEnd::take_item(&given).unwrap();

    assert_eq!(forwarded, given);
    assert!(item.is_none());
}

// Property: a word without the flag is never read as the path.
#[test]
fn a_bare_word_is_left_to_cargo() {
    // A positional cannot be told from a cargo flag's value (`--bin release` names a binary), so
    // the filter is only ever the explicit flag, and a bare word passes through.
    let (forwarded, item) = OsFrontEnd::take_item(&args(&["--bin", "my_module"])).unwrap();

    assert_eq!(forwarded, ["--bin", "my_module"]);
    assert!(item.is_none());
}

// Property: an `--item` with no path, or with an empty one, is an error.
#[test]
fn an_item_filter_without_a_path_says_what_it_needs() {
    for bad in [vec!["--item"], vec!["--item="], vec!["--lib", "--item"]] {
        let error =
            OsFrontEnd::take_item(&args(&bad)).expect_err(&format!("{bad:?} should be rejected"));
        assert_eq!(
            OsFrontEnd.error_report(&error),
            "error: `--item` needs the path of a module or item to expand",
            "{bad:?}"
        );
    }
}

// Property: a second `--item` is an error that names both paths.
#[test]
fn a_repeated_item_filter_says_what_to_do_in_a_help() {
    let error = OsFrontEnd::take_item(&args(&["--item", "a", "--item", "b"])).unwrap_err();
    assert_eq!(
        OsFrontEnd.error_report(&error),
        "error: `--item` was given twice (`a` and `b`)\n\nhelp: expand one path at a time"
    );
}

// Property: a path may start at the crate, and is given as it was written.
#[test]
fn a_crate_rooted_item_path_is_accepted() {
    // The front-end only checks the shape; the driver's parser strips the prefix.
    for spelling in [
        "crate::contexts::app",
        "::contexts::app",
        "self::contexts::app",
    ] {
        let (_, item) = OsFrontEnd::take_item(&args(&["--item", spelling])).expect("a valid path");
        assert_eq!(item.as_deref(), Some(spelling));
    }
}

// Property: a path that is not identifiers joined by `::` is an error that names it.
#[test]
fn a_malformed_item_path_names_the_path() {
    // Rejected here rather than after a build, so a typo costs nothing.
    for bad in [
        "not a path",
        "shapes::",
        "shapes:Rectangle",
        "shapes::<T>",
        "::",
    ] {
        let error = OsFrontEnd::take_item(&args(&["--item", bad]))
            .expect_err(&format!("{bad:?} should be rejected"));
        assert_eq!(
            OsFrontEnd.error_report(&error),
            format!(
                "error: `{bad}` is not an item path: expected `::`-separated identifiers, as in \
                 `shapes::Rectangle`"
            )
        );
    }
}
