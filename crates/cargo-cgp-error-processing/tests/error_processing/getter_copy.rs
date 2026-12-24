//! Tests for the wording of a getter trait whose owned returns are not `Copy` (`[CGP-E071]`).
//!
//! `plan_getter_returns_non_copy` and `getter_returns_non_copy_helps` are pure functions over the
//! rustc-free [`GetterReturnsNonCopy`] model, so they are driven over hand-built values. The
//! driver fills the model in when a getter macro's `copy_value` call fails.

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_error_processing::{
    GetterReturnsNonCopy, OwnedGetter, getter_returns_non_copy_helps, plan_getter_returns_non_copy,
};

fn getter(method: &str, return_ty: &str, borrow: BorrowShape) -> OwnedGetter {
    OwnedGetter {
        method: method.to_owned(),
        return_ty: return_ty.to_owned(),
        borrow,
    }
}

// Property: for one getter, the header names the getter and its return type. The one help returns
//   a reference in the return type's borrowed form.
#[test]
fn one_getter_names_its_return_type_and_the_borrowed_return() {
    let mistake = GetterReturnsNonCopy {
        getters: vec![getter("name", "String", BorrowShape::Str)],
    };
    assert_eq!(
        plan_getter_returns_non_copy(&mistake),
        "[CGP-E071] the getter `name` returns `String` by value, and `String` is not `Copy`",
    );
    assert_eq!(
        getter_returns_non_copy_helps(&mistake),
        vec!["return a reference, as `fn name(&self) -> &str`".to_owned()],
    );
}

// Property: for several getters, the header lists each getter in the model's order, and each
//   getter gets its own help in that order, with its own borrowed return.
#[test]
fn several_getters_are_listed_with_a_help_each() {
    let mistake = GetterReturnsNonCopy {
        getters: vec![
            getter("name", "String", BorrowShape::Str),
            getter("config", "Config", BorrowShape::Ref),
        ],
    };
    assert_eq!(
        plan_getter_returns_non_copy(&mistake),
        "[CGP-E071] the getters `name` and `config` return fields by value whose types are not \
         `Copy`",
    );
    assert_eq!(
        getter_returns_non_copy_helps(&mistake),
        vec![
            "return a reference, as `fn name(&self) -> &str`".to_owned(),
            "return a reference, as `fn config(&self) -> &Config`".to_owned(),
        ],
    );
}
