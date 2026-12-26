//! Tests for the wording of a getter trait whose owned returns are not `Copy` (`[CGP-E071]`).
//!
//! `plan_getter_returns_non_copy` and `getter_returns_non_copy_helps` are pure functions over the
//! rustc-free [`GetterReturnsNonCopy`] model, so they are driven over hand-built values. The
//! decision fills the model in when a getter macro's `copy_value` call fails.

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_getters::{
    GetterParam, GetterReturnsNonCopy, OwnedGetter, getter_returns_non_copy_helps, lent_return,
    param_text, plan_getter_returns_non_copy,
};

/// A parameter, whose type is a `&mut` reference exactly when its text says so.
fn param(name: &str, ty: &str) -> GetterParam {
    GetterParam {
        name: name.to_owned(),
        ty: ty.to_owned(),
        is_mut_ref: ty.starts_with("&mut "),
    }
}

/// A getter on `&self`.
fn getter(method: &str, return_ty: &str, borrow: BorrowShape) -> OwnedGetter {
    OwnedGetter {
        method: method.to_owned(),
        params: vec![param("self", "&Self")],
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

// Property: a receiver by value or by reference takes its short form, with its lifetime and `mut`,
//   and every other parameter is a name and a type.
#[test]
fn a_parameter_is_written_as_in_a_signature() {
    for (name, ty, expected) in [
        ("self", "&Self", "&self"),
        ("self", "&mut Self", "&mut self"),
        ("self", "&'a mut Self", "&'a mut self"),
        ("self", "Self", "self"),
        ("self", "Box<Self>", "self: Box<Self>"),
        ("self", "&Pin<&mut Self>", "self: &Pin<&mut Self>"),
        ("context", "&Self", "context: &Self"),
        ("request", "&Self::Request", "request: &Self::Request"),
        ("_", "PhantomData<Tag>", "_: PhantomData<Tag>"),
    ] {
        assert_eq!(param_text(&param(name, ty)), expected);
    }
}

// Property: the help writes the getter with the parameters that it has, in their order.
#[test]
fn a_help_keeps_the_parameters() {
    let mut user_name = getter("user_name", "String", BorrowShape::Str);
    user_name.params = vec![param("request", "&Request"), param("_tag", "Tag")];
    let mistake = GetterReturnsNonCopy {
        getters: vec![user_name],
    };
    assert_eq!(
        getter_returns_non_copy_helps(&mistake),
        ["return a reference, as `fn user_name(request: &Request, _tag: Tag) -> &str`"],
    );
}

// Property: only an `Option<String>` behind a `&mut` first parameter is lent as `Option<&mut str>`.
//   Every other return keeps its borrowed form.
#[test]
fn an_option_is_lent_as_its_holder_is_taken() {
    let lent = |params: Vec<GetterParam>, return_ty: &str, borrow: BorrowShape| {
        let mut getter = getter("name", return_ty, borrow);
        getter.params = params;
        lent_return(&getter)
    };
    let mutable = || vec![param("self", "&mut Self")];
    let shared = || vec![param("self", "&Self"), param("other", "&mut u8")];
    let option = "Option<String>";
    assert_eq!(
        lent(mutable(), option, BorrowShape::OptionStr),
        "Option<&mut str>"
    );
    assert_eq!(
        lent(shared(), option, BorrowShape::OptionStr),
        "Option<&str>"
    );
    assert_eq!(
        lent(Vec::new(), option, BorrowShape::OptionStr),
        "Option<&str>"
    );
    assert_eq!(lent(mutable(), "String", BorrowShape::Str), "&str");
    assert_eq!(lent(mutable(), "Vec<u8>", BorrowShape::Ref), "&Vec<u8>");
}
