//! `CanFindProjectionMismatch` on the compiler's context, over impls that the compiler collected.

use cargo_cgp_walk::CanFindProjectionMismatch as _;
use rustc_middle::ty::TypeVisitableExt as _;

use crate::rustc_solver::support::{clause, with_subject};

/// The providers of `App`, each for one type. The one for `Held` needs nothing that fails. The
/// others need an associated type that is another one: the one for `Settled` needs two, the one for
/// `Priced` one beside a trait, and the one for `Weighed` one beside a field of another type.
const SHOP: &str = "\
    use cgp::core::field::traits::HasField;\n\
    #[cgp_component(Shower)]\n\
    pub trait CanShow<T> { fn show(&self); }\n\
    pub trait IsPriced {}\n\
    pub trait HasUnit { type Unit; }\n\
    impl<T> HasUnit for T { type Unit = u16; }\n\
    pub trait HasRate { type Rate; }\n\
    impl<T> HasRate for T { type Rate = u32; }\n\
    pub struct Settled;\n\
    pub struct Priced;\n\
    pub struct Weighed;\n\
    pub struct Held;\n\
    #[cgp_impl(new ShowSettled)]\n\
    impl Shower<Settled> where Self: HasUnit<Unit = u8> + HasRate<Rate = u8> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowPriced)]\n\
    impl Shower<Priced> where Self: HasUnit<Unit = u8> + IsPriced { fn show(&self) {} }\n\
    #[cgp_impl(new ShowWeighed)]\n\
    impl Shower<Weighed>\n\
    where Self: HasUnit<Unit = u8> + HasField<Symbol!(\"size\"), Value = u8> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowHeld)]\n\
    impl Shower<Held> { fn show(&self) {} }\n\
    #[derive(HasField)]\n\
    pub struct App { pub size: u16 }\n\
    pub struct Plain;";

// Property: the associated type of a provider's impl that is another one is found whether the
//   traits that the impl asks for are there or not. The type of a field comes before the first that
//   the program wrote. A provider whose types are all right has none, and neither has a type
//   without an impl.
#[test]
fn an_associated_type_of_another_type_is_found_by_the_impl() {
    let unit = Some(("HasUnit", "Unit"));
    for (provider, shown, expected) in [
        ("ShowSettled", "Settled", unit),
        ("ShowPriced", "Priced", unit),
        ("ShowWeighed", "Weighed", Some(("HasField", "Value"))),
        ("ShowHeld", "Held", None),
        ("ShowHeld", "Settled", None),
        ("Plain", "Held", None),
    ] {
        let subject = format!("Subject = ({provider}, App, {shown}, u8)");
        with_subject(SHOP, &subject, |cx, tuple, _| {
            let types = tuple.tuple_fields();
            let found = cx.projection_mismatch(clause(cx, "Shower", &types[..3]));
            let named = found.map(|found| {
                assert_eq!((found.owner, found.expected), (types[1], types[3]));
                assert_eq!(found.trait_ref.def_id, found.trait_did);
                [found.trait_did, found.assoc_did].map(|item| cx.tcx.item_name(item).to_string())
            });
            let expected = expected.map(|(name, assoc)| [name.to_owned(), assoc.to_owned()]);
            assert_eq!(named, expected, "`{provider}` of `{shown}`");
        });
    }
}

// Property: a mismatch of a requirement over every lifetime holds that lifetime in none of its
//   types, and equals the one of the same requirement for a single lifetime.
#[test]
fn a_mismatch_over_every_lifetime_leaves_the_lifetime_out() {
    let items = "pub trait HasPart<K> { type Part; }\n\
                 impl<'a, T> HasPart<&'a str> for T { type Part = u16; }\n\
                 pub trait IsWhole {}\n\
                 impl<T> IsWhole for T where T: for<'a> HasPart<&'a str, Part = &'a u8> {}\n\
                 pub trait IsHalf {}\n\
                 impl<T> IsHalf for T where T: HasPart<&'static str, Part = &'static u8> {}";
    with_subject(items, "Subject = (u32,)", |cx, tuple, _| {
        let [whole, half] = ["IsWhole", "IsHalf"].map(|name| {
            let found = cx.projection_mismatch(clause(cx, name, tuple.tuple_fields()));
            let found = found.expect("a mismatch");
            assert!(!found.trait_ref.has_escaping_bound_vars(), "`{name}`");
            assert!(!found.alias.has_escaping_bound_vars(), "`{name}`");
            assert!(!found.expected.has_escaping_bound_vars(), "`{name}`");
            found
        });
        assert_eq!(whole, half);
    });
}
