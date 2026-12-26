//! Whether a getter's return is `Copy`, and with which bounds, answered by the compiler's context.

use cargo_cgp_facts::CanNameItem as _;
use cargo_cgp_getters::{
    CanCheckReturnCopy as _, CanListCopiedReturns as _, CopyAnswer, MissingCopy,
};
use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_testing::last_place_of;

use crate::rustc_getters::support::{ReaderCx, with_unchecked_items};

type Answer<'tcx> = CopyAnswer<ReaderCx<'tcx>>;
type Missing<'tcx> = MissingCopy<ReaderCx<'tcx>>;

const ITEMS: &str = "
    #[cgp_type] pub trait HasNameType { type Name; }
    #[cgp_type] pub trait HasKeyType { type Key: Copy; }
    pub struct Text;
    #[derive(Clone, Copy)] pub struct Id<T>(pub T);
    #[derive(Clone)] pub struct Lent<'a>(pub &'a str);
    impl Copy for Lent<'static> {}";

/// The answer on the one getter that the macro call `/*x*/ …` of `getter` writes: `copies`,
/// `never`, or the bounds that the trait lacks, each as its type, or as `type Name` for a type of
/// the trait's own.
fn answer(getter: &str) -> String {
    let (sender, receiver) = std::sync::mpsc::channel();
    with_unchecked_items(&format!("{ITEMS}\n{getter}"), move |cx, source| {
        let call = last_place_of(cx.tcx, source, "/*x*/ ");
        let after = call.shrink_to_hi();
        let caret = local_body_exprs(cx.tcx)
            .map(|expr| expr.span)
            .find(|span| span.from_expansion() && span.source_callsite().lo() >= after.lo())
            .expect("the macro writes an expression");
        let copied = cx.copied_returns_at(caret);
        let copied = *copied.first().expect("a getter copies its return");
        let text = match cx.return_copy(copied) {
            Answer::Copies => "copies".to_owned(),
            Answer::Never => "never".to_owned(),
            Answer::WithBounds(missing) => {
                let missing = missing.into_iter().map(|bound| match bound {
                    Missing::Of(ty) => ty.to_string(),
                    Missing::OwnType(item) => format!("type {}", cx.item_name(item)),
                });
                missing.collect::<Vec<_>>().join(", ")
            }
        };
        sender.send(text).expect("the test waits for the answer");
    });
    receiver.recv().expect("the check ran")
}

/// Check the answer on `fn get(&self) -> return_ty` in a trait with `generics`.
fn check(generics: &str, return_ty: &str, expected: &str) {
    let getter = format!(
        "/*x*/ #[cgp_auto_getter] pub trait HasIt<{generics}> {{ fn get(&self) -> {return_ty}; }}"
    );
    assert_eq!(answer(&getter), expected, "<{generics}> {return_ty}");
}

// Property: a type without a parameter is `Copy` when its impls say so, whatever its lifetimes are,
//   and no bound is asked for otherwise.
#[test]
fn a_settled_type_is_copy_by_its_impls() {
    for (return_ty, expected) in [
        ("u8", "copies"),
        ("(u8, Id<bool>)", "copies"),
        ("Lent<'a>", "copies"),
        ("<Vec<u8> as IntoIterator>::Item", "copies"),
        ("String", "never"),
        ("(String, u8)", "never"),
        ("Id<Text>", "never"),
    ] {
        check("'a", return_ty, expected);
    }
}

// Property: a type over parameters is `Copy` with the bounds that are declared, and otherwise with
//   exactly the ones that are missing, in the order of the type. No bound is asked for on a type
//   that none can make `Copy`, or on a parameter that the type does not need.
#[test]
fn a_type_over_parameters_lacks_the_bounds_that_it_needs() {
    for (generics, return_ty, expected) in [
        ("T: Copy", "T", "copies"),
        ("T: Copy", "Option<Id<T>>", "copies"),
        ("T", "T", "T"),
        ("T", "Option<Id<T>>", "T"),
        ("T, U: Copy, V", "(V, U, [T; 2], V)", "V, T"),
        ("T, U", "(PhantomData<T>, U)", "U"),
        ("T, U", "(T, Vec<U>)", "never"),
        ("T: Iterator", "T::Item", "<T as std::iter::Iterator>::Item"),
        ("const N: usize", "[u8; N]", "copies"),
    ] {
        check(generics, return_ty, expected);
    }
}

// Property: an abstract type is bounded by its short name, and the trait's own type by its
//   declaration, in a getter trait and in a component. A bound in either place that is declared is
//   relied on.
#[test]
fn an_associated_type_is_bounded_where_it_is_declared() {
    for (getter, expected) in [
        (
            "#[cgp_auto_getter] #[use_type(HasNameType.Name)]
             pub trait HasIt { fn get(&self) -> Option<Name>; }",
            "Self::Name",
        ),
        (
            "#[cgp_auto_getter] #[use_type(HasNameType.Name)]
             pub trait HasIt where Name: Copy { fn get(&self) -> Option<Name>; }",
            "copies",
        ),
        (
            "#[cgp_auto_getter] #[use_type(HasKeyType.Key)]
             pub trait HasIt { fn get(&self) -> Key; }",
            "copies",
        ),
        (
            "#[cgp_auto_getter]
             pub trait HasIt { type It: Clone; fn get(&self) -> Self::It; }",
            "type It",
        ),
        (
            "#[cgp_auto_getter]
             pub trait HasIt { type It: Copy; fn get(&self) -> Self::It; }",
            "copies",
        ),
        (
            "#[cgp_getter] #[use_type(HasNameType.Name)]
             pub trait HasIt { fn get(&self) -> (Name, u8); }",
            "Self::Name",
        ),
        (
            "#[cgp_getter] pub trait HasIt { type It; fn get(&self) -> Self::It; }",
            "type It",
        ),
        (
            "#[cgp_getter] pub trait HasIt<T: Copy> { fn get(&self) -> T; }",
            "copies",
        ),
    ] {
        assert_eq!(answer(&format!("/*x*/ {getter}")), expected, "{getter}");
    }
}

// Property: the impl's bounds count too, since the copy is made there.
#[test]
fn a_bound_of_the_impl_is_relied_on() {
    let items = "macro_rules! copied {
            ($value:expr) => { cgp::core::field::functions::copy_value($value) };
        }
        pub trait Hold<T> { fn held(&self) -> T; }
        impl<T: Copy> Hold<T> for (T, u8) { fn held(&self) -> T { /*x*/ copied!(&self.0) } }";
    assert_eq!(answer(items), "copies");
}
