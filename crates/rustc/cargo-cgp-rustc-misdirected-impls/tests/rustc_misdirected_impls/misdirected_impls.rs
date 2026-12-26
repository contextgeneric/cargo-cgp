//! `CanReadMisdirectedImpl` on the compiler's context, over impls that the compiler collected.

use cargo_cgp_providers::CanFindMisdirectedImpl as _;
use cargo_cgp_rustc_handle::byte_range;
use cargo_cgp_rustc_impls::local_trait_impls;
use cargo_cgp_rustc_testing::{bound_on, definition_of, trait_named, with_resolved_tcx};
use cargo_cgp_walk::CanReadMisdirectedImpl as _;
use rustc_middle::ty::TypeVisitableExt as _;
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_misdirected_impls::support::{ReaderCx, clause, with_subject};

/// `ShowPlain` names the consumer trait in its impl, as `#[cgp_impl]` writes such a header. So do
/// `ShowTwice`, by two impls, and `ShowOwn`, beside an impl of the provider trait. `ShowPart` and
/// `ShowAll` have parameters of their own, of which `U` stands in the trait alone, and `ShowByHand`
/// calls its context by another name. `ShowUnit` bounds an associated type. The impl of `ShowOne`
/// is for one of its instances, and another instance has an impl of the provider trait.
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
    impl<__Context__, U: IsPriced> CanShow<(__Context__, U)> for ShowPart\n\
    where __Context__: IsPriced { fn show(&self) {} }\n\
    pub struct ShowAll<'a, T, const N: usize>(pub &'a [T; N]);\n\
    impl<'a, __Context__, T, U, const N: usize> CanShow<(__Context__, U)> for ShowAll<'a, T, N>\n\
    where T: IsPriced, [T; N]: IsSold<'a>, (T, U): IsPriced, __Context__: HasUnit<Unit = T> {\n\
        fn show(&self) {}\n\
    }\n\
    pub struct ShowUnit;\n\
    impl<__Context__: HasUnit> CanShow<(u8, __Context__)> for ShowUnit\n\
    where __Context__::Unit: IsPriced { fn show(&self) {} }\n\
    pub struct ShowByHand;\n\
    impl<C> CanShow<(u8, C)> for ShowByHand { fn show(&self) {} }\n\
    pub struct ShowOne<T>(pub T);\n\
    impl<__Context__> CanShow<(u8, __Context__)> for ShowOne<u16> { fn show(&self) {} }\n\
    #[cgp_impl(ShowOne<u32>)]\n\
    impl Shower<u8> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowOwn)]\n\
    impl Shower<u8> { fn show(&self) {} }\n\
    impl<__Context__> CanShow<(u8, __Context__)> for ShowOwn { fn show(&self) {} }";

// Property: the impl of a provider that names the consumer trait gives its bounds for the context,
//   without their lifetimes, and the associated type that is another one. It does only for a
//   provider trait on a provider that serves another type, and that has exactly one such impl, for
//   its own arguments, and none of the provider trait. The provider's type gives the parameters of
//   the impl, and a bound on any other one is left out. An associated type in a bound reads as the
//   type that it stands for.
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
    let of_unit = ["App: Sized", "App: HasUnit", "u16: IsPriced"];
    let part = ["App: Sized", "App: IsPriced"];
    let all = [
        "App: HasUnit",
        "u8: Sized",
        "u8: IsPriced",
        "[u8; 3]: IsSold<'_>",
        "App: Sized",
    ];
    let all_u16 = [
        "App: HasUnit",
        "u16: Sized",
        "u16: IsPriced",
        "[u16; 3]: IsSold<'_>",
        "App: Sized",
    ];
    for (name, types, bounds, unit) in [
        ("Shower", "ShowPlain, App, u8", Some(&plain[..]), Some("u8")),
        ("Shower", "ShowRight, App, u8", Some(&right[..]), None),
        ("CanShow", "ShowPlain, u8", None, None),
        ("Shower", "ShowPlain, ShowPlain, u8", None, None),
        ("Shower", "ShowTwice, App, u8", None, None),
        ("Shower", "ShowPart, App, u8", Some(&part[..]), None),
        (
            "Shower",
            "ShowAll<'static, u8, 3>, App, u8",
            Some(&all[..]),
            Some("u8"),
        ),
        (
            "Shower",
            "ShowAll<'static, u16, 3>, App, u8",
            Some(&all_u16[..]),
            None,
        ),
        ("Shower", "ShowUnit, App, u8", Some(&of_unit[..]), None),
        ("Shower", "ShowByHand, App, u8", None, None),
        ("Shower", "ShowOwn, App, u8", None, None),
        ("Shower", "ShowOne<u16>, App, u8", Some(&one[..]), None),
        ("Shower", "ShowOne<u8>, App, u8", None, None),
        ("Shower", "ShowOne<u32>, App, u8", None, None),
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

// Property: the impl for a provider is the first with the consumer trait of the wanted component in
//   its header that is for the provider's own type, whatever other parameters it has. There is none
//   for another instance of the type, for a trait of no provider, and for an impl by hand.
#[test]
fn the_impl_with_a_wrong_header_is_found_for_its_own_instances() {
    let items = "\
        #[cgp_component(Shower)]\n\
        pub trait CanShow<T> { fn show(&self); }\n\
        #[cgp_component(Greeter)]\n\
        pub trait CanGreet<T> { fn greet(&self); }\n\
        pub struct App;\n\
        pub struct ShowOne<T>(pub T);\n\
        impl<__Context__> CanGreet<(__Context__,)> for ShowOne<u16> { fn greet(&self) {} }\n\
        impl<__Context__> CanShow<(__Context__,)> for ShowOne<u8> { fn show(&self) {} }\n\
        impl<__Context__> CanShow<(__Context__,)> for ShowOne<u16> { fn show(&self) {} }\n\
        impl<__Context__> CanShow<[__Context__; 1]> for ShowOne<u16> { fn show(&self) {} }\n\
        pub struct ShowAll<'a, T, U, const N: usize>(pub &'a T, pub U);\n\
        impl<'a, __Context__, T, const N: usize> CanShow<(__Context__,)>\n\
        for ShowAll<'a, T, T, N> { fn show(&self) {} }\n\
        pub struct ShowByHand;\n\
        impl<C> CanShow<(C,)> for ShowByHand { fn show(&self) {} }";
    for (name, types, position) in [
        ("Shower", "ShowOne<u8>, App, u8", Some(1)),
        ("Shower", "ShowOne<u16>, App, u8", Some(2)),
        ("Greeter", "ShowOne<u16>, App, u8", Some(0)),
        ("Shower", "ShowOne<u32>, App, u8", None),
        ("Greeter", "ShowOne<u8>, App, u8", None),
        ("CanShow", "ShowOne<u8>, u8", None),
        ("Shower", "ShowAll<'static, u8, u8, 3>, App, u8", Some(4)),
        ("Shower", "ShowAll<'static, u8, u16, 3>, App, u8", None),
        ("Shower", "ShowByHand, App, u8", None),
        ("Shower", "App, App, u8", None),
    ] {
        with_subject(items, &format!("Subject = ({types},)"), |cx, tuple, _| {
            // The impls of the program's own providers, without those that the macros write for
            // CGP's.
            let impls: Vec<_> = local_trait_impls(cx.tcx)
                .filter(|&local| {
                    let own = cx.tcx.type_of(local).skip_binder().ty_adt_def();
                    let is_consumer = |name: &str| {
                        let header = cx.tcx.impl_trait_ref(local).skip_binder();
                        header.def_id == trait_named(cx.tcx, name)
                    };
                    own.is_some_and(|def| def.did().is_local())
                        && (is_consumer("CanShow") || is_consumer("CanGreet"))
                })
                .map(|local| byte_range(cx.tcx.hir_expect_item(local).span))
                .collect();
            let parent = bound_on(cx.tcx, name, tuple.tuple_fields().iter());
            let found = cx.misdirected_impl(parent);
            let expected = position.map(|position: usize| impls[position]);
            assert_eq!(found, expected, "`{name}` of `{types}`");
        });
    }
}

// Property: an impl with a wrong header explains a failure only for the arguments that its header
//   can take. One that the header plainly writes as another type rules the impl out, for the search
//   and for the needs alike.
// Concern: a check for `u16` fails with the right header too when the impl is for `u8`, and nothing
//   else would say so.
// Handled: a type that the source leaves open, such as a parameter, an associated type, an array,
//   or a constant beside a parameter, never rules the impl out.
#[test]
fn an_impl_is_ruled_out_by_an_argument_that_its_header_writes_otherwise() {
    for (written, asked, is_found) in [
        ("u8", "u8", true),
        ("u8", "u16", false),
        ("str", "&'static str", false),
        ("u8", "Tag<u8>", false),
        ("Tag<u8>", "Tag<u8>", true),
        ("Tag<u8>", "Tag<u16>", false),
        ("Tag<u8>", "Other<u8>", false),
        ("Tag<u8>", "u8", false),
        ("tags::Tag<Tag<u8>>", "Tag<Tag<u16>>", false),
        ("Tag<T>", "Tag<Tag<u16>>", true),
        ("T", "u16", true),
        ("&'a u8", "&'static u8", true),
        ("&'a u8", "&'static mut u8", false),
        ("&'a u8", "&'static u16", false),
        ("&'a u8", "u8", false),
        ("(u8, T)", "(u8, u16)", true),
        ("(u8, T)", "(u16, u8)", false),
        ("(u8, T)", "(u8, u16, u32)", false),
        ("()", "()", true),
        ("Number", "u32", true),
        ("Number", "u16", false),
        ("Unit", "u16", true),
        ("Same<u8>", "Tag<u8>", true),
        ("Same<u8>", "Tag<u16>", false),
        ("Same<T>", "Tag<u16>", true),
        ("<App as HasUnit>::Unit", "u16", true),
        ("Symbol!(\"name\")", "Symbol!(\"name\")", true),
        ("Symbol!(\"name\")", "Symbol!(\"nama\")", false),
        ("(T, Symbol!(\"name\"))", "(u8, Symbol!(\"nama\"))", false),
        ("Many<u8, 1>", "Many<u8, 1>", true),
        ("Many<u8, 1>", "Many<u8, 2>", false),
        ("Many<u8, N>", "Many<u8, 2>", true),
        ("Many<T, 1>", "Many<u8, 2>", true),
        ("Many<T, 1>", "Tag<u8>", false),
        ("Box<dyn Send>", "Box<dyn Sync>", true),
        ("[u8; 2]", "[u16; 2]", true),
        ("u8", "[u8; 2]", false),
        ("(T, u8)", "(u8, [u8; 2])", false),
    ] {
        let source = format!(
            "use cgp::prelude::*;
            pub mod tags {{ pub struct Tag<T: ?Sized>(pub core::marker::PhantomData<T>); }}
            pub use tags::Tag;
            pub struct Other<T>(pub T);
            pub type Number = u32;
            pub type Unit = <App as HasUnit>::Unit;
            pub type Same<T> = Tag<T>;
            pub struct Many<T, const N: usize>(pub T);
            pub trait HasUnit {{ type Unit; }}
            pub struct App;
            impl HasUnit for App {{ type Unit = u8; }}
            #[cgp_component(Shower)]
            pub trait CanShow<T: ?Sized> {{ fn show(&self); }}
            pub struct ShowOne;
            impl<'a, __Context__, T, const N: usize> CanShow<__Context__, {written}> for ShowOne {{
                fn show(&self) {{}}
            }}
            pub type Subject = (ShowOne, App, {asked});"
        );
        with_resolved_tcx(&source, |tcx| {
            let subject = tcx.type_of(definition_of(tcx, "Subject"));
            let types = subject.instantiate_identity().skip_norm_wip();
            let cx = ReaderCx { tcx };
            let parent = bound_on(tcx, "Shower", types.tuple_fields().iter());
            let found = cx.misdirected_impl(parent).is_some();
            assert_eq!(found, is_found, "the impl for `{written}`, on `{asked}`");
            let needs = cx.misdirected_obligations(clause(cx, "Shower", types.tuple_fields()));
            assert_eq!(needs.is_some(), is_found, "for `{written}`, on `{asked}`");
        });
    }
}
