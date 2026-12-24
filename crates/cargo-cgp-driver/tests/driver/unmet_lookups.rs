//! What the decision on an unmet lookup asks, answered by the compiler's context over impls that
//! the compiler collected.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_providers::{
    CanFindOtherArguments as _, CanRecognizeBlanketDeadEnd as _, CanRecognizeDispatchLookup as _,
    ProviderForOtherArguments,
};
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, Ty};

use crate::driver::subject::{trait_named, with_subject};

/// A component with a parameter, and its providers: `ShowText` has two impls, both for `App`,
/// `ShowAll` one for every context and value, and `Table` none.
const SHOP: &str = "use std::marker::PhantomData;\n\
                    #[cgp_component(Shower)]\n\
                    pub trait CanShow<Value> { fn show(&self, value: Value); }\n\
                    pub struct App;\n\
                    pub struct Other;\n\
                    pub struct Table;\n\
                    pub struct Dispatch<T>(pub PhantomData<T>);\n\
                    #[cgp_impl(new ShowText)]\n\
                    impl Shower<String> for App { fn show(&self, _value: String) {} }\n\
                    #[cgp_impl(ShowText)]\n\
                    impl<T> Shower<Vec<T>> for App { fn show(&self, _value: Vec<T>) {} }\n\
                    #[cgp_impl(new ShowAll)]\n\
                    impl<Value> Shower<Value> { fn show(&self, _value: Value) {} }";

/// Run `check` with the types that `types` lists, as a source writes them, and with the obligation
/// `provider: Shower<context, value>` of the last three.
fn with_parent(
    types: &str,
    check: impl for<'a, 'tcx> FnOnce(RustcCx<'a, 'tcx>, &[Ty<'tcx>], ty::TraitRef<'tcx>) + Send,
) {
    with_subject(SHOP, &format!("Subject = ({types})"), |cx, tuple, _| {
        let types: Vec<_> = tuple.tuple_fields().iter().collect();
        let shower = trait_named(cx.tcx, "Shower");
        let parent = ty::TraitRef::new(cx.tcx, shower, types[types.len() - 3..].iter().copied());
        check(cx, &types, parent);
    });
}

/// Check whether a lookup on `owner` under `parent`, the types of an obligation as [`with_parent`]
/// takes them, is a blanket dead-end.
fn check_dead_end(owner: &str, parent: &str, expected: bool) {
    with_parent(&format!("{owner}, {parent}"), |cx, types, parent_ref| {
        assert_eq!(
            cx.is_blanket_dead_end(types[0], parent_ref),
            expected,
            "`{owner}` under `{parent}`"
        );
    });
}

// Property: a lookup is a blanket dead-end exactly when the obligation above it is on its owner and
//   the owner has an impl of the trait of its own, whatever arguments that impl takes.
#[test]
fn a_dead_end_is_a_provider_with_an_impl_of_its_own() {
    check_dead_end("ShowText", "ShowText, Other, u8", true);
    check_dead_end("ShowText", "ShowText, App, String", true);
    check_dead_end("Table", "Table, App, String", false);
    check_dead_end("ShowText", "Dispatch<ShowText>, App, String", false);
}

/// Check whether a lookup on `owner` under an obligation on `provider` is a dispatch lookup.
fn check_dispatch(owner: &str, provider: &str, expected: bool) {
    let types = format!("{owner}, {provider}, App, String");
    with_parent(&types, |cx, types, parent| {
        assert_eq!(
            cx.is_dispatch_lookup(types[0], parent),
            expected,
            "`{owner}` in `{provider}`"
        );
    });
}

// Property: a lookup is a dispatch lookup exactly when its owner is a proper part of the type that
//   the obligation above it is on, at any depth.
#[test]
fn a_dispatch_lookup_reads_a_table_inside_the_provider() {
    check_dispatch("Table", "Dispatch<Table>", true);
    check_dispatch("Table", "Dispatch<Vec<(u8, Table)>>", true);
    check_dispatch("Table", "Table", false);
    check_dispatch("Table", "Dispatch<Other>", false);
}

// Concern: the context and the value stand in the obligation too, beside the provider.
// Handled: only the type that the obligation is on is searched.
#[test]
fn an_argument_of_the_obligation_is_no_table_of_the_provider() {
    with_parent("App, Dispatch<Table>, App, String", |cx, types, parent| {
        assert!(!cx.is_dispatch_lookup(types[0], parent));
    });
}

/// Check the cause that the compiler's context finds for `parent`, as [`with_parent`] takes it.
fn check_other_arguments(parent: &str, expected: Option<ProviderForOtherArguments>) {
    with_parent(parent, |cx, _, parent_ref| {
        assert_eq!(
            with_forced_trimmed_paths!(cx.provider_for_other_arguments(parent_ref)),
            expected,
            "the cause for `{parent}`"
        );
    });
}

// Property: one argument that no impl accepts is named, with what each impl takes there. The
//   context, which every component has, has no parameter name.
#[test]
fn the_one_argument_without_an_impl_is_named() {
    let cause = |param: Option<&str>, provided: &[&str], required: &str| {
        Some(ProviderForOtherArguments {
            provider: "ShowText".to_owned(),
            provider_trait: "Shower".to_owned(),
            param: param.map(str::to_owned),
            provided: provided.iter().map(|&ty| ty.to_owned()).collect(),
            required: required.to_owned(),
        })
    };
    check_other_arguments(
        "ShowText, App, u8",
        cause(Some("Value"), &["String", "Vec<_>"], "u8"),
    );
    check_other_arguments("ShowText, Other, String", cause(None, &["App"], "Other"));
}

// Property: nothing is named when several arguments lack an impl, when none does, or when the
//   provider has no impl of the trait.
#[test]
fn no_argument_is_named_when_one_does_not_explain_it() {
    for parent in [
        "ShowText, Other, u8",
        "ShowText, App, Vec<u8>",
        "ShowAll, Other, u8",
        "Table, App, String",
    ] {
        check_other_arguments(parent, None);
    }
}

// Concern: an obligation of a generic item holds a type that is not known, so an impl that does not
//   match it may match the type that it stands for.
// Handled: an obligation with a type parameter gives no cause.
#[test]
fn an_unknown_argument_is_never_named() {
    let alias = "Subject<Unknown> = (ShowText, App, Unknown)";
    with_subject(SHOP, alias, |cx, tuple, _| {
        let shower = trait_named(cx.tcx, "Shower");
        let parent = ty::TraitRef::new(cx.tcx, shower, tuple.tuple_fields().iter());
        assert_eq!(cx.provider_for_other_arguments(parent), None);
    });
}
