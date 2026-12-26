//! What the decision on an unmet lookup asks, answered by the compiler's context over impls that
//! the compiler collected.

use cargo_cgp_providers::{
    CanFindOtherArguments as _, CanNameTrait as _, CanReadUnmetLookup as _,
    CanRecognizeBlanketDeadEnd as _, CanRecognizeDispatchLookup as _, ProviderForOtherArguments,
    UnmetLookup,
};
use cargo_cgp_rustc_handle::RustcFactTypes;
use cargo_cgp_rustc_testing::bound_on;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, Ty};

use crate::rustc_providers::support::{ReaderCx, trait_named, with_subject};

/// A component with a parameter, and its providers: `ShowText` has two impls, both for `App`,
/// `ShowEach` one for each context with another value, `ShowList` and `Dispatch` one for `App`,
/// `ShowAll` one for every context and value, and `Table` none. `ShowOwn` has one for the value
/// that `App` names, `ShowBeside` for any type beside the one that it names, and `ShowOfContext`
/// for the one that its context names. `Plain` is an ordinary trait.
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
                    #[cgp_impl(new ShowEach)]\n\
                    impl Shower<String> for App { fn show(&self, _value: String) {} }\n\
                    #[cgp_impl(ShowEach)]\n\
                    impl Shower<u8> for Other { fn show(&self, _value: u8) {} }\n\
                    #[cgp_impl(new ShowList)]\n\
                    impl Shower<Product![String, u8]> for App {\n\
                        fn show(&self, _value: Product![String, u8]) {}\n\
                    }\n\
                    #[cgp_impl(Dispatch<T>)]\n\
                    impl<T> Shower<String> for App { fn show(&self, _value: String) {} }\n\
                    pub trait HasValue { type Value; }\n\
                    impl HasValue for App { type Value = String; }\n\
                    #[cgp_impl(new ShowOwn)]\n\
                    impl Shower<<App as HasValue>::Value> for App {\n\
                        fn show(&self, _value: <App as HasValue>::Value) {}\n\
                    }\n\
                    #[cgp_impl(new ShowBeside)]\n\
                    impl<T: HasValue> Shower<(T, T::Value)> for App {\n\
                        fn show(&self, _value: (T, T::Value)) {}\n\
                    }\n\
                    #[cgp_impl(new ShowOfContext)]\n\
                    impl<C: HasValue> Shower<(u8, C::Value)> for C {\n\
                        fn show(&self, _value: (u8, C::Value)) {}\n\
                    }\n\
                    pub trait Plain<Value> {}\n\
                    impl Plain<u8> for Table {}\n\
                    #[cgp_impl(new ShowAll)]\n\
                    impl<Value> Shower<Value> { fn show(&self, _value: Value) {} }";

/// Run `check` with the types that `types` lists, as a source writes them, and with the obligation
/// `provider: Shower<context, value>` of the last three.
fn with_parent(
    types: &str,
    check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, &[Ty<'tcx>], ty::TraitRef<'tcx>) + Send,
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

// Concern: the owner of a lookup comes with its lifetimes erased, and the obligation above it may
//   keep its own.
// Handled: both questions erase the obligation's before they compare.
#[test]
fn a_lifetime_of_the_obligation_does_not_hide_the_owner() {
    let owner = "Dispatch<&'static u8>";
    with_parent(
        &format!("{owner}, {owner}, App, u8"),
        |cx, types, parent| {
            let erased = cx.tcx.erase_and_anonymize_regions(types[0]);
            assert_ne!(erased, types[0], "the obligation keeps a lifetime");
            assert!(cx.is_blanket_dead_end(erased, parent));
        },
    );
    let types = format!("{owner}, Dispatch<{owner}>, App, u8");
    with_parent(&types, |cx, types, parent| {
        let erased = cx.tcx.erase_and_anonymize_regions(types[0]);
        assert!(cx.is_dispatch_lookup(erased, parent));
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

// Property: a type-level list in the cause reads as the macro that writes it.
#[test]
fn a_list_reads_as_its_macro() {
    let cause = ProviderForOtherArguments {
        provider: "ShowList".to_owned(),
        provider_trait: "Shower".to_owned(),
        param: Some("Value".to_owned()),
        provided: vec!["Product![String, u8]".to_owned()],
        required: "Product![u8]".to_owned(),
    };
    check_other_arguments("ShowList, App, Product![u8]", Some(cause));
}

// Property: nothing is named when several arguments lack an impl, when none does, also where no one
//   impl accepts them all, or when the provider has no impl of the trait.
#[test]
fn no_argument_is_named_when_one_does_not_explain_it() {
    for parent in [
        "ShowText, Other, u8",
        "ShowText, App, Vec<u8>",
        "ShowAll, Other, u8",
        "ShowEach, Other, String",
        "Table, App, String",
    ] {
        check_other_arguments(parent, None);
    }
}

/// The cause that `provider` takes the value `provided` alone, where `required` is asked for.
fn for_value(provider: &str, provided: &str, required: &str) -> ProviderForOtherArguments {
    ProviderForOtherArguments {
        provider: provider.to_owned(),
        provider_trait: "Shower".to_owned(),
        param: Some("Value".to_owned()),
        provided: vec![provided.to_owned()],
        required: required.to_owned(),
    }
}

// Property: an associated type in an impl counts, and reads, as the type that it stands for.
#[test]
fn an_associated_type_in_an_impl_is_the_type_it_stands_for() {
    let cause = for_value("ShowOwn", "String", "u8");
    check_other_arguments("ShowOwn, App, u8", Some(cause));
    let of_context = ProviderForOtherArguments {
        param: None,
        provided: vec!["App".to_owned()],
        ..for_value("ShowOwn", "", "Other")
    };
    check_other_arguments("ShowOwn, Other, String", Some(of_context));
    check_other_arguments("ShowOwn, Other, u8", None);
}

// Property: an associated type of a parameter counts as the type that it stands for where the
//   argument itself settles the parameter, and accepts any type otherwise. The rest of the argument
//   is judged in both cases, and the argument reads as the impl writes it.
#[test]
fn an_associated_type_of_a_parameter_needs_the_parameter() {
    check_other_arguments("ShowBeside, App, (App, String)", None);
    let beside = for_value("ShowBeside", "(_, <_ as HasValue>::Value)", "(App, u8)");
    check_other_arguments("ShowBeside, App, (App, u8)", Some(beside));
    check_other_arguments("ShowOfContext, App, (u8, u16)", None);
    let written = "(u8, <_ as HasValue>::Value)";
    let of_context = for_value("ShowOfContext", written, "(u16, String)");
    check_other_arguments("ShowOfContext, App, (u16, String)", Some(of_context));
}

// Property: an obligation on an ordinary trait gives no cause, although its type has an impl for
//   another argument.
#[test]
fn an_ordinary_trait_gives_no_cause() {
    with_subject(SHOP, "Subject = (Table, String)", |cx, tuple, _| {
        let plain = trait_named(cx.tcx, "Plain");
        let parent = ty::TraitRef::new(cx.tcx, plain, tuple.tuple_fields().iter());
        assert_eq!(cx.provider_for_other_arguments(parent), None);
    });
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

// Property: a bound on CGP's `DelegateComponent` gives the table without its lifetimes, the key,
//   and what the failure is about. A bound on another trait gives nothing.
#[test]
fn a_bound_on_a_table_is_a_look_up() {
    let items = "pub struct Lent<'a>(pub &'a str);\npub struct App;\npub trait Plain<Key> {}";
    let alias = "Subject = (Lent<'static>, u8, App)";
    with_subject(items, alias, |cx, tuple, _| {
        let [table, key, context] = tuple.tuple_fields()[..] else {
            panic!("the alias has three types");
        };
        let bound = bound_on(cx.tcx, "DelegateComponent", [table, key]);
        let plain = bound_on(cx.tcx, "Plain", [table, key]);
        let expected = UnmetLookup::<RustcFactTypes<'_>> {
            lookup_trait: bound.def_id,
            owner: cx.tcx.erase_and_anonymize_regions(table),
            key,
            context,
            parent: Some(plain),
        };
        assert_ne!(expected.owner, table, "the table has a lifetime");
        assert_eq!(cx.unmet_lookup(bound, context, Some(plain)), Some(expected));
        assert_eq!(cx.unmet_lookup(plain, context, None), None);
        assert_eq!(cx.trait_name(plain), "Plain");
    });
}
