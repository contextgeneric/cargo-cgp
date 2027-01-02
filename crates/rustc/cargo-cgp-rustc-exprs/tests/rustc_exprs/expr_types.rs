//! The type that the typer reads of an expression, beside the one that the compiler's own type
//! checker gives it.

use cargo_cgp_rustc_exprs::ExprTyper;
use cargo_cgp_rustc_testing::with_tcx;
use rustc_hir::ExprKind;
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_middle::ty::{TypeVisitableExt as _, TypingMode};

use crate::rustc_exprs::support::{arguments_of, shown};

/// The items that the expressions of the tests use.
const ITEMS: &str = "
    pub const LIMIT: u16 = 1;
    pub static NAME: &str = \"name\";
    #[derive(Clone, Copy)] pub struct Coin;
    pub struct Tagged<T>(pub T);
    pub struct Pair<A, B = u8> { pub left: A, pub right: B }
    pub enum Shape { Circle(u8), Square { side: u8 }, Empty }
    pub fn pass<T>(_value: &T) {}
    pub fn list<T>(_value: T) -> Vec<T> { Vec::new() }
    pub trait HasUnit { type Unit; }
    impl HasUnit for Coin { type Unit = u32; }
    pub fn unit_of<T: HasUnit>(_value: T) -> Option<T::Unit> { None }
    impl Coin {
        pub fn new() -> Coin { Coin }
        pub fn worth(&self) -> u32 { 1 }
        pub fn cast<T: Default>(&self) -> T { T::default() }
    }
    pub trait Named { fn label(&self) -> String; fn make() -> Self; }
    impl Named for Coin { fn label(&self) -> String { String::new() } fn make() -> Self { Coin } }
    pub trait Loud { fn label(&self) -> u8; }
    impl Loud for Shape { fn label(&self) -> u8 { 1 } }";

/// Check the type that the typer reads of `expr`, in a function with the statements `before` it, or
/// that it reads none.
fn check_type(before: &str, expr: &str, expected: Option<&str>) {
    let source = format!(
        "{ITEMS}
        pub fn probe(text: &str, coin: &Coin, held: Option<Coin>, boxed: Box<Coin>) -> Option<()> {{
            {before}
            pass(&({expr}));
            None
        }}"
    );
    with_tcx(&source, |tcx| {
        let ExprKind::AddrOf(_, _, expr_in) = arguments_of(tcx, "pass")[0].kind else {
            panic!("the argument is a reference");
        };
        let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
        let typer = ExprTyper::new(&infcx);
        let read = typer.ty(expr_in).map(|ty| typer.resolve(ty));
        assert_eq!(read.map(shown).as_deref(), expected, "`{expr}`");
        // Whatever the typer reads whole is what the type checker finds.
        if let Some(read) = read.filter(|read| !read.has_non_region_infer()) {
            let owner = expr_in.hir_id.owner.def_id;
            let checked = tcx.typeck(owner).expr_ty(expr_in);
            assert_eq!(
                tcx.erase_and_anonymize_regions(read),
                tcx.erase_and_anonymize_regions(checked),
                "`{expr}`"
            );
        }
    });
}

// Property: a value whose type the source fixes alone is read as the type checker reads it. A
//   number without a suffix is not, and it leaves its part of a tuple open.
#[test]
fn a_value_is_read_by_its_form() {
    for (expr, expected) in [
        ("\"a\"", Some("&str")),
        ("true", Some("bool")),
        ("'c'", Some("char")),
        ("b'c'", Some("u8")),
        ("1_u32", Some("u32")),
        ("1.5_f32", Some("f32")),
        ("1", None),
        ("1.5", None),
        ("LIMIT", Some("u16")),
        ("NAME", Some("&str")),
        ("Coin", Some("Coin")),
        ("&Coin", Some("&Coin")),
        ("&mut 1_u8", Some("&mut u8")),
        ("*coin", Some("Coin")),
        ("*boxed", Some("Coin")),
        ("(1_u8, true)", Some("(u8, bool)")),
        ("(1_u8, 1)", Some("(u8, _)")),
        ("[1, 2_u8]", Some("[u8; 2]")),
        ("[1_u8; 3]", Some("[u8; 3]")),
        ("Shape::Empty", Some("Shape")),
        ("{ true }", Some("bool")),
        ("held?", Some("Coin")),
    ] {
        check_type("", expr, expected);
    }
}

// Property: a form that the typer does not follow gives no type, whatever the checker finds.
#[test]
fn another_form_is_not_read() {
    for expr in [
        "1_u8 + 2",
        "if true { 1_u8 } else { 2 }",
        "|x: u8| x",
        "coin as *const Coin",
    ] {
        check_type("", expr, None);
    }
}

// Property: a call on a generic type is read only where its path writes the type's arguments.
#[test]
fn a_call_on_a_type_needs_its_arguments() {
    for expr in ["Box::new(Coin)", "Vec::<_>::from([1_u8])"] {
        check_type("", expr, None);
    }
    check_type("", "Box::<Coin>::new(Coin)", Some("Box<Coin>"));
}

// Property: a struct's arguments come from its path or from the values of its fields, and never
//   from a parameter's default.
#[test]
fn a_literal_has_the_arguments_that_it_shows() {
    for (expr, expected) in [
        ("Tagged(1_u8)", "Tagged<u8>"),
        ("Tagged::<u16>(1)", "Tagged<u16>"),
        ("Pair { left: 1_u8, right: true }", "Pair<u8, bool>"),
        ("Pair { left: 1_u8, right: 1 }", "Pair<u8, _>"),
        ("Shape::Square { side: 1 }", "Shape"),
        ("Some(Coin)", "Option<Coin>"),
        ("Err::<u8, _>(Coin)", "Result<u8, Coin>"),
    ] {
        check_type("", expr, Some(expected));
    }
}

// Property: a call has the output that its function declares, with what the arguments and the
//   turbofish fix, and an associated type in it resolved.
#[test]
fn a_call_has_the_output_of_its_function() {
    for (expr, expected) in [
        ("list(1_u8)", "Vec<u8>"),
        ("list::<u16>(1)", "Vec<u16>"),
        ("unit_of(Coin)", "Option<u32>"),
        ("Coin::new()", "Coin"),
        ("Coin::make()", "Coin"),
        ("Vec::<u8>::new()", "Vec<u8>"),
        ("coin.worth()", "u32"),
        ("coin.cast::<bool>()", "bool"),
        ("\"80\".parse::<u16>()", "Result<u16, ParseIntError>"),
        ("list(1_u8).len()", "usize"),
    ] {
        check_type("", expr, Some(expected));
    }
}

// Property: a method of a trait is found by the receiver, where two traits in scope declare the
//   name.
#[test]
fn a_method_is_the_one_of_its_receiver() {
    check_type("", "coin.label()", Some("String"));
    check_type("", "Shape::Empty.label()", Some("u8"));
}

// Property: a variable has the type that its `let` writes, that of its first value, that of the
//   parameter, or that of the field which a pattern takes out.
#[test]
fn a_variable_is_read_by_what_declares_it() {
    for (before, name, expected) in [
        ("", "text", Some("&str")),
        ("", "coin", Some("&Coin")),
        ("let noted: Option<u8> = None;", "noted", Some("Option<u8>")),
        ("let worth = coin.worth();", "worth", Some("u32")),
        ("let ref lent = 1_u8;", "lent", Some("&u8")),
        ("let Tagged(inner) = Tagged(1_u8);", "inner", Some("u8")),
        (
            "let Some(got) = held else { return None };",
            "got",
            Some("Coin"),
        ),
        ("let (left, _) = (1_u8, 2_u8);", "left", None),
        (
            "let Pair { left, .. } = Pair { left: 1_u8, right: 1_u8 };",
            "left",
            None,
        ),
    ] {
        check_type(before, name, expected);
    }
}
