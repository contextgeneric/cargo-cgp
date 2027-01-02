//! Tests for the `Product!`/`Sum!` and `Struct!`/`Enum!` resugaring.
//!
//! Each transform reads plain text and gives `Some` when it changed it, so it is driven directly
//! over the case under test, with no diagnostic wrapper and no compiler.

use cargo_cgp_resugar_text::resugar_lists;

// Property: for all spines `Cons<A, ..., Nil>` of non-`Field` elements, `resugar_lists` gives
// `Product![A, ...]`.
#[test]
fn resugars_a_product_of_bare_types() {
    assert_eq!(
        resugar_lists("Cons<u64, Cons<String, Nil>>").as_deref(),
        Some("Product![u64, String]"),
    );
}

// Property: for all spines `Either<A, ..., Void>` of non-`Field` elements, `resugar_lists` gives
// `Sum![A, ...]`.
#[test]
fn resugars_a_sum_of_bare_types() {
    assert_eq!(
        resugar_lists("Either<u64, Either<f64, Void>>").as_deref(),
        Some("Sum![u64, f64]"),
    );
}

// Property: for all products whose elements are all `Field`s with writable names, `resugar_lists`
// gives `Struct! { name: Type, ... }`.
#[test]
fn resugars_a_product_of_fields_to_a_struct() {
    assert_eq!(
        resugar_lists(
            "Cons<Field<Symbol!(\"width\"), f64>, Cons<Field<Symbol!(\"height\"), f64>, Nil>>"
        )
        .as_deref(),
        Some("Struct! { width: f64, height: f64 }"),
    );
}

// Property: for all sums whose elements are all `Field`s with writable names, `resugar_lists` gives
// `Enum! { Name(Type), ... }`.
#[test]
fn resugars_a_sum_of_fields_to_an_enum() {
    assert_eq!(
        resugar_lists(
            "Either<Field<Symbol!(\"Rect\"), u64>, Either<Field<Symbol!(\"Circle\"), f64>, Void>>"
        )
        .as_deref(),
        Some("Enum! { Rect(u64), Circle(f64) }"),
    );
}

// Property: for all products of `Index` fields in order, `resugar_lists` gives
// `Struct!(A, B, ...)`.
#[test]
fn resugars_a_product_of_index_fields_to_a_tuple_struct() {
    assert_eq!(
        resugar_lists("Cons<Field<Index<0>, u64>, Cons<Field<Index<1>, String>, Nil>>").as_deref(),
        Some("Struct!(u64, String)"),
    );
    assert_eq!(
        resugar_lists("Cons<Field<Index<0>, u64>, Nil>").as_deref(),
        Some("Struct!(u64)"),
    );
}

// Property: a product whose shape has no exact `Struct!` spelling keeps the plain list form.
#[test]
fn an_index_field_out_of_place_stays_a_plain_product() {
    // The positions of `Struct!` count from 0.
    assert_eq!(
        resugar_lists("Cons<Field<Index<1>, u64>, Nil>").as_deref(),
        Some("Product![Field<Index<1>, u64>]"),
    );
}

// Property: a product with a field name no body can write keeps the plain list form.
#[test]
fn a_field_name_that_is_not_an_identifier_stays_a_plain_product() {
    assert_eq!(
        resugar_lists("Cons<Field<Symbol!(\"foo bar\"), u8>, Nil>").as_deref(),
        Some("Product![Field<Symbol!(\"foo bar\"), u8>]"),
    );
}

// Property: a field name that is a keyword appears in `Struct!` in its raw spelling.
#[test]
fn a_keyword_field_name_is_written_raw() {
    assert_eq!(
        resugar_lists("Cons<Field<Symbol!(\"type\"), u8>, Nil>").as_deref(),
        Some("Struct! { r#type: u8 }"),
    );
}

// Property: for all named variants, `Enum!` writes each payload in the shortest spelling of the
// same type.
#[test]
fn each_variant_takes_its_shortest_spelling() {
    assert_eq!(
        resugar_lists(
            "Either<Field<Symbol!(\"Empty\"), Nil>, \
             Either<Field<Symbol!(\"Pair\"), Cons<Field<Index<0>, u8>, Cons<Field<Index<1>, u16>, Nil>>>, \
             Either<Field<Symbol!(\"Rect\"), Cons<Field<Symbol!(\"width\"), f64>, Nil>>, \
             Either<Field<Symbol!(\"One\"), Cons<Field<Index<0>, u8>, Nil>>, Void>>>>"
        )
        .as_deref(),
        Some("Enum! { Empty, Pair(u8, u16), Rect { width: f64 }, One(Struct!(u8)) }"),
    );
}

// Property: a sum tagged by position keeps the plain list form, since a variant cannot be named by
// a position.
#[test]
fn a_sum_tagged_by_position_stays_a_plain_sum() {
    assert_eq!(
        resugar_lists("Either<Field<Index<0>, u8>, Void>").as_deref(),
        Some("Sum![Field<Index<0>, u8>]"),
    );
}

// Property: a list with any element that is not a `Field` keeps the plain list form.
#[test]
fn a_mixed_list_stays_a_plain_product() {
    // Not every element is a `Field`, so the list keeps its `Product!` form rather than `Struct!`.
    assert_eq!(
        resugar_lists("Cons<u64, Cons<Field<Symbol!(\"x\"), u8>, Nil>>").as_deref(),
        Some("Product![u64, Field<Symbol!(\"x\"), u8>]"),
    );
}

// Property: for all spines, each element is resugared recursively, so a nested spine resugars in
// turn.
#[test]
fn resugars_a_nested_list() {
    assert_eq!(
        resugar_lists("Cons<Either<u8, Void>, Nil>").as_deref(),
        Some("Product![Sum![u8]]"),
    );
}

// Property: for all text holding a spine, only the spine changes.
#[test]
fn resugars_a_spine_embedded_in_a_message() {
    assert_eq!(
        resugar_lists("required for `Cons<u64, Nil>` to implement `Foo`").as_deref(),
        Some("required for `Product![u64]` to implement `Foo`"),
    );
}

// Property: for all spines not closing on their exact terminator, `resugar_lists` gives `None`.
#[test]
fn declines_a_spine_that_does_not_terminate() {
    // The tail is not the exact `Nil`/`Void` terminator, so the structural match fails and the
    // text is left alone rather than mis-rewritten.
    assert_eq!(resugar_lists("Cons<u64, RestOfList>"), None);
    assert_eq!(resugar_lists("Either<u64, Either<f64, Nil>>"), None);
}

// Property: a cell name that only ends a longer identifier is not a spine cell.
#[test]
fn does_not_match_cons_inside_path_cons() {
    // `PathCons` ends in `Cons`, but its `Cons<` is not a standalone cell, so a `PathCons` spine is
    // left for the path resugaring rather than being read as a `Product!`.
    assert_eq!(resugar_lists("PathCons<Foo, Nil>"), None);
}

// Property: a cell name that only ends a longer identifier is not a spine cell, for a sum as for a
// product.
#[test]
fn does_not_match_either_inside_a_longer_name() {
    assert_eq!(resugar_lists("MyEither<u8, Void>"), None);
}

// Property: for all text, each spine resugars where it stands, whichever kind comes first.
#[test]
fn resugars_products_and_sums_in_any_order() {
    assert_eq!(
        resugar_lists("Either<u8, Void>, Cons<u16, Nil>, Either<u32, Void>").as_deref(),
        Some("Sum![u8], Product![u16], Sum![u32]"),
    );
}

// Property: a spine that declines stays as written, and the text after it is still read.
#[test]
fn a_declined_spine_stays_before_one_that_resugars() {
    assert_eq!(
        resugar_lists("Cons<u8, Rest>, Either<u8, Rest>, Cons<u8, Nil>").as_deref(),
        Some("Cons<u8, Rest>, Either<u8, Rest>, Product![u8]"),
    );
}

// Property: a tail that holds more than its own cell does not continue the spine, so the outer cell
// stays and only the spine inside it resugars.
#[test]
fn a_tail_with_text_after_its_cell_does_not_continue_a_spine() {
    assert_eq!(
        resugar_lists("Cons<u8, Cons<u16, Nil>::Assoc>").as_deref(),
        Some("Cons<u8, Product![u16]::Assoc>"),
    );
}

// Property: an element that holds more than a `Field` cell, or whose position is not a number, is
// not a field, so the list keeps its plain form.
#[test]
fn an_element_that_is_no_bare_field_stays_a_plain_product() {
    assert_eq!(
        resugar_lists("Cons<Field<Symbol!(\"a\"), u8>::Assoc, Nil>").as_deref(),
        Some("Product![Field<Symbol!(\"a\"), u8>::Assoc]"),
    );
    assert_eq!(
        resugar_lists("Cons<Field<Index<N>, u8>, Cons<Field<Index<1>, u8>, Nil>>").as_deref(),
        Some("Product![Field<Index<N>, u8>, Field<Index<1>, u8>]"),
    );
}

// Property: a list resugars whatever function types it holds, in each place of the spine.
#[test]
fn resugars_a_list_of_function_types() {
    assert_eq!(
        resugar_lists("Cons<fn(u8) -> u8, Cons<String, Cons<fn() -> Vec<u8>, Nil>>>").as_deref(),
        Some("Product![fn(u8) -> u8, String, fn() -> Vec<u8>]"),
    );
    assert_eq!(
        resugar_lists("Cons<Field<Symbol!(\"run\"), fn(u8) -> u8>, Nil>").as_deref(),
        Some("Struct! { run: fn(u8) -> u8 }"),
    );
}
