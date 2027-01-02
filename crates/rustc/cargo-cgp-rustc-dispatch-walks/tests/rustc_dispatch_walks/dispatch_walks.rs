//! The questions on a dispatch walk, answered by the compiler's context.

use cargo_cgp_facts::{CanReadDispatchStep as _, CanReadDispatchWalk as _};
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_dispatch_walks::support::{trait_named, with_subject};

// Property: the walk of each method leads to that method, from both macros, and another trait to
//   none, one that only takes the name of a walk included.
#[test]
fn a_walk_leads_to_its_method() {
    let items = "#[cgp_auto_dispatch]\n\
                 pub trait HasShape { fn area(&self) -> f64; fn scale(&mut self, by: f64); }\n\
                 #[cgp_component(Encoder)]\n\
                 #[derive_dispatch]\n\
                 pub trait CanEncode<T> { fn encode(&self, #[dispatch] value: &T) -> String; }\n\
                 pub trait __CgpDispatchWalk__Fake__area {}";
    with_subject(items, "Subject = u8", |cx, _, _| {
        for (name, expected) in [
            ("__CgpDispatchWalk__HasShape__area", Some("area")),
            ("__CgpDispatchWalk__HasShape__scale", Some("scale")),
            ("__CgpDispatchWalk__Encoder__encode", Some("encode")),
            ("__CgpDispatchWalk__Fake__area", None),
            ("HasShape", None),
            ("CanEncode", None),
        ] {
            let method = cx.dispatch_walk_method(trait_named(cx.tcx, name));
            assert_eq!(method.as_deref(), expected, "the method of `{name}`");
        }
    });
}

// Property: the step is the first of the variants that are left, with its payload, and a type that
//   lists none has no step.
#[test]
fn a_step_tries_the_first_variant_that_is_left() {
    for (ty, expected) in [
        ("Enum! { Text(String), Code(u8) }", Some(("Text", "String"))),
        ("Enum! { Code(u8) }", Some(("Code", "u8"))),
        ("Enum! { Unit }", Some(("Unit", "Nil"))),
        ("Enum! {}", None),
        ("Struct! { text: String }", None),
        ("Sum![String, u8]", None),
        ("String", None),
    ] {
        with_subject("", &format!("Subject = {ty}"), |cx, subject, _| {
            let step = cx.dispatch_step_payload(subject);
            let step = step.map(|(variant, payload)| {
                (variant, with_forced_trimmed_paths!(payload.to_string()))
            });
            let expected = expected.map(|(name, ty)| (name.to_owned(), ty.to_owned()));
            assert_eq!(step, expected, "the step of `{ty}`");
        });
    }
}
