//! `CanReadMisdirectedImpl` on the compiler's context, over impls that the compiler collected.

use cargo_cgp_rustc_testing::definition_of;
use cargo_cgp_walk::CanReadMisdirectedImpl as _;
use rustc_middle::ty::TypeVisitableExt as _;
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_misdirected_impls::support::{clause, with_subject};

/// `ShowPlain` names the consumer trait in its impl, as `#[cgp_impl]` writes such a header. So do
/// `ShowTwice`, by two impls, and `ShowOwn`, beside an impl of the provider trait. `ShowPart` takes
/// a type of its own, and `ShowByHand` calls its context by another name. The impl of `ShowOne` is
/// for one of its instances.
const MISDIRECTED: &str = "\
    #[cgp_component(Shower)]\n\
    pub trait CanShow<T> { fn show(&self); }\n\
    pub trait IsPriced {}\n\
    pub trait IsSold<'a> {}\n\
    pub trait HasUnit { type Unit; }\n\
    pub struct App;\n\
    impl HasUnit for App { type Unit = u16; }\n\
    pub struct ShowPlain;\n\
    impl<'a, __Context__> CanShow<(&'a (), __Context__)> for ShowPlain\n\
    where __Context__: IsPriced + IsSold<'a> + HasUnit<Unit = u8> { fn show(&self) {} }\n\
    pub struct ShowRight;\n\
    impl<__Context__> CanShow<(u8, __Context__)> for ShowRight\n\
    where __Context__: HasUnit<Unit = u16> { fn show(&self) {} }\n\
    pub struct ShowTwice;\n\
    impl<__Context__> CanShow<(__Context__,)> for ShowTwice { fn show(&self) {} }\n\
    impl<__Context__> CanShow<[__Context__; 1]> for ShowTwice { fn show(&self) {} }\n\
    pub struct ShowPart;\n\
    impl<__Context__, T> CanShow<(__Context__, T)> for ShowPart { fn show(&self) {} }\n\
    pub struct ShowByHand;\n\
    impl<C> CanShow<(u8, C)> for ShowByHand { fn show(&self) {} }\n\
    pub struct ShowOne<T>(pub T);\n\
    impl<__Context__> CanShow<(u8, __Context__)> for ShowOne<u16> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowOwn)]\n\
    impl Shower<u8> { fn show(&self) {} }\n\
    impl<__Context__> CanShow<(u8, __Context__)> for ShowOwn { fn show(&self) {} }";

// Property: the impl of a provider that names the consumer trait gives its bounds for the context,
//   without their lifetimes, and the associated type that is another one. It does only for a
//   provider trait on a provider that serves another type, and that has exactly one such impl, for
//   its own arguments, and none of the provider trait.
#[test]
fn a_misdirected_impl_says_what_its_provider_needs() {
    let plain = [
        "App: HasUnit",
        "App: IsPriced",
        "App: IsSold<'_>",
        "App: Sized",
    ];
    let right = ["App: HasUnit", "App: Sized"];
    let one = ["App: Sized"];
    for (name, types, bounds, unit) in [
        ("Shower", "ShowPlain, App, u8", Some(&plain[..]), Some("u8")),
        ("Shower", "ShowRight, App, u8", Some(&right[..]), None),
        ("CanShow", "ShowPlain, u8", None, None),
        ("Shower", "ShowPlain, ShowPlain, u8", None, None),
        ("Shower", "ShowTwice, App, u8", None, None),
        ("Shower", "ShowPart, App, u8", None, None),
        ("Shower", "ShowByHand, App, u8", None, None),
        ("Shower", "ShowOwn, App, u8", None, None),
        ("Shower", "ShowOne<u16>, App, u8", Some(&one[..]), None),
        ("Shower", "ShowOne<u8>, App, u8", None, None),
        ("Shower", "App, App, u8", None, None),
        ("Shower", "Vec<u8>, App, u8", None, None),
    ] {
        with_subject(
            MISDIRECTED,
            &format!("Subject = ({types},)"),
            |cx, tuple, _| {
                let node = clause(cx, name, tuple.tuple_fields());
                let found = cx.misdirected_obligations(node).map(|found| {
                    let print = |bound| with_forced_trimmed_paths!(format!("{bound}"));
                    found.into_iter().map(print).collect::<Vec<_>>()
                });
                let bounds = bounds.map(|bounds| bounds.iter().map(|b| b.to_string()).collect());
                assert_eq!(found, bounds, "`{name}` of `{types}`");
                let found = cx.misdirected_mismatch(node);
                let found = found.map(|found| found.expected.to_string());
                assert_eq!(found.as_deref(), unit, "`{name}` of `{types}`");
            },
        );
    }
}

// Property: a provider that is asked to serve a context over every lifetime needs what it needs for
//   the same context with one lifetime, and no lifetime of the `for<'b>` stands in the answers.
// Concern: the compiler panics when the solver is asked about a type with such a lifetime.
// Handled: the lifetime is erased before the context goes into the impl's bounds.
#[test]
fn a_context_over_every_lifetime_reads_as_one_of_its_instances() {
    let items = format!(
        "{MISDIRECTED}\n\
         pub struct Lent<'a>(pub &'a str);\n\
         impl<'a> HasUnit for Lent<'a> {{ type Unit = u16; }}\n\
         pub fn over_every<P>() where P: for<'b> Shower<Lent<'b>, u8> {{}}"
    );
    with_subject(
        &items,
        "Subject = (ShowPlain, Lent<'static>, u8)",
        |cx, tuple, _| {
            let types = tuple.tuple_fields();
            let of_one = clause(cx, "Shower", types);
            let args = cx.tcx.mk_args(&[types[0].into()]);
            let of_every = cx
                .tcx
                .clauses_of(definition_of(cx.tcx, "over_every"))
                .instantiate(cx.tcx, args)
                .into_iter()
                .filter_map(|(bound, _)| bound.skip_norm_wip().as_trait_clause())
                .find(|bound| bound.def_id() == of_one.def_id())
                .expect("the function's bound");
            assert!(of_every.skip_binder().trait_ref.has_escaping_bound_vars());

            let bounds = cx.misdirected_obligations(of_every);
            assert!(bounds.is_some());
            assert_eq!(bounds, cx.misdirected_obligations(of_one));
            let mismatch = cx.misdirected_mismatch(of_every);
            assert!(mismatch.is_some());
            assert_eq!(mismatch, cx.misdirected_mismatch(of_one));
        },
    );
}
