//! Tests for which qualified names stay qualified.

use cargo_cgp_strip_paths::AmbiguousNames;

// Property: for all paths rustc prints for a glob-imported item, `keeps_qualifier` is false, and a
// tail starting at a root name names another item.
#[test]
fn a_glob_item_reads_bare_from_each_path_rustc_prints() {
    // rustc prints a glob-imported item from any enclosing module whose name it trims, so each such
    // tail names the item; a tail starting at a crate-root name is the root item's own path.
    let ambiguous = AmbiguousNames::new(
        [(
            "EvalAdd".to_owned(),
            vec!["providers::eval::add::EvalAdd".to_owned()],
        )],
        ["eval".to_owned()],
    );
    assert!(!ambiguous.keeps_qualifier("providers::eval::add::EvalAdd", "EvalAdd"));
    assert!(!ambiguous.keeps_qualifier("add::EvalAdd", "EvalAdd"));
    assert!(ambiguous.keeps_qualifier("eval::add::EvalAdd", "EvalAdd"));
    assert!(ambiguous.keeps_qualifier("other::add::EvalAdd", "EvalAdd"));
}

// Property: a name keeps its qualifier exactly where the globs bring in several items under it,
//   also when each comes from an import of its own. An item that two globs bring in is one item.
#[test]
fn a_name_that_globs_bring_in_twice_stays_qualified() {
    let imported = |paths: &[&str]| {
        let imports = paths
            .iter()
            .map(|path| ("CanMeasure".to_owned(), vec![(*path).to_owned()]));
        AmbiguousNames::new(imports, [])
    };
    let two = imported(&["metric::CanMeasure", "imperial::CanMeasure"]);
    assert!(two.keeps_qualifier("metric::CanMeasure", "CanMeasure"));
    assert!(two.keeps_qualifier("imperial::CanMeasure", "CanMeasure"));
    let one = imported(&["metric::CanMeasure", "metric::CanMeasure"]);
    assert!(!one.keeps_qualifier("metric::CanMeasure", "CanMeasure"));
}
