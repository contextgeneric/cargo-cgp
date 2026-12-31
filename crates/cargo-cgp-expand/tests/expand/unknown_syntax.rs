//! Tests for the parts of an expansion that the parser or the printer does not know.

use cargo_cgp_expand::{ExpandOptions, ItemPath, resugar_expanded_source};

/// CGP code whose expansion reads as [`PLAIN`].
const SPINE: &str = "type Name = ::cgp::macro_prelude::Symbol<1, ::cgp::macro_prelude::Chars<'a', ::cgp::macro_prelude::Nil>>;";

/// [`SPINE`] in the notation of CGP.
const PLAIN: &str = r#"type Name = Symbol!("a");"#;

/// The whole of `source`, expanded.
fn expand(source: &str) -> String {
    resugar_expanded_source(source, &ExpandOptions::default())
}

/// The item `item` of `source`, expanded.
fn expand_item(source: &str, item: &str) -> String {
    let item = Some(ItemPath::parse(item).expect("a path"));
    resugar_expanded_source(source, &ExpandOptions { item })
}

// Property: for each syntax that the parser or the printer does not know, the CGP code beside it
//   is resugared, and the text in the braces around the syntax is the compiler's own.
#[test]
fn a_block_with_unknown_syntax_stays_as_the_compiler_printed_it() {
    for (unknown, block) in [
        // What `pin!` writes.
        (
            "fn f() { super let mut x  =  g(); }",
            "super let mut x  =  g();",
        ),
        // What `offset_of!` writes.
        (
            "const O: usize = const { k#offset_of(App,  name) };",
            "k#offset_of(App,  name)",
        ),
        // What the parser keeps as bare tokens, on which the printer panics.
        (
            "unsafe extern \"C\" { pub safe  fn abs(x: i32) -> i32; }",
            "pub safe  fn abs(x: i32) -> i32;",
        ),
        (
            "unsafe extern \"C\" { safe  static N: i32; }",
            "safe  static N: i32;",
        ),
    ] {
        for source in [
            format!("{SPINE}\n{unknown}\n"),
            format!("{unknown}\n{SPINE}\n"),
        ] {
            let expanded = expand(&source);
            assert!(expanded.contains(PLAIN), "{expanded}");
            assert!(expanded.contains(block), "{expanded}");
            assert!(!expanded.contains("__cargo_cgp"), "{expanded}");
        }
    }
}

// Property: the innermost braces are set aside, so what stands around them is resugared, the
//   statements beside them included.
#[test]
fn only_the_innermost_block_is_set_aside() {
    let source = format!(
        "mod inner {{ impl App {{ fn f() {{ {SPINE} let x = {{ super let y  = 1; y }}; }} }} }}"
    );
    let expected = r#"mod inner {
    impl App {
        fn f() {
            type Name = Symbol!("a");
            let x = {
                super let y  = 1; y
            };
        }
    }
}
"#;
    assert_eq!(expand(&source), expected);
}

// Concern: the braces around the unknown syntax may be ones in which no macro call can stand, such
//   as those of a `match`, so the placeholder fails to parse there.
// Handled: the braces around those are set aside next, with the text that stood in the first.
#[test]
fn braces_that_take_no_placeholder_are_set_aside_with_those_around_them() {
    for body in [
        "match x { super  let => 1 }",
        "App { super  let: 1 }",
        "let App { super  let } = x;",
    ] {
        let expanded = expand(&format!("{SPINE}\nfn f() {{ {body} }}\n"));
        assert_eq!(expanded, format!("{PLAIN}\nfn f() {{\n    {body}\n}}\n"));
    }
}

// Property: every place with unknown syntax is set aside, however many there are, and each gets its
//   own text back.
#[test]
fn each_of_many_blocks_gets_its_own_text_back() {
    let function = |n: usize| format!("fn f{n}() {{ super let x = {n}; }}\n");
    let source: String = (0..12).map(function).collect();
    let expected: String = (0..12)
        .map(|n| format!("fn f{n}() {{\n    super let x = {n};\n}}\n"))
        .collect();
    assert_eq!(expand(&source), expected);
}

// Concern: the parser takes an item with tokens left over in some delimiters, and reports them only
//   at the end of the list, after items that it could not parse. The item would lack these tokens.
// Handled: the round starts again at them, so each item appears once, with all of its tokens.
#[test]
fn tokens_that_an_item_leaves_over_are_not_lost() {
    let left_over = "fn f() {\n    let x: [u8; 1  2] = y;\n}\n";
    let unknown = "fn g() {\n    super let x  = 1;\n}\n";
    for source in [
        left_over.to_owned(),
        format!("{left_over}{unknown}"),
        format!("{unknown}{left_over}"),
        format!("{unknown}{left_over}{unknown}{left_over}"),
    ] {
        let expanded = expand(&format!("{SPINE}\n{source}"));
        assert_eq!(expanded, format!("{PLAIN}\n{source}"));
    }
}

// Property: the place is found by its bytes, so letters of several bytes before it do not move it.
#[test]
fn letters_outside_ascii_do_not_move_the_place() {
    let source =
        "const S: &str = \"żółć→\";\nfn é() { let s = { 1 }; }\nfn f() { super let x = 'ß'; }\n";
    let expanded = expand(source);
    assert!(
        expanded.contains("fn f() {\n    super let x = 'ß';\n}"),
        "{expanded}"
    );
    assert!(expanded.contains("let s = { 1 };"), "{expanded}");
}

// Property: an item is selected beside unknown syntax, and one that holds it is selected by its
//   name, with the block as the compiler printed it.
#[test]
fn an_item_is_selected_beside_and_around_unknown_syntax() {
    let source = format!("{SPINE}\nstruct App;\nimpl App {{ fn f() {{ super let x = 1; }} }}\n");
    assert_eq!(expand_item(&source, "Name"), format!("{PLAIN}\n"));
    assert_eq!(
        expand_item(&source, "App"),
        "struct App;\nimpl App {\n    fn f() {\n        super let x = 1;\n    }\n}\n"
    );
    assert_eq!(expand_item(&source, "Other"), "");
}

// Property: a crate with unknown syntax outside all braces, and text that is no list of tokens,
//   come back as they are.
#[test]
fn unknown_syntax_outside_all_braces_leaves_the_whole_source() {
    for rest in ["super let x = 1;", "fn f() -> k#x { 1 }", "fn f() { ( }"] {
        let source = format!("{SPINE}\n{rest}\n");
        assert_eq!(expand(&source), source);
    }
}
