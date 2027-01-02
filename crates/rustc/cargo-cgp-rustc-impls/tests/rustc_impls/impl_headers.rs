//! `CanReadImplHeader` and `CanListBoundedTypes` on the compiler's context.

use cargo_cgp_facts::{CanListBoundedTypes as _, CanNameItem as _, CanReadImplHeader as _};

use crate::rustc_impls::support::{impl_of, trait_named, with_subject};

// Property: the header of an impl has its trait, the type that it is for, and the first type among
//   the arguments of the trait, after its lifetimes and constants.
#[test]
fn a_header_has_the_first_type_of_its_trait() {
    let items = "
        #[cgp_component(PageReader)]
        pub trait CanRead<'a, T> { fn read(&self, from: &'a T); }
        #[cgp_impl(new ReadNothing)]
        impl<'a, T> PageReader<'a, T> { fn read(&self, _from: &'a T) {} }
        pub trait Sized2<const N: usize, T> {}
        impl Sized2<3, u16> for u8 {}
        pub trait Plain<'a> {}
        impl Plain<'static> for u8 {}";
    with_subject(items, "Subject = u8", |cx, _, _| {
        for (trait_name, for_type, first) in [
            ("PageReader", "ReadNothing", Some("__Context__")),
            ("Sized2", "u8", Some("u16")),
            ("Plain", "u8", None),
        ] {
            let header = cx.impl_header(impl_of(cx, trait_name, for_type));
            assert_eq!(cx.item_name(header.trait_did), trait_name);
            assert_eq!(header.self_type.to_string(), for_type);
            let found = header.first_argument.map(|ty| ty.to_string());
            assert_eq!(found.as_deref(), first, "`{trait_name}`");
        }
    });
}

// Property: the types that an impl bounds by a trait are listed whatever the arguments of the
//   bound, once for each bound, and bounds by another trait are left out.
#[test]
fn an_impl_has_its_bounds() {
    let items = "
        pub trait Take<A> {}
        pub trait Go { fn go(&self); }
        pub struct Holder<T, U>(pub T, pub U);
        pub struct Other<U>(pub U);
        impl<T: Take<u8> + Take<u16> + Clone, U> Go for Holder<T, U> where Other<U>: Take<T> {
            fn go(&self) {}
        }";
    with_subject(items, "Subject = u8", |cx, _, _| {
        let impl_did = impl_of(cx, "Go", "Holder<T, U>");
        let bounded = |trait_name: &str| {
            let types = cx.types_bounded_by(impl_did, trait_named(cx.tcx, trait_name));
            types.iter().map(ToString::to_string).collect::<Vec<_>>()
        };
        assert_eq!(bounded("Take"), ["T", "T", "Other<U>"]);
        assert_eq!(bounded("Clone"), ["T"]);
        assert_eq!(bounded("Go"), [""; 0]);
    });
}
