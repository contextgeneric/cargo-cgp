//! `is_local_to_orphan_rule` over types that the compiler built.

use cargo_cgp_rustc_handle::is_local_to_orphan_rule;
use rustc_middle::ty;

use crate::rustc_handle::support::with_subject;

/// The types and the traits of the program, with a trait whose associated type stands for one.
const ITEMS: &str = "\
    pub struct Own;\n\
    pub struct Tagged<T>(pub T);\n\
    pub enum Side { Left }\n\
    pub union Bits { pub byte: u8 }\n\
    pub trait OwnTrait {}\n\
    pub trait HasOut { type Out; }\n\
    impl HasOut for u8 { type Out = Own; }";

/// Types without a wrapper, each with whether the orphan rule counts it as local.
const BASES: [(&str, bool); 14] = [
    ("Own", true),
    ("Tagged<String>", true),
    ("Side", true),
    ("Bits", true),
    ("dyn OwnTrait", true),
    ("dyn OwnTrait + Send", true),
    ("dyn Send", false),
    ("dyn Fn(Own) -> Own", false),
    ("String", false),
    ("u8", false),
    ("str", false),
    ("[Own; 2]", false),
    ("(Own, Own)", false),
    ("fn(Own) -> Own", false),
];

/// What can hold a type, each with whether the orphan rule looks through it.
const WRAPPERS: [(&str, &str, bool); 8] = [
    ("&'static ", "", true),
    ("&'static mut ", "", true),
    ("Box<", ">", true),
    ("std::pin::Pin<", ">", true),
    ("std::rc::Rc<", ">", false),
    ("*const ", "", false),
    ("std::marker::PhantomData<", ">", false),
    ("Tagged<*const ", ">", true),
];

// Property: `is_local_to_orphan_rule` holds exactly for what the Rust reference calls a local type,
//   looked at through the fundamental types, for every kind of type inside up to two wrappers. A
//   wrapper that is itself of this crate is local whatever it holds.
// Reaches: an alias need not be well-formed, so a `Pin` or a tuple of an unsized type is a type
//   too.
#[test]
fn a_type_is_local_as_the_orphan_rule_counts_it() {
    let inside = |(open, close, looks_through): (&str, &str, bool),
                  (ty, local): &(String, bool)| {
        // Parentheses keep a bound of a trait object inside its reference or pointer.
        let held = match ty.starts_with("dyn ") && open.ends_with(' ') {
            true => format!("({ty})"),
            false => ty.clone(),
        };
        let is_own = open.starts_with("Tagged");
        (
            format!("{open}{held}{close}"),
            is_own || (looks_through && *local),
        )
    };
    let mut types: Vec<(String, bool)> = BASES.map(|(ty, local)| (ty.to_owned(), local)).to_vec();
    let mut last = types.clone();
    for _depth in 0..2 {
        last = WRAPPERS
            .iter()
            .flat_map(|&wrapper| last.iter().map(move |held| inside(wrapper, held)))
            .collect();
        types.extend(last.iter().cloned());
    }
    // One compilation reads them all, as the parameters of a function pointer.
    let listed: Vec<&str> = types.iter().map(|(ty, _)| &**ty).collect();
    let alias = format!("Subject = fn({})", listed.join(", "));
    with_subject(ITEMS, &alias, |cx, subject, _| {
        let built = cx
            .tcx
            .erase_and_anonymize_regions(subject.fn_sig(cx.tcx))
            .skip_binder();
        assert_eq!(built.inputs().len(), types.len());
        for (&found, (ty, expected)) in built.inputs().iter().zip(&types) {
            assert_eq!(is_local_to_orphan_rule(found), *expected, "`{ty}`");
        }
    });
}

// Property: an associated type counts as foreign, also one that stands for a type of this crate.
#[test]
fn an_associated_type_is_not_read_as_what_it_stands_for() {
    with_subject(ITEMS, "Subject = <u8 as HasOut>::Out", |_, subject, _| {
        assert!(matches!(subject.kind(), ty::Alias(..)), "`{subject}`");
        assert!(!is_local_to_orphan_rule(subject), "`{subject}`");
    });
}
