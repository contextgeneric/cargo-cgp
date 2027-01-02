//! The syntax-tree resugaring (this crate) and the diagnostic text resugaring
//! (`cargo-cgp-postprocess`) agree on every construct both can show; see
//! `cgp-knowledge-base/cargo-cgp/implementation/resugaring.md`.

use cargo_cgp_expand::{ExpandOptions, resugar_expanded_source};
use cargo_cgp_postprocess::{HasAmbiguousNames, PostprocessText as _};
use cargo_cgp_resugar_text::{ResugarLists, ResugarPath, ResugarSymbol};
use cargo_cgp_strip_paths::AmbiguousNames;
use cargo_cgp_text_pass::{EachPass, Origin, TextPassComponent};
use cgp::prelude::*;

/// The context of a message that the tool left alone, over the passes that resugar.
#[derive(HasField)]
struct ResugarCx {
    origin: Origin,
    ambiguous: AmbiguousNames,
}

impl HasAmbiguousNames for ResugarCx {
    fn ambiguous_names(&self) -> &AmbiguousNames {
        &self.ambiguous
    }
}

delegate_components! {
    ResugarCx {
        TextPassComponent: EachPass<Product![ResugarSymbol, ResugarPath, ResugarLists]>,
    }
}

/// The type as the diagnostic text resugaring shows it.
fn text_pass(raw: &str) -> String {
    let cx = ResugarCx {
        origin: Origin::Untransformed,
        ambiguous: AmbiguousNames::new(Vec::new(), Vec::new()),
    };
    cx.postprocess_text(raw).unwrap_or_else(|| raw.to_owned())
}

/// The type as this crate's resugaring prints it, read back out of `type T = …;`.
fn syntax_tree_pass(raw: &str) -> String {
    let printed = resugar_expanded_source(&format!("type T = {raw};\n"), &ExpandOptions::default());
    printed
        .strip_prefix("type T = ")
        .and_then(|rest| rest.strip_suffix(";\n"))
        .unwrap_or_else(|| panic!("unexpected expansion output: {printed:?}"))
        .to_owned()
}

/// A field tag `Symbol!(name)` written as its expansion.
fn symbol(name: &str) -> String {
    let mut spine = "Nil".to_owned();
    for c in name.chars().rev() {
        spine = format!("Chars<'{c}', {spine}>");
    }
    format!("Symbol<{}, {spine}>", name.len())
}

/// Every construct the passes resugar, as its expansion and the spelling both must produce.
fn cases() -> Vec<(String, &'static str)> {
    vec![
        // A qualified segment names the type it writes, so neither pass may cut it to its last
        // component, which can name another type.
        (
            "PathCons<ErrorRaiserComponent, PathCons<std::io::Error, Nil>>".to_owned(),
            "Path!(@ErrorRaiserComponent.std::io::Error)",
        ),
        (symbol("height"), "Symbol!(\"height\")"),
        ("Symbol<0, Nil>".to_owned(), "Symbol!(\"\")"),
        (
            "Cons<u64, Cons<String, Nil>>".to_owned(),
            "Product![u64, String]",
        ),
        (
            "Either<u64, Either<f64, Void>>".to_owned(),
            "Sum![u64, f64]",
        ),
        (
            "Cons<Either<u64, Void>, Nil>".to_owned(),
            "Product![Sum![u64]]",
        ),
        (
            format!("Cons<Multiply<{}>, Nil>", symbol("foo")),
            "Product![Multiply<Symbol!(\"foo\")>]",
        ),
        (
            format!(
                "PathCons<{}, PathCons<GreeterComponent, Nil>>",
                symbol("app")
            ),
            "Path!(@app.GreeterComponent)",
        ),
        (
            "PathCons<ItemEncoderComponent, PathCons<u64, Nil>>".to_owned(),
            "Path!(@ItemEncoderComponent.u64)",
        ),
        (
            "PathCons<ItemEncoderComponent, PathCons<Vec<u8>, Nil>>".to_owned(),
            "Path!(@ItemEncoderComponent.Vec<u8>)",
        ),
        (
            format!(
                "Cons<Field<{}, f64>, Cons<Field<{}, Vec<u8>>, Nil>>",
                symbol("width"),
                symbol("name")
            ),
            "Struct! { width: f64, name: Vec<u8> }",
        ),
        (
            "Cons<Field<Index<0>, u8>, Cons<Field<Index<1>, u16>, Nil>>".to_owned(),
            "Struct!(u8, u16)",
        ),
        ("Cons<Field<Index<0>, u8>, Nil>".to_owned(), "Struct!(u8)"),
        (
            "Cons<Field<Index<1>, u8>, Nil>".to_owned(),
            "Product![Field<Index<1>, u8>]",
        ),
        (
            // The payload of `V(T)` is the bare `T`, so a list of one keeps its own macro. The
            // comma inside `T` separates no fields.
            format!(
                "Either<Field<{}, Cons<Field<Index<0>, u8>, Nil>>, \
                 Either<Field<{}, Cons<Field<Index<0>, Pair<u8, u16>>, Nil>>, Void>>",
                symbol("One"),
                symbol("Nested")
            ),
            "Enum! { One(Struct!(u8)), Nested(Struct!(Pair<u8, u16>)) }",
        ),
        (
            format!("Cons<Field<{}, u8>, Nil>", symbol("type")),
            "Struct! { r#type: u8 }",
        ),
        (
            format!("Cons<Field<{}, u8>, Nil>", symbol("a b")),
            "Product![Field<Symbol!(\"a b\"), u8>]",
        ),
        (
            format!(
                "Either<Field<{}, Nil>, Either<Field<{}, Cons<Field<{}, f64>, Nil>>, \
                 Either<Field<{}, Cons<Field<Index<0>, u8>, Cons<Field<Index<1>, u16>, Nil>>>, \
                 Either<Field<{}, f64>, Void>>>>",
                symbol("Empty"),
                symbol("Rect"),
                symbol("w"),
                symbol("Pair"),
                symbol("Circle")
            ),
            "Enum! { Empty, Rect { w: f64 }, Pair(u8, u16), Circle(f64) }",
        ),
        (
            "Either<Field<Index<0>, u8>, Void>".to_owned(),
            "Sum![Field<Index<0>, u8>]",
        ),
    ]
}

#[test]
fn both_passes_spell_every_construct_the_same() {
    for (raw, expected) in cases() {
        assert_eq!(text_pass(&raw), expected, "text pass on {raw}");
        assert_eq!(
            syntax_tree_pass(&raw),
            expected,
            "syntax-tree pass on {raw}"
        );
    }
}

#[test]
fn both_passes_decline_the_same_non_constructs() {
    // A wrong length, a foreign spine, an open list, and a bare terminator stay as written.
    for raw in [
        "Symbol<9, Chars<'a', Nil>>",
        "Symbol<1, Other<'a', Nil>>",
        "Cons<u8, Rest>",
        "Nil",
        "PathCons<a::b, Nil>",
        "PathCons<a::B<u8>, Nil>",
    ] {
        assert_eq!(text_pass(raw), raw, "text pass on {raw}");
        assert_eq!(syntax_tree_pass(raw), raw, "syntax-tree pass on {raw}");
    }
}

#[test]
fn neither_pass_folds_an_open_ended_path() {
    // A path whose tail is unknown has no `Path!` spelling, so both passes keep the chain and
    // resugar only its segments.
    let raw = format!("PathCons<{}, _>", symbol("app"));
    assert_eq!(text_pass(&raw), "PathCons<Symbol!(\"app\"), _>");
    assert_eq!(syntax_tree_pass(&raw), "PathCons<Symbol!(\"app\"), _>");
}
