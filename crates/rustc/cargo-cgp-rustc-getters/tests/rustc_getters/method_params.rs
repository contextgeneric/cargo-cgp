//! The parameters of a getter, and the trait that declares it, answered by the compiler's context.

use cargo_cgp_getters::{CanListCopiedReturns as _, CanListMethodParams as _};
use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_testing::last_place_of;

use crate::rustc_getters::support::with_items;

/// Check the one getter that the macro call `/*x*/ #[…]` of `items` writes: the name of the trait
/// that declares it, and its parameters, each as its name, its type, and whether that is a `&mut`
/// reference.
fn check(items: &str, declared_by: &str, expected: &[(&str, &str, bool)]) {
    let items = format!(
        "#[cgp_type] pub trait HasRequestType {{ type Request; }}
         pub trait HasPart<T> {{ type Part; }}
         pub struct Tag;
         {items}"
    );
    with_items(&items, |cx, source| {
        let call = last_place_of(cx.tcx, source, "/*x*/ #[cgp");
        let caret = local_body_exprs(cx.tcx)
            .map(|expr| expr.span)
            .find(|span| span.from_expansion() && call.overlaps(span.source_callsite()))
            .expect("the macro writes an expression");
        let copied = cx.copied_returns_at(caret);
        let method = copied.first().expect("a getter copies its return").method;
        assert_eq!(
            cx.tcx.item_name(cx.tcx.parent(method)).as_str(),
            declared_by
        );
        let params = cx.method_params(method);
        let found: Vec<(String, String, bool)> = params
            .into_iter()
            .map(|param| (param.name, param.ty.to_string(), param.is_mut_ref))
            .collect();
        let expected = expected
            .iter()
            .map(|(name, ty, by_mut)| ((*name).to_owned(), (*ty).to_owned(), *by_mut));
        assert_eq!(found, expected.collect::<Vec<_>>());
    });
}

// Property: the parameters are those of the trait that the program wrote, in their order, with the
//   receiver as `self`. An associated type of `Self` has its short name, and one of a trait with
//   arguments does not. A lifetime that a call chooses is left out, and one of the trait stays.
#[test]
fn the_parameters_are_those_of_the_written_trait() {
    check(
        "/*x*/ #[cgp_auto_getter] pub trait HasName { fn name(&self) -> u8; }",
        "HasName",
        &[("self", "&Self", false)],
    );
    check(
        "/*x*/ #[cgp_auto_getter] pub trait HasName<'a> { fn name(&'a mut self) -> u8; }",
        "HasName",
        &[("self", "&'a mut Self", true)],
    );
    check(
        "/*x*/ #[cgp_auto_getter] #[use_type(HasRequestType.Request)]
         pub trait HasName { fn name(_: &Vec<Request>, tag: PhantomData<Tag>) -> u8; }",
        "HasName",
        &[
            ("_", "&std::vec::Vec<Self::Request>", false),
            ("tag", "std::marker::PhantomData<Tag>", false),
        ],
    );
    check(
        "/*x*/ #[cgp_auto_getter]
         pub trait HasName: HasPart<u8> { fn name(part: &mut <Self as HasPart<u8>>::Part) -> u8; }",
        "HasName",
        &[("part", "&mut <Self as HasPart<u8>>::Part", true)],
    );
}

// Property: a getter component's method is the consumer trait's, with its receiver, although the
//   macro writes the copy in impls of the provider trait.
#[test]
fn a_component_has_the_parameters_of_its_consumer_trait() {
    check(
        "/*x*/ #[cgp_getter] pub trait HasName { fn name(&mut self) -> u8; }",
        "HasName",
        &[("self", "&mut Self", true)],
    );
    check(
        "/*x*/ #[cgp_getter] #[use_type(HasRequestType.Request)]
         pub trait HasName { fn name(request: &Request) -> u8; }",
        "HasName",
        &[("request", "&Self::Request", false)],
    );
}
