//! What an obligation on `UseType` gives, over types that the compiler built.

use cargo_cgp_bounds::{CanReadUseType as _, UseTypeProvider};
use cargo_cgp_rustc_handle::RustcFactTypes;
use cargo_cgp_rustc_testing::bound_on;

use crate::rustc_bounds::support::with_subject;

/// `ScalarTypeProvider` takes the context alone, `LabelTypeProvider` a parameter after it, and
/// `LentTypeProvider` a lifetime before it. `own::UseType` is the program's own struct.
const SHOP: &str = "#[cgp_type]\n\
                    pub trait HasScalarType { type Scalar; }\n\
                    #[cgp_type]\n\
                    pub trait HasLabelType<Kind> { type Label; }\n\
                    #[cgp_type]\n\
                    pub trait HasLentType<'a> { type Lent; }\n\
                    pub trait Plain {}\n\
                    pub struct App;\n\
                    pub mod own { pub struct UseType<T>(pub core::marker::PhantomData<T>); }";

/// Check what is read of `provider: trait_name<args…>`, where `expected` is whether it gives the
/// type `&str` for `App`, with the parameters after it.
fn check(trait_name: &str, provider: &str, args: &str, expected: bool) {
    let alias = format!("Subject = ({provider}, &'static str, {args})");
    with_subject(SHOP, &alias, |cx, tuple, _| {
        let erase = |ty| cx.tcx.erase_and_anonymize_regions(ty);
        let types: Vec<_> = tuple.tuple_fields().iter().map(erase).collect();
        let on = [types[0]].into_iter().chain(types[2..].iter().copied());
        let found = cx.use_type_provider(bound_on(cx.tcx, trait_name, on));
        let provider = expected.then(|| UseTypeProvider::<RustcFactTypes<'_>> {
            ty: types[1],
            context: types[2],
            params: types[3..].to_vec(),
        });
        assert_eq!(found, provider, "`{trait_name}` on `{provider:?}`");
    });
}

// Property: an obligation on CGP's `UseType` gives the type, the context, and the parameters after
//   it, without lifetimes, also where a lifetime of the component stands before the context.
#[test]
fn use_type_gives_its_type_and_its_context() {
    let given = "UseType<&'static str>";
    check("ScalarTypeProvider", given, "App,", true);
    check("LabelTypeProvider", given, "App, u32", true);
    check("LentTypeProvider", given, "App,", true);
}

// Property: another type gives nothing, one of the program's own with the name of `UseType`
//   included.
#[test]
fn another_type_gives_nothing() {
    for provider in ["App", "own::UseType<&'static str>", "u8"] {
        check("ScalarTypeProvider", provider, "App,", false);
    }
}
