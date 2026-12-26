//! The questions on an orphan-rule error, answered by the compiler's context.
//!
//! The compiler rejects these programs, so their compilation stops after name resolution.

use cargo_cgp_rustc_handle::byte_range;
use cargo_cgp_rustc_impls::local_trait_impls;
use cargo_cgp_rustc_testing::{definition_of, place_of, with_resolved_tcx};
use cargo_cgp_wiring_conflicts::{
    CanListOrphanCandidates as _, CanReadOrphanTrigger as _, CanRecognizeCgpMacroSpan as _,
    OrphanTrigger,
};
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_wiring_conflicts::support::ReaderCx;

/// Resolve the names of `items` and run `check` with the compiler's context and the whole source.
fn with_program(items: &str, check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, &str) + Send) {
    let source = format!(
        "use cgp::prelude::*;
        use cgp::core::component::{{DefaultImpls1, DefaultNamespace, DelegateComponent}};
        use cgp::core::error::{{ErrorRaiser, ErrorRaiserComponent}};
        pub struct Own;
        pub struct Any;
        {items}"
    );
    with_resolved_tcx(&source, |tcx| check(ReaderCx { tcx }, &source));
}

// Property: exactly the impls of another crate's namespace for a key that this crate does not
//   define are listed, with their trait and their place, in the order of the source. A type of this
//   crate counts as its own behind a reference and inside a `Box`, and not inside a `Vec` or behind
//   an associated type. One among the arguments of the namespace takes the impl off the list,
//   wherever it stands.
// Concern: a decision takes the first of the impls at a caret, so another order could name another.
// Handled: the impls are listed as the crate's items are.
#[test]
fn a_registration_of_a_foreign_key_is_listed() {
    let items = "
        pub trait OwnNamespace<Table> { type Delegate; }
        impl<T> DefaultNamespace<T> for Vec<Own> { type Delegate = Any; }
        impl<T> DefaultNamespace<T> for Own { type Delegate = Any; }
        impl<T> DefaultNamespace<T> for &'static Own { type Delegate = Any; }
        impl<T> DefaultImpls1<ErrorRaiserComponent, T> for u8 { type Delegate = Any; }
        impl<T> DefaultImpls1<Own, T> for u16 { type Delegate = Any; }
        impl<T> DefaultImpls1<T, Own> for i16 { type Delegate = Any; }
        impl<T> DefaultImpls1<Box<Own>, T> for i32 { type Delegate = Any; }
        impl<T> OwnNamespace<T> for u32 { type Delegate = Any; }
        impl DelegateComponent<u8> for Vec<u8> { type Delegate = Any; }
        impl Clone for Vec<Own> { fn clone(&self) -> Self { Vec::new() } }
        impl<T> DefaultNamespace<u8> for T { type Delegate = Any; }
        impl<T> DefaultNamespace<T> for Box<Own> { type Delegate = Any; }
        pub trait HasOut { type Out; }
        impl HasOut for u8 { type Out = Any; }
        impl<T> DefaultNamespace<T> for <u8 as HasOut>::Out { type Delegate = Any; }
        impl DefaultNamespace<u8> for ErrorRaiserComponent { type Delegate = Any; }";
    with_program(items, |cx, source| {
        let found: Vec<_> = cx
            .orphan_candidates()
            .into_iter()
            .map(|found| {
                let key = with_forced_trimmed_paths!(found.key.to_string());
                (
                    cx.tcx.item_name(found.trait_did).to_string(),
                    key,
                    found.range,
                )
            })
            .collect();
        let expected = [
            (
                "DefaultNamespace",
                "Vec<Own>",
                "impl<T> DefaultNamespace<T> for Vec<Own>",
            ),
            (
                "DefaultImpls1",
                "u8",
                "impl<T> DefaultImpls1<ErrorRaiserComponent, T> for u8",
            ),
            (
                "DefaultNamespace",
                "<u8 as HasOut>::Out",
                "impl<T> DefaultNamespace<T> for <u8 as HasOut>::Out",
            ),
            (
                "DefaultNamespace",
                "ErrorRaiserComponent",
                "impl DefaultNamespace<u8> for ErrorRaiserComponent",
            ),
        ];
        let expected = expected.map(|(namespace, key, header)| {
            let range = byte_range(place_of(cx.tcx, source, header));
            (namespace.to_owned(), key.to_owned(), range)
        });
        assert_eq!(found, expected);
    });
}

// Property: the construct is told by the parameter that it generates for the table, and an impl by
//   hand reads as a registration, also with a parameter of its own.
#[test]
fn a_registration_tells_its_construct() {
    for (items, expected) in [
        (
            "cgp_namespace! { DefaultNamespace { ErrorRaiserComponent => @shop } }",
            OrphanTrigger::Reopen,
        ),
        (
            "#[cgp_impl(new RaisePlain)]
            #[default_impl(String in DefaultImpls1<ErrorRaiserComponent>)]
            #[use_type(HasErrorType.Error)]
            impl ErrorRaiser<String> { fn raise_error(error: String) -> Error { panic!() } }",
            OrphanTrigger::Register,
        ),
        (
            "impl<Table> DefaultNamespace<Table> for ErrorRaiserComponent { type Delegate = Any; }",
            OrphanTrigger::Register,
        ),
        (
            "impl DefaultNamespace<u8> for ErrorRaiserComponent { type Delegate = Any; }",
            OrphanTrigger::Register,
        ),
    ] {
        with_program(items, |cx, _| {
            let candidates = cx.orphan_candidates();
            let [found] = &candidates[..] else {
                panic!("one impl is a registration: {candidates:?}");
            };
            assert_eq!(cx.orphan_trigger(found.impl_did), expected, "`{items}`");
        });
    }
}

// Property: a place comes from a macro of CGP's when the macro's own name starts with `cgp_`,
//   whatever the program calls it. What the program writes, by hand or by a macro of such a name,
//   does not, and neither does the code of another macro of CGP's.
#[test]
fn a_macro_of_cgp_is_known_by_its_definition() {
    let items = "
        use cgp::prelude::cgp_component as piece;
        #[cgp_component(Greeter)] pub trait CanGreet { fn greet(&self); }
        #[piece(Waver)] pub trait CanWave { fn wave(&self); }
        macro_rules! cgp_own { ($name:ident) => { impl Clone for $name { fn clone(&self) -> Self { $name } } } }
        cgp_own!(Own);
        impl Clone for Any { fn clone(&self) -> Self { Any } }
        delegate_components! { Own { GreeterComponent: Any } }";
    with_program(items, |cx, _| {
        let from_cgp = |name: &str| {
            let trait_did = definition_of(cx.tcx, name);
            let mut impls = local_trait_impls(cx.tcx).map(|local| local.to_def_id());
            // The blanket impls that `#[cgp_component]` writes are for its own parameters.
            let made =
                impls.find(|&found| cx.tcx.impl_trait_ref(found).skip_binder().def_id == trait_did);
            cx.is_from_cgp_macro(cx.tcx.def_span(made.expect("the trait has an impl")))
        };
        assert!(from_cgp("CanGreet"));
        assert!(from_cgp("CanWave"), "under another name");
        let mut by_others = 0;
        for local in local_trait_impls(cx.tcx) {
            let of = cx.tcx.impl_trait_ref(local).skip_binder();
            if ["Clone", "DelegateComponent"].contains(&cx.tcx.item_name(of.def_id).as_str()) {
                by_others += 1;
                assert!(!cx.is_from_cgp_macro(cx.tcx.def_span(local)), "`{of}`");
            }
        }
        assert_eq!(by_others, 3);
    });
}
