//! Tests for the decision on the getters whose owned returns are not `Copy`, over a program given
//! as lists.

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_getters::{ClassifyGetterReturnsNonCopy as _, CopiedReturn, CopyBound, OwnedGetter};

use crate::getters::getter_cx::{CARET, ProgramCx, copied, reported_params};

/// The getters that are reported for the macro call at `caret`, or `None` for no report.
fn reported(
    copied: &[(&'static str, CopiedReturn<ProgramCx>)],
    caret: &'static str,
) -> Option<Vec<OwnedGetter>> {
    let program = ProgramCx {
        copied: copied.to_vec(),
        copy_types: vec!["u8", "Option<u8>", "?Key"],
    };
    let mistake = program.classify_getter_returns_non_copy(caret)?;
    Some(mistake.getters)
}

/// The getter `method`, which returns a `return_ty` that is borrowed as `borrow`.
fn getter(method: &str, return_ty: &str, borrow: BorrowShape) -> OwnedGetter {
    OwnedGetter {
        method: method.to_owned(),
        params: reported_params(),
        return_ty: format!("written {return_ty}"),
        borrow,
        missing_bounds: Vec::new(),
    }
}

// Property: a getter is reported exactly when it stands at the caret and its return type is not
//   `Copy` in any case. The getters keep the order of the list, each with its parameters and the
//   borrowed form of its type.
#[test]
fn a_getter_is_reported_when_its_type_is_not_copy() {
    let program = [
        copied("shop::HasAge::age", Some("u8")),
        copied("shop::HasName::name", Some("String")),
        copied("shop::HasItems::items", Some("Vec<?Item>")),
        copied("shop::HasText::text", None),
        copied("shop::HasNick::nick", Some("Option<String>")),
        copied("shop::HasSize::size", Some("Option<u8>")),
        copied("shop::HasConfig::config", Some("Config")),
        (
            "another macro call",
            copied("shop::HasLog::log", Some("Log")).1,
        ),
    ];
    let expected = vec![
        getter("name", "String", BorrowShape::Str),
        getter("items", "Vec<?Item>", BorrowShape::Ref),
        getter("nick", "Option<String>", BorrowShape::OptionStr),
        getter("config", "Config", BorrowShape::Ref),
    ];
    assert_eq!(reported(&program, CARET), Some(expected));
    let other = vec![getter("log", "Log", BorrowShape::Ref)];
    assert_eq!(reported(&program, "another macro call"), Some(other));
    assert_eq!(reported(&program, "no macro call"), None);
}

// Property: without a getter to report there is no mistake, whether none stands at the caret or
//   each of them is left out.
#[test]
fn getters_that_are_all_left_out_give_no_mistake() {
    assert_eq!(reported(&[], CARET), None);
    let left = [
        copied("shop::HasAge::age", Some("u8")),
        copied("shop::HasKey::key", Some("?Key")),
        copied("shop::HasText::text", None),
    ];
    assert_eq!(reported(&left, CARET), None);
}

// Property: a getter whose type is `Copy` only with bounds that the trait lacks is reported with
//   each of them, a type of the trait's own by its name. One whose bound is declared is not
//   reported.
#[test]
fn a_getter_is_reported_with_the_bounds_that_it_lacks() {
    let program = [
        copied("shop::HasEntry::entry", Some("(?Item, Option<?Other>)")),
        copied("shop::HasTitle::title", Some("!Title")),
        copied("shop::HasKey::key", Some("?Key")),
    ];
    let of = |ty: &str| CopyBound::Of(format!("written {ty}"));
    let mut entry = getter("entry", "(?Item, Option<?Other>)", BorrowShape::Ref);
    entry.missing_bounds = vec![of("?Item"), of("?Other")];
    let mut title = getter("title", "!Title", BorrowShape::Ref);
    title.missing_bounds = vec![CopyBound::OwnType("!Title".to_owned())];
    assert_eq!(reported(&program, CARET), Some(vec![entry, title]));
}

// Property: of the getters of one name that are not `Copy`, the first is reported alone.
// Concern: a method with two copies, or two traits of one macro call, would repeat a name.
// Handled: a name is taken once. A getter that is left out does not take its name.
#[test]
fn the_first_getter_of_a_name_is_reported() {
    let program = [
        copied("shop::HasAge::name", Some("u8")),
        copied("shop::HasName::name", Some("String")),
        copied("shop::HasName::name", Some("String")),
        copied("mall::HasName::name", Some("Config")),
    ];
    let expected = vec![getter("name", "String", BorrowShape::Str)];
    assert_eq!(reported(&program, CARET), Some(expected));
}
