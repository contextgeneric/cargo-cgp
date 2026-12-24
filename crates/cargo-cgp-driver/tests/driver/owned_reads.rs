//! What the compiler's context answers about the read of a field by value, over getters that the
//! compiler built.

use cargo_cgp_driver::resolve::query::RustcFactTypes;
use cargo_cgp_fields::{
    CanCheckClone as _, CanReadCopiedType as _, CanReadOwnedRead as _, OwnedGetter, OwnedRead,
};
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, Ty, TyCtxt, Upcast as _};

use crate::driver::causes::obligation;
use crate::driver::subject::{trait_named, with_subject};

/// `own` has the program's own types of the getters' names, and `Lent` has a lifetime.
const SHOP: &str = "use cgp::core::component::UseContext;\n\
                    use cgp::core::field::impls::{CloneField, CopyField, UseField};\n\
                    use cgp::core::field::traits::ValueGetter;\n\
                    pub struct Lent<'a> { pub text: &'a str }\n\
                    pub mod own {\n\
                        pub struct CopyField<G>(pub core::marker::PhantomData<G>);\n\
                        pub struct UseContext;\n\
                    }";

/// Check what is read of `getter: Trait<Lent, Symbol!("text")>`.
fn check_read(trait_name: &str, getter: &str, expected: Option<OwnedGetter>) {
    let alias = format!("Subject = ({getter}, Lent<'static>, Symbol!(\"text\"))");
    with_subject(SHOP, &alias, |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let expected = expected.map(|getter| OwnedRead::<RustcFactTypes<'_>> {
            getter,
            context: cx.tcx.erase_and_anonymize_regions(types[1]),
            tag: types[2],
        });
        let found = cx.owned_read(obligation(cx, trait_name, types));
        assert_eq!(found, expected, "`{getter}: {trait_name}`");
    });
}

// Property: CGP's two owned getters over `UseContext` are read, each as its kind, with the context
//   without its lifetimes. Another getter, one over another getter, a program's own type of either
//   name, and another trait give none.
#[test]
fn only_an_owned_getter_of_the_context_is_read() {
    let copied = "CopyField<UseContext>";
    check_read("ValueGetter", copied, Some(OwnedGetter::Copy));
    let cloned = "CloneField<UseContext>";
    check_read("ValueGetter", cloned, Some(OwnedGetter::Clone));
    for getter in [
        "UseContext",
        "CopyField<UseField<u8>>",
        "CopyField<u8>",
        "own::CopyField<UseContext>",
        "CopyField<own::UseContext>",
        "u8",
    ] {
        check_read("ValueGetter", getter, None);
    }
    check_read("FieldGetter", copied, None);
}

/// The requirement that `ty` implements the trait `name`.
fn requirement<'tcx>(tcx: TyCtxt<'tcx>, name: &str, ty: Ty<'tcx>) -> ty::PolyTraitClause<'tcx> {
    let bound = ty::TraitRef::new(tcx, trait_named(tcx, name), [ty]);
    ty::Binder::dummy(bound).upcast(tcx)
}

// Property: a `Copy` bound gives its type, and an associated type gives what it resolves to, but
//   not one inside another type. A parameter and a type that the program does not settle give none.
#[test]
fn a_copy_bound_gives_the_type_that_is_known() {
    let items = "pub trait HasItem { type Item; }\n\
                 impl HasItem for u8 { type Item = String; }";
    for (ty, expected) in [
        ("u8", Some("u8")),
        ("Vec<u8>", Some("Vec<u8>")),
        ("<u8 as HasItem>::Item", Some("String")),
        (
            "Vec<<u8 as HasItem>::Item>",
            Some("Vec<<u8 as HasItem>::Item>"),
        ),
        ("T", None),
        ("Vec<T>", None),
        ("<T as HasItem>::Item", None),
    ] {
        with_subject(
            items,
            &format!("Subject<T> = (({ty}), T)"),
            |cx, tuple, _| {
                let ty = tuple.tuple_fields()[0];
                let found = cx.copied_type(requirement(cx.tcx, "Copy", ty));
                let found = found.map(|ty| with_forced_trimmed_paths!(ty.to_string()));
                assert_eq!(found.as_deref(), expected, "`{ty}: Copy`");
                let other = requirement(cx.tcx, "Clone", ty);
                assert_eq!(cx.copied_type(other), None, "`{ty}: Clone`");
            },
        );
    }
}

// Concern: a call can leave the type of a field open, which the driver carries as a placeholder.
// Handled: it is an answer, which a message writes as `_`.
#[test]
fn an_open_type_is_a_copied_type() {
    with_subject("", "Subject = u8", |cx, _, _| {
        let open = ty::BoundVar::from_u32(0);
        let open = ty::PlaceholderType::new_anon(ty::UniverseIndex::ROOT, open);
        let open = Ty::new_placeholder(cx.tcx, open);
        assert_eq!(
            cx.copied_type(requirement(cx.tcx, "Copy", open)),
            Some(open)
        );
    });
}

// Property: a type can be cloned by an impl of its own, by one of a dependency, and by the
//   compiler's own, and not without one. A type parameter has none.
#[test]
fn only_a_type_with_an_impl_can_be_cloned() {
    let items = "#[derive(Clone)] pub struct Coin;\n\
                 pub struct Handle;";
    for (ty, expected) in [
        ("Coin", true),
        ("String", true),
        ("(u8, Coin)", true),
        ("Handle", false),
        ("Vec<Handle>", false),
        ("&'static mut u8", false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            assert_eq!(cx.is_clone(subject), expected, "`{ty}`");
        });
    }
    with_subject(items, "Subject<T> = (T, &'static T)", |cx, tuple, _| {
        let types = tuple.tuple_fields();
        assert!(!cx.is_clone(types[0]), "a type parameter");
        assert!(cx.is_clone(types[1]), "a reference to one");
    });
}
