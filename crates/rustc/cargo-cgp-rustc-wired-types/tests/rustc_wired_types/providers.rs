//! The telling of a provider from a context.

use cargo_cgp_rustc_wired_types::is_provider_struct;

use crate::rustc_wired_types::support::with_subject;

// Property: exactly a type with an impl of a provider trait in the program is a provider, whatever
//   its arguments are. A context with wiring is none, although it provides the component through
//   the impl for a parameter, and neither is a type with an impl of the trait for callers.
#[test]
fn a_provider_has_an_impl_of_a_provider_trait() {
    let items = "#[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }\n\
                 #[cgp_impl(new GreetHello)]\n\
                 impl Greeter { fn greet(&self) {} }\n\
                 pub struct GreetAs<T>(pub T);\n\
                 #[cgp_impl(GreetAs<u8>)]\n\
                 impl Greeter { fn greet(&self) {} }\n\
                 pub struct App;\n\
                 delegate_components! { App { GreeterComponent: GreetHello } }\n\
                 pub struct ByHand;\n\
                 impl CanGreet for ByHand { fn greet(&self) {} }";
    for (ty, expected) in [
        ("GreetHello", true),
        ("GreetAs<u8>", true),
        ("GreetAs<String>", true),
        ("App", false),
        ("ByHand", false),
        ("&'static GreetHello", false),
        ("u8", false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            assert_eq!(is_provider_struct(cx.tcx, subject), expected, "`{ty}`");
        });
    }
}
