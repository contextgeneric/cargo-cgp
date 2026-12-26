//! The comparison of a bound's text with that of an impl, over what the compiler itself writes.
//!
//! The comparison decides which errors are dropped as the consequence of another one, and its own
//! tests are over text written by hand. Here the compiler writes both texts, and the impl that it
//! selects for a bound is the one that the bound has to be an instance of.

use cargo_cgp_rustc_testing::{definition_of, trait_named, with_tcx};
use cargo_cgp_trait_misuse::is_instance_of_bound;
use rustc_hir::def::DefKind;
use rustc_middle::traits::ImplSource;
use rustc_middle::ty::{Predicate, TyCtxt, TypingEnv, Upcast as _};
use rustc_span::def_id::DefId;

/// A form of type that an impl of a provider can have in its header. Each form gets a module with
/// a provider `P`, an impl for `P<own>` and one for `P<near>`, and a bound for each of the two.
struct Form {
    /// What the two impls differ in.
    name: &'static str,
    /// The parameters of both impls beside the context, each with a comma after it.
    params: &'static str,
    /// The type of the first impl, and an instance of it.
    own: [&'static str; 2],
    /// The type of the second impl, which differs in this form alone, and an instance of it.
    near: [&'static str; 2],
}

const fn form(
    name: &'static str,
    params: &'static str,
    own: [&'static str; 2],
    near: [&'static str; 2],
) -> Form {
    Form {
        name,
        params,
        own,
        near,
    }
}

/// The items that the types of the forms name.
const ITEMS: &str = "use core::marker::PhantomData;
    use cgp::core::component::IsProviderFor;
    use cgp::prelude::*;
    pub struct App;
    pub struct Key;
    pub struct Via<T = u8, U = u8>(PhantomData<(T, U)>);
    pub struct View<'a, T>(PhantomData<&'a T>);
    pub struct Grid<const N: usize>;
    pub struct Letter<const C: char>;
    pub struct Offset<const N: i8>;
    pub trait Shape {}
    pub trait Solid {}
    pub trait Holds<T> {}
    pub mod left { pub struct Same; pub struct Pair<T>(pub T); }
    pub mod right { pub struct Same; pub struct Pair<T>(pub T); }
";

/// The forms whose instances the comparison recognizes.
const COMPARED: &[Form] = &[
    form("a default", "", ["Via", "Via"], ["Via<u16>", "Via<u16>"]),
    form(
        "a default behind a parameter",
        "T, ",
        ["Via<T>", "Via"],
        ["Via<T, u16>", "Via<u8, u16>"],
    ),
    form(
        "a type with a lifetime",
        "'a, ",
        ["View<'a, u8>", "View<'x, u8>"],
        ["View<'a, u16>", "View<'static, u16>"],
    ),
    form(
        "the kind of a reference",
        "'a, T, ",
        ["&'a T", "&'static u8"],
        ["&'a mut T", "&'x mut u8"],
    ),
    form(
        "a constant",
        "",
        ["Grid<3>", "Grid<3>"],
        ["Grid<4>", "Grid<4>"],
    ),
    form(
        "a constant parameter",
        "const N: usize, ",
        ["(Grid<N>, u8)", "(Grid<7>, u8)"],
        ["(Grid<N>, u16)", "(Grid<7>, u16)"],
    ),
    form(
        "a character",
        "",
        ["Letter<'a'>", "Letter<'a'>"],
        ["Letter<'b'>", "Letter<'b'>"],
    ),
    form(
        "a sign",
        "",
        ["Offset<1>", "Offset<1>"],
        ["Offset<-1>", "Offset<-1>"],
    ),
    form(
        "a symbol",
        "T, ",
        [r#"(Symbol!("ab"), T)"#, r#"(Symbol!("ab"), u8)"#],
        [r#"(Symbol!("ac"), T)"#, r#"(Symbol!("ac"), u8)"#],
    ),
    form(
        "a symbol with the text's own brackets",
        "",
        [r#"Symbol!("<,")"#, r#"Symbol!("<,")"#],
        [r#"Symbol!("<)")"#, r#"Symbol!("<)")"#],
    ),
    form(
        "an item of a tuple",
        "T, ",
        ["(T, u8)", "((u8, u8), u8)"],
        ["(T, u16)", "(u8, u16)"],
    ),
    form(
        "the length of a tuple",
        "T, ",
        ["(T, u8)", "(u8, u8)"],
        ["(T, u8, u8)", "(u8, u8, u8)"],
    ),
    form("a tuple of one", "", ["(u8,)", "(u8,)"], ["u8", "u8"]),
    form(
        "the trait of an object",
        "",
        ["dyn Shape", "dyn Shape"],
        ["dyn Solid", "dyn Solid"],
    ),
    form(
        "a marker beside the trait of an object",
        "",
        ["Box<dyn Shape>", "Box<dyn Shape>"],
        ["Box<dyn Shape + Send>", "Box<dyn Shape + Send>"],
    ),
    form(
        "an argument of an object's trait",
        "",
        ["dyn Holds<u8>", "dyn Holds<u8>"],
        ["dyn Holds<u16>", "dyn Holds<u16>"],
    ),
    form(
        "the argument of a function",
        "",
        ["fn(u8) -> u8", "fn(u8) -> u8"],
        ["fn(u16) -> u8", "fn(u16) -> u8"],
    ),
    form(
        "the result of a function",
        "",
        ["fn(&u8) -> Vec<u8>", "fn(&u8) -> Vec<u8>"],
        ["fn(&u8)", "fn(&u8)"],
    ),
    form(
        "the kind of a function",
        "",
        ["fn(u8)", "fn(u8)"],
        ["unsafe fn(u8)", "unsafe fn(u8)"],
    ),
    form(
        "the item of an array",
        "",
        ["[u8; 2]", "[u8; 2]"],
        ["[u16; 2]", "[u16; 2]"],
    ),
    form(
        "the length of an array",
        "",
        ["[u8; 2]", "[u8; 2]"],
        ["[u8; 3]", "[u8; 3]"],
    ),
    form("a slice", "", ["[u8]", "[u8]"], ["[u16]", "[u16]"]),
    form(
        "the kind of a pointer",
        "",
        ["*const u8", "*const u8"],
        ["*mut u8", "*mut u8"],
    ),
    form(
        "the module of a type",
        "",
        ["left::Same", "left::Same"],
        ["right::Same", "right::Same"],
    ),
    form(
        "the module of a type with a parameter",
        "T, ",
        ["left::Pair<T>", "left::Pair<u8>"],
        ["right::Pair<T>", "right::Pair<u8>"],
    ),
];

/// The forms that the comparison does not look into, each with a parameter or a lifetime there.
const DECLINED: &[Form] = &[
    form(
        "a parameter in an array",
        "T, ",
        ["[T; 2]", "[u8; 2]"],
        ["[T; 3]", "[u8; 3]"],
    ),
    form(
        "a parameter as the length of an array",
        "const N: usize, ",
        ["[u8; N]", "[u8; 5]"],
        ["[u16; N]", "[u16; 5]"],
    ),
    form(
        "a parameter in a slice",
        "T, ",
        ["([u8; 1], [T])", "([u8; 1], [u8])"],
        ["([u8; 2], [T])", "([u8; 2], [u8])"],
    ),
    form(
        "a parameter behind a pointer",
        "T, ",
        ["*const T", "*const u8"],
        ["*mut T", "*mut u8"],
    ),
    form(
        "a parameter of an object's trait",
        "T, ",
        ["dyn Holds<T>", "dyn Holds<u8>"],
        ["dyn Fn(T)", "dyn Fn(u8)"],
    ),
    form(
        "a parameter in a function",
        "T, ",
        ["fn(T) -> u8", "fn(u8) -> u8"],
        ["fn(T) -> u16", "fn(u8) -> u16"],
    ),
    form(
        "a lifetime of an object",
        "'a, ",
        ["&'a (dyn Shape + 'a)", "&'x (dyn Shape + 'x)"],
        ["&'a (dyn Solid + 'a)", "&'x (dyn Solid + 'x)"],
    ),
];

/// A program with the module of each of `forms`, as `form0`, `form1`, and so on.
fn program(forms: &[Form]) -> String {
    let modules = forms.iter().enumerate().map(|(index, form)| {
        let Form {
            params, own, near, ..
        } = form;
        format!(
            "pub mod form{index} {{
                use super::*;
                pub struct P<T: ?Sized>(PhantomData<T>);
                impl<{params}C> IsProviderFor<Key, C> for P<{}> {{}}
                impl<{params}C> IsProviderFor<Key, C> for P<{}> {{}}
                pub fn own<'x>() where P<{}>: IsProviderFor<Key, App> {{}}
                pub fn near<'x>() where P<{}>: IsProviderFor<Key, App> {{}}
            }}\n",
            own[0], near[0], own[1], near[1],
        )
    });
    ITEMS.to_owned() + &modules.collect::<String>()
}

/// An impl of `IsProviderFor`, as the decision on a misused trait keeps it.
struct WrittenImpl {
    did: DefId,
    /// What it implements, as the compiler writes it.
    bound: String,
    /// The names of its parameters.
    params: Vec<String>,
}

/// Each impl of `marker` in the program.
fn written_impls(tcx: TyCtxt<'_>, marker: DefId) -> Vec<WrittenImpl> {
    let impls = tcx.all_impls(marker).filter(|did| did.is_local());
    impls
        .map(|did| {
            let implemented = tcx.impl_trait_ref(did).instantiate_identity();
            let bound: Predicate<'_> = implemented.skip_norm_wip().upcast(tcx);
            let params = &tcx.generics_of(did).own_params;
            WrittenImpl {
                did,
                bound: bound.to_string(),
                params: params.iter().map(|param| param.name.to_string()).collect(),
            }
        })
        .collect()
}

/// The one bound on `marker` of the function at `path`, as the compiler writes it, and the impl
/// that it selects for the bound.
fn bound_of(tcx: TyCtxt<'_>, marker: DefId, path: &str) -> (String, DefId) {
    let function = definition_of(tcx, path);
    assert_eq!(tcx.def_kind(function), DefKind::Fn);
    let clauses = tcx.clauses_of(function).clauses.iter();
    let mut bounds = clauses
        .filter_map(|(clause, _)| clause.as_trait_clause())
        .filter(|bound| bound.def_id() == marker);
    let bound = bounds.next().expect("the function has the bound");
    assert!(bounds.next().is_none(), "`{path}` has one bound");
    let required = tcx.erase_and_anonymize_regions(bound.skip_binder().trait_ref);
    let env = TypingEnv::fully_monomorphized();
    match tcx.codegen_select_candidate(env.as_query_input(required)) {
        Ok(ImplSource::UserDefined(selected)) => (bound.to_string(), selected.impl_def_id),
        other => panic!("`{bound}` has the impl {other:?}"),
    }
}

/// Run `check` for each bound of each of `forms`, with the name of the form, the bound's text, the
/// impl that the compiler selects for it, and the impls that the comparison finds for it among all
/// of the program's.
fn check_forms(forms: &[Form], check: impl Fn(&str, &str, &str, &[&str]) + Sync) {
    with_tcx(&program(forms), |tcx| {
        let marker = trait_named(tcx, "IsProviderFor");
        let impls = written_impls(tcx, marker);
        assert_eq!(impls.len(), 2 * forms.len(), "two impls for each form");
        for (index, form) in forms.iter().enumerate() {
            let bounds = ["own", "near"]
                .map(|function| bound_of(tcx, marker, &format!("form{index}::{function}")));
            assert_ne!(
                bounds[0].1, bounds[1].1,
                "{}: the two bounds have an impl each",
                form.name
            );
            for (bound, selected) in &bounds {
                let of_did = impls.iter().find(|written| written.did == *selected);
                let found: Vec<&str> = impls
                    .iter()
                    .filter(|written| is_instance_of_bound(bound, &written.bound, &written.params))
                    .map(|written| written.bound.as_str())
                    .collect();
                let selected = &of_did.expect("the impl is the program's").bound;
                check(form.name, bound, selected, &found);
            }
        }
    });
}

// Property: for all forms here, and both bounds of each, the bound is an instance of the impl that
//   the compiler selects for it, and of no other impl of the program.
// Concern: an error is dropped when its bound is an instance of an impl that another error is
//   about. A form of text that the comparison misreads would drop an error that nothing explains.
// Handled: the two impls of a form differ in that form alone, so a misread form finds both.
// Reaches: each bound holds, or the program would not compile. In an error, the compiler also
//   shortens the path of a name that is unique, on both sides alike.
#[test]
fn a_bound_is_an_instance_of_the_impl_that_the_compiler_selects() {
    check_forms(COMPARED, |form, bound, selected, found| {
        assert_eq!(found, [selected], "{form}: `{bound}`");
    });
}

// Property: for all forms here, a bound is an instance of no impl, not even of its own.
// Concern: the comparison does not look into these forms, as its contract says.
// Handled: it finds no impl there, so an error stays that another one may explain, and none is
//   lost.
#[test]
fn a_form_that_is_not_looked_into_has_no_instance() {
    check_forms(DECLINED, |form, bound, selected, found| {
        assert_eq!(found, [""; 0], "{form}: `{bound}` of `{selected}`");
    });
}
