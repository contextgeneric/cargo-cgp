//! Tests for the shared `Struct!`/`Enum!` spelling rules.
//!
//! The text post-processing and the renderer of the compiler's types both call these functions, so
//! each rule is pinned once here, over names and already-rendered values, with no compiler
//! involved.

use cargo_cgp_shape::{
    ShapeTag, render_enum_shape, render_struct_shape, render_variant, shape_name,
};

fn name(value: &str) -> ShapeTag {
    ShapeTag::Name(value.to_owned())
}

fn fields(entries: &[(ShapeTag, &str)]) -> Vec<(ShapeTag, String)> {
    entries
        .iter()
        .map(|(tag, value)| (tag.clone(), (*value).to_owned()))
        .collect()
}

// Property: for all names that are identifiers and not keywords, `shape_name` returns them
//   unchanged.
#[test]
fn an_identifier_is_written_as_is() {
    assert_eq!(shape_name("width").as_deref(), Some("width"));
    assert_eq!(shape_name("_private").as_deref(), Some("_private"));
    assert_eq!(shape_name("Circle").as_deref(), Some("Circle"));
    assert_eq!(shape_name("größe").as_deref(), Some("größe"));
}

// Property: for all keywords a raw identifier can write, `shape_name` returns them with `r#`
//   (`shape_name`'s doc).
#[test]
fn a_keyword_is_written_raw() {
    assert_eq!(shape_name("type").as_deref(), Some("r#type"));
    assert_eq!(shape_name("match").as_deref(), Some("r#match"));
    assert_eq!(shape_name("gen").as_deref(), Some("r#gen"));
}

// Property: for all names that are no identifier, or keywords even a raw identifier cannot write,
//   `shape_name` returns `None`.
#[test]
fn a_name_no_body_can_write_has_no_spelling() {
    for unwritable in [
        "", "foo bar", "0", "1st", "a-b", "_", "self", "Self", "super", "crate",
    ] {
        assert_eq!(shape_name(unwritable), None, "{unwritable:?}");
    }
}

// Property: a product whose tags are all writable names renders as `Struct! { a: A }`
//   (`render_struct_shape`'s doc).
#[test]
fn named_cells_render_as_a_named_struct() {
    assert_eq!(
        render_struct_shape(&fields(&[(name("width"), "f64"), (name("type"), "u8")])).as_deref(),
        Some("Struct! { width: f64, r#type: u8 }"),
    );
}

// Property: a product of one or more cells tagged `Index<0>`, `Index<1>`, and on in order renders
//   as `Struct!(A, B)` (`render_struct_shape`'s doc).
#[test]
fn index_cells_in_order_render_as_a_tuple_struct() {
    assert_eq!(
        render_struct_shape(&fields(&[(ShapeTag::Index(0), "u64")])).as_deref(),
        Some("Struct!(u64)"),
    );
    assert_eq!(
        render_struct_shape(&fields(&[
            (ShapeTag::Index(0), "u64"),
            (ShapeTag::Index(1), "String"),
        ]))
        .as_deref(),
        Some("Struct!(u64, String)"),
    );
}

// Property: a product with a gap or reorder in its positions, mixed tags, an unwritable name, or no
//   cells has no `Struct!` spelling (`render_struct_shape`'s doc).
#[test]
fn a_product_with_no_struct_spelling_declines() {
    // Positions must count up from 0 with no gap.
    assert_eq!(
        render_struct_shape(&fields(&[(ShapeTag::Index(1), "u8")])),
        None
    );
    assert_eq!(
        render_struct_shape(&fields(&[
            (ShapeTag::Index(1), "u8"),
            (ShapeTag::Index(0), "u8")
        ])),
        None,
    );
    assert_eq!(
        render_struct_shape(&fields(&[
            (ShapeTag::Index(0), "u8"),
            (ShapeTag::Index(2), "u8")
        ])),
        None,
    );
    // A body cannot mix the named and positional forms.
    assert_eq!(
        render_struct_shape(&fields(&[(name("a"), "u8"), (ShapeTag::Index(1), "u8")])),
        None,
    );
    // A name that is not an identifier cannot be written.
    assert_eq!(
        render_struct_shape(&fields(&[(name("foo bar"), "u8")])),
        None
    );
    assert_eq!(render_struct_shape(&[]), None);
}

// Property: a variant renders as a unit for a `Nil` payload, with its own braces or parentheses for
//   a `Struct!` payload, and as `V(T)` otherwise (`render_variant`'s doc).
#[test]
fn a_variant_takes_the_shortest_spelling_of_its_payload() {
    assert_eq!(render_variant("Empty", None), "Empty");
    assert_eq!(render_variant("Circle", Some("f64")), "Circle(f64)");
    assert_eq!(
        render_variant("Rect", Some("Struct! { width: f64, height: f64 }")),
        "Rect { width: f64, height: f64 }",
    );
    assert_eq!(
        render_variant("Pair", Some("Struct!(u8, u16)")),
        "Pair(u8, u16)"
    );
    // A payload whose list has no `Struct!` spelling stays the single positional field.
    assert_eq!(
        render_variant("Late", Some("Product![Field<Index<1>, u8>]")),
        "Late(Product![Field<Index<1>, u8>])",
    );
}

// Property: for all types `T`, a payload `Struct!(T)` renders as `V(Struct!(T))`, while one of
//   several types lends the variant its parentheses (`render_variant`'s doc).
// Concern: a comma or a bracket inside `T` could make it read as several types.
// Handled: only a comma outside every bracket and string literal separates two types, and the arrow
//   of a function type closes no bracket.
#[test]
fn a_payload_of_one_unnamed_field_keeps_its_shape() {
    for one in [
        "u8",
        "Pair<u8, u16>",
        "(u8, u16)",
        "[Pair<u8, u16>; 2]",
        "fn(u8, u16) -> u8",
        "Box<dyn Fn(u8) -> Pair<u8, u16>>",
        "Struct! { a: u8, b: u16 }",
        "Struct!(u8, u16)",
        "Symbol!(\"a, b\")",
    ] {
        let payload = format!("Struct!({one})");
        assert_eq!(
            render_variant("V", Some(&payload)),
            format!("V(Struct!({one}))")
        );
        for several in [format!("{one}, u8"), format!("u8, {one}")] {
            let payload = format!("Struct!({several})");
            assert_eq!(render_variant("V", Some(&payload)), format!("V({several})"));
        }
    }
}

// Property: a payload whose `Struct!` call is not the whole text stays the single positional field
//   (`render_variant`'s doc and its call reader's).
#[test]
fn a_variant_payload_that_only_starts_with_a_shape_stays_positional() {
    // The shape is not the whole payload, so its braces are not the variant's own.
    assert_eq!(
        render_variant("V", Some("Struct!(u8, u16)::Assoc")),
        "V(Struct!(u8, u16)::Assoc)",
    );
    assert_eq!(
        render_variant("V", Some("Struct! { a: u8 } }{ b: u8 }")),
        "V(Struct! { a: u8 } }{ b: u8 })",
    );
}

// Property: a sum whose tags are all writable names renders as `Enum!`, each variant in its
//   shortest spelling (`render_enum_shape`'s doc).
#[test]
fn named_variants_render_as_an_enum() {
    assert_eq!(
        render_enum_shape(&[
            (name("Empty"), None),
            (name("Circle"), Some("f64".to_owned())),
            (name("Rect"), Some("Struct! { width: f64 }".to_owned())),
            (name("match"), Some("Struct!(u8, u16)".to_owned())),
        ])
        .as_deref(),
        Some("Enum! { Empty, Circle(f64), Rect { width: f64 }, r#match(u8, u16) }"),
    );
}

// Property: a sum with a position tag, an unwritable name, or no variants has no `Enum!` spelling
//   (`render_enum_shape`'s doc).
#[test]
fn a_sum_with_no_enum_spelling_declines() {
    assert_eq!(
        render_enum_shape(&[(ShapeTag::Index(0), Some("u8".to_owned()))]),
        None
    );
    assert_eq!(render_enum_shape(&[(name("not a name"), None)]), None);
    assert_eq!(render_enum_shape(&[]), None);
}

// Property: for all payloads, a delimiter inside a string literal is not one of the `Struct!`
//   call's own, whether the literal holds an escaped quote or does not close.
#[test]
fn a_delimiter_inside_a_literal_does_not_close_the_shape() {
    assert_eq!(
        render_variant("V", Some(r#"Struct!(Symbol!("\")"), u8)"#)),
        r#"V(Symbol!("\")"), u8)"#
    );
    // The `(` is inside the literal, so the call's own `)` still balances the body.
    assert_eq!(
        render_variant("V", Some(r#"Struct!(u8, "a(b)"#)),
        r#"V(u8, "a(b)"#
    );
}
