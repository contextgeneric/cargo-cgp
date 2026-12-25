//! The place that an obligation is about, read by the compiler's context.

use cargo_cgp_providers::CanReadProviderSlot as _;
use rustc_middle::ty::{self, Ty};

use crate::rustc_providers::support::{trait_named, with_subject};

/// A component with a lifetime, whose obligation holds the lifetime ahead of the context.
const SHOP: &str = "#[cgp_component(Shower)]\n\
                    pub trait CanShow<'a, Value> { fn show(&self, value: &'a Value); }\n\
                    pub trait HasValue { type Value; }\n\
                    pub struct App;\n\
                    pub struct Show;\n\
                    impl HasValue for App { type Value = String; }";

/// Check whether the obligation that `Show` provides `Shower` for `App` and `value`, a type as a
/// source writes it, is one whose types are all known.
fn check_known(params: &str, value: &str, known: bool) {
    let alias = format!("Subject{params} = (Show, App, {value})");
    with_subject(SHOP, &alias, |cx, tuple, _| {
        let tcx = cx.tcx;
        let types: Vec<Ty<'_>> = tuple.tuple_fields().iter().collect();
        let trait_did = trait_named(tcx, "Shower");
        let args: [ty::GenericArg<'_>; 4] = [
            types[0].into(),
            tcx.lifetimes.re_static.into(),
            types[1].into(),
            types[2].into(),
        ];
        let slot = cx.provider_slot(ty::TraitRef::new_from_args(
            tcx,
            trait_did,
            tcx.mk_args(&args),
        ));
        assert_eq!(slot.is_some(), known, "`{value}` is known");
        if let Some(slot) = slot {
            assert_eq!(slot.provider_trait, trait_did);
            assert_eq!(slot.provider, types[0]);
            assert_eq!(slot.context, Some(types[1]), "the lifetime is no context");
            let value = slot.obligation.args.type_at(3);
            assert_eq!(value, tcx.erase_and_anonymize_regions(types[2]));
        }
    });
}

// Property: a place is read when every type is known, with the context past the component's
//   lifetime, and with the lifetimes of its types erased.
#[test]
fn a_known_obligation_is_a_place() {
    check_known("", "String", true);
    check_known("", "&'static u8", true);
}

// Property: a parameter is not known, and neither is an associated type that the program settles,
//   at any depth.
#[test]
fn a_parameter_or_an_associated_type_is_not_known() {
    check_known("<Unknown>", "Unknown", false);
    check_known("", "<App as HasValue>::Value", false);
    check_known("", "Vec<(u8, <App as HasValue>::Value)>", false);
}
