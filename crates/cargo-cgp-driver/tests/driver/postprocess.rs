//! Tests for the context over which the driver post-processes a diagnostic.

use cargo_cgp_driver::emitter_context::MessageCx;
use cargo_cgp_postprocess::PostprocessText as _;
use cargo_cgp_strip_paths::AmbiguousNames;
use cargo_cgp_text_pass::Origin;

// Property: the driver's context runs every pass, each on the form that an earlier one leaves: the
// symbols before the path, the list, and the missing field that hold one, and the path before the
// list in its segment.
// Relies on: the property of `EachPass`, and what each pass makes of a text, by its crate's tests.
#[test]
fn the_drivers_context_lists_every_pass_in_order() {
    let cx = MessageCx {
        origin: Origin::Untransformed,
        has_field_impls: true,
        ambiguous: &AmbiguousNames::new([], []),
    };
    let symbol = "Symbol<1, Chars<'x', Nil>>";
    for (raw, readable) in [
        (symbol.to_owned(), r#"Symbol!("x")"#),
        (
            format!("PathCons<{symbol}, PathCons<GreeterComponent, Nil>>"),
            "Path!(@x.GreeterComponent)",
        ),
        (
            format!("Cons<Field<{symbol}, u64>, Nil>"),
            "Struct! { x: u64 }",
        ),
        (
            format!("the trait `HasField<{symbol}>` is not implemented for `App`"),
            "missing field `x` on `App`",
        ),
        (
            "PathCons<GreeterComponent, PathCons<Cons<a::Item, Nil>, Nil>>".to_owned(),
            "Path!(@GreeterComponent.Product![a::Item])",
        ),
    ] {
        assert_eq!(
            cx.postprocess_text(&raw).as_deref(),
            Some(readable),
            "{raw}"
        );
    }
}
