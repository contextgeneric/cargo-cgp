//! The questions on the impls that CGP's macros write, answered by the compiler's context.

use cargo_cgp_facts::{CanFindContextParam as _, CanRecognizeMacroImpl as _};
use cargo_cgp_rustc_macro_impls::is_cgp_auto_dispatch_impl;
use rustc_span::def_id::DefId;

use crate::rustc_macro_impls::support::{ReaderCx, trait_named, with_subject};

/// Providers from each macro and by hand, a function, a module, and a composite builder.
const SHOP: &str = "#[cgp_component(Greeter)]\n\
                    pub trait CanGreet { fn greet(&self); }\n\
                    #[cgp_component(Pricer)]\n\
                    pub trait CanPrice { fn price(&self); }\n\
                    #[cgp_component(Mover)]\n\
                    pub trait CanMove { fn go(&self); }\n\
                    #[cgp_impl(new GreetHello)]\n\
                    impl Greeter { fn greet(&self) {} }\n\
                    #[cgp_impl(new PriceNamed)]\n\
                    impl<Named> Pricer for Named { fn price(&self) {} }\n\
                    #[cgp_new_provider]\n\
                    impl<Context> Mover<Context> for MoveByHand { fn go(_context: &Context) {} }\n\
                    #[cgp_fn]\n\
                    pub fn wave(&self) {}\n\
                    #[cgp_module]\n\
                    pub mod transfers { pub fn send(&self) {} }\n\
                    #[derive(CgpData)]\n\
                    pub struct Size { pub width: u8 }\n\
                    #[cgp_fn]\n\
                    #[builder(width => build_width)]\n\
                    pub fn default_width(&self) -> u8 { 1 }\n\
                    #[cgp_builder]\n\
                    #[use_builder(BuildWidth => Built)]\n\
                    pub fn build_size(self) -> Built { self.build_width() }\n\
                    pub trait Plain {}\n\
                    impl<Context> Plain for Context {}";

/// The one local impl of the trait named `trait_name` for the type named `self_name`, or for a type
/// parameter when `self_name` is empty.
fn impl_of(cx: ReaderCx<'_>, trait_name: &str, self_name: &str) -> DefId {
    let trait_did = trait_named(cx.tcx, trait_name);
    let mut found = cx.tcx.all_impls(trait_did).filter(|&impl_did| {
        let self_ty = cx.tcx.type_of(impl_did).skip_binder();
        let name = self_ty.ty_adt_def().map(|def| cx.tcx.item_name(def.did()));
        impl_did.is_local() && name.map_or(self_name.is_empty(), |name| name.as_str() == self_name)
    });
    let impl_did = found.next().expect("the source has the impl");
    assert_eq!(
        found.next(),
        None,
        "one impl of `{trait_name}` for `{self_name}`"
    );
    impl_did
}

// Property: exactly the impls of `#[cgp_impl]`, in both forms of its header, `#[cgp_fn]`, and
//   `#[cgp_module]` come from a definition. The impls that `#[cgp_component]` writes, an impl by
//   hand, and one of another crate do not.
#[test]
fn a_definitions_impl_is_told_from_another() {
    with_subject(SHOP, "Subject = u8", |cx, _, _| {
        for (trait_name, self_name, expected) in [
            ("Greeter", "GreetHello", true),
            ("Pricer", "PriceNamed", true),
            ("Wave", "", true),
            ("Transfers", "", true),
            ("Mover", "MoveByHand", false),
            ("IsProviderFor", "GreetHello", true),
            ("IsProviderFor", "MoveByHand", false),
            ("BuildSize", "", false),
            ("CanGreet", "", false),
            ("Plain", "", false),
        ] {
            let impl_did = impl_of(cx, trait_name, self_name);
            let found = cx.is_definition_impl(impl_did);
            assert_eq!(found, expected, "`{trait_name}` for `{self_name}`");
        }
        let foreign = cx.tcx.all_impls(trait_named(cx.tcx, "Clone")).next();
        assert!(!cx.is_definition_impl(foreign.expect("an impl of `Clone`")));
    });
}

// Property: the parameter is where the macro was called, in an impl whose definition names no
//   context, and another impl has none.
#[test]
fn the_context_parameter_is_at_the_macros_call() {
    with_subject(SHOP, "Subject = u8", |cx, _, _| {
        for (trait_name, self_name, expected) in [
            ("Greeter", "GreetHello", Some("#[cgp_impl(new GreetHello)]")),
            ("Wave", "", Some("#[cgp_fn]")),
            ("CanGreet", "", Some("#[cgp_component(Greeter)]")),
            ("Pricer", "PriceNamed", None),
            ("Mover", "MoveByHand", None),
            ("Plain", "", None),
        ] {
            let span = cx.context_param_span(impl_of(cx, trait_name, self_name));
            let source_map = cx.tcx.sess.source_map();
            let call = span.map(|span| {
                let call = source_map.span_to_snippet(span.source_callsite());
                call.expect("the source of the call")
            });
            assert_eq!(
                call.as_deref(),
                expected,
                "`{trait_name}` for `{self_name}`"
            );
        }
        let foreign = cx.tcx.all_impls(trait_named(cx.tcx, "Clone")).next();
        let found = cx.context_param_span(foreign.expect("an impl of `Clone`"));
        assert!(found.is_none());
    });
}

// Property: the impls that `#[cgp_auto_dispatch]` writes are told from every other impl of its
//   trait, under a renamed import too.
// Concern: the macro spans its blanket impl on the trait's name, which the program wrote, and a
//   macro of the program can write the trait.
// Handled: the type that the impl is for keeps the macro's place.
#[test]
fn a_dispatched_traits_impl_is_told_by_its_macro() {
    let items = "use cgp::prelude::cgp_auto_dispatch as dispatched;\n\
                 pub struct Own<T>(pub T);\n\
                 #[cgp_auto_dispatch]\n\
                 pub trait HasArea { fn area(&self) -> f64; }\n\
                 impl<T> HasArea for Own<T> where for<'a> T: __CgpDispatchWalk__HasArea__area<'a, u8>\n\
                 { fn area(&self) -> f64 { 0.0 } }\n\
                 #[dispatched]\n\
                 pub trait Marked { fn mark(&self) -> u8; }\n\
                 impl Marked for Own<u8> { fn mark(&self) -> u8 { 0 } }\n\
                 macro_rules! sized { () => {\n\
                     #[cgp_auto_dispatch] pub trait HasSize { fn size(&self) -> f64; }\n\
                     impl<T> HasSize for Own<T> { fn size(&self) -> f64 { 0.0 } }\n\
                 } }\n\
                 sized!();\n\
                 #[cgp_component(Encoder)]\n\
                 #[derive_dispatch]\n\
                 pub trait CanEncode<T> { fn encode(&self, #[dispatch] value: &T) -> String; }";
    with_subject(items, "Subject = u8", |cx, _, _| {
        for (trait_name, self_name, expected) in [
            ("HasArea", "", true),
            ("HasArea", "Own", false),
            ("Marked", "", true),
            ("Marked", "Own", false),
            ("HasSize", "", true),
            ("HasSize", "Own", false),
            ("__CgpDispatchWalk__HasArea__area", "Void", true),
            ("Encoder", "UseDispatch", false),
        ] {
            let found = is_cgp_auto_dispatch_impl(cx.tcx, impl_of(cx, trait_name, self_name));
            assert_eq!(found, expected, "`{trait_name}` for `{self_name}`");
        }
        let foreign = cx.tcx.all_impls(trait_named(cx.tcx, "Clone")).next();
        let foreign = foreign.expect("an impl of `Clone`");
        assert!(!is_cgp_auto_dispatch_impl(cx.tcx, foreign));
    });
}
