//! The associated type that an impl reads a field as, over impls that CGP's macros wrote.

use cargo_cgp_fields::{CanReadRequiredAssocType as _, RequiredAssocType};
use cargo_cgp_rustc_handle::RustcFactTypes;
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_fields::support::{obligation, with_subject};

/// `ReadAll` is a provider and `ReadHere` the trait of a function. Both read each field of `App`.
/// `text` is a plain `String`, `part` holds the type inside another one, and `label` is of a trait
/// with a parameter.
const SHOP: &str = "
    use cgp::core::component::UseContext;
    use cgp::core::field::impls::CopyField;
    #[cgp_type] pub trait HasScalarType { type Scalar; }
    #[cgp_type] pub trait HasLabelType<Kind> { type Label; }
    #[cgp_component(FieldTaker)] pub trait CanTakeFields { fn read(&self); }
    #[cgp_impl(new ReadAll)]
    #[use_type(HasScalarType.Scalar, HasLabelType<u32>.Label)]
    impl FieldTaker {
        fn read(
            &self,
            #[implicit] scalar: Scalar,
            #[implicit] label: Label,
            #[implicit] text: String,
            #[implicit] part: Option<Scalar>,
        ) {}
    }
    #[cgp_fn]
    #[use_type(HasScalarType.Scalar, HasLabelType<u32>.Label)]
    pub fn read_here(
        &self,
        #[implicit] scalar: Scalar,
        #[implicit] label: Label,
        #[implicit] text: String,
        #[implicit] part: Option<Scalar>,
    ) {}
    pub struct App;";

/// Check the type that the field `field` is read as in both impls.
fn check(field: &str, expected: Option<&str>) {
    let alias = format!("Subject = (ReadAll, App, CopyField<UseContext>, Symbol!(\"{field}\"))");
    with_subject(SHOP, &alias, |cx, tuple, _| {
        let [provider, app, getter, tag] = tuple.tuple_fields()[..] else {
            panic!("the alias has four types");
        };
        let read = obligation(cx, "ValueGetter", &[getter, app, tag]);
        for parent in [
            obligation(cx, "FieldTaker", &[provider, app]),
            obligation(cx, "ReadHere", &[app]),
        ] {
            let found = cx.required_assoc_type(parent, read);
            let found = found.map(|ty: RequiredAssocType<RustcFactTypes<'_>>| {
                with_forced_trimmed_paths!(format!(
                    "{} {} {} {:?}",
                    ty.owner,
                    cx.tcx.item_name(ty.trait_did),
                    cx.tcx.item_name(ty.assoc),
                    ty.params
                ))
            });
            assert_eq!(found.as_deref(), expected, "`{field}` under {parent:?}");
        }
    });
}

// Property: a field that an impl reads as an associated type gives the type with its owner, its
//   trait, and the parameters of the trait, both in a provider and in a function. A field of a
//   plain type, one that holds the type inside another, and one that the impl does not read give
//   none.
#[test]
fn a_field_gives_the_associated_type_that_it_is_read_as() {
    check("scalar", Some("App HasScalarType Scalar []"));
    check("label", Some("App HasLabelType Label [u32]"));
    for field in ["text", "part", "other"] {
        check(field, None);
    }
}
