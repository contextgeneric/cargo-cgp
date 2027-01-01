//! The enum of each domain of causes, and `Leaf`, which holds every domain's.

use cargo_cgp_bounds::{Bound, BoundLeaf};
use cargo_cgp_data::{DataLeaf, VariantAlreadyExtracted};
use cargo_cgp_dispatch::{DispatchLeaf, FieldlessVariant};
use cargo_cgp_errors::{ErrorKindFix, ErrorLeaf, SourceWithoutErrorKind};
use cargo_cgp_fields::{FieldLeaf, UnderivedFields};
use cargo_cgp_leaf::Leaf;
use cargo_cgp_providers::{NotAProvider, NotAProviderFix, ProviderLeaf};
use cargo_cgp_wiring::{MissingDispatchEntry, WiringLeaf};
use cgp::core::field::impls::{CanDowncast, CanDowncastFields, CanUpcast};
use cgp::core::field::traits::FinalizeExtractResult;
use cgp::prelude::*;

/// A cause under the enum of its domain.
#[derive(Debug, Clone, PartialEq)]
enum InDomain {
    Field(FieldLeaf),
    Wiring(WiringLeaf),
    Provider(ProviderLeaf),
    Bound(BoundLeaf),
    Data(DataLeaf),
    Dispatch(DispatchLeaf),
    Error(ErrorLeaf),
}

/// The leaf that `cause` widens into.
fn widened(cause: InDomain) -> Leaf {
    let leaf = PhantomData::<Leaf>;
    match cause {
        InDomain::Field(cause) => cause.upcast(leaf),
        InDomain::Wiring(cause) => cause.upcast(leaf),
        InDomain::Provider(cause) => cause.upcast(leaf),
        InDomain::Bound(cause) => cause.upcast(leaf),
        InDomain::Data(cause) => cause.upcast(leaf),
        InDomain::Dispatch(cause) => cause.upcast(leaf),
        InDomain::Error(cause) => cause.upcast(leaf),
    }
}

/// `leaf` under the enum of its domain. The last step compiles only while every variant of `Leaf`
/// is in one of the domains.
fn narrowed(leaf: Leaf) -> InDomain {
    let rest = match leaf.downcast(PhantomData::<FieldLeaf>) {
        Ok(cause) => return InDomain::Field(cause),
        Err(rest) => rest,
    };
    let rest = match rest.downcast_fields(PhantomData::<WiringLeaf>) {
        Ok(cause) => return InDomain::Wiring(cause),
        Err(rest) => rest,
    };
    let rest = match rest.downcast_fields(PhantomData::<ProviderLeaf>) {
        Ok(cause) => return InDomain::Provider(cause),
        Err(rest) => rest,
    };
    let rest = match rest.downcast_fields(PhantomData::<BoundLeaf>) {
        Ok(cause) => return InDomain::Bound(cause),
        Err(rest) => rest,
    };
    let rest = match rest.downcast_fields(PhantomData::<DataLeaf>) {
        Ok(cause) => return InDomain::Data(cause),
        Err(rest) => rest,
    };
    let rest = match rest.downcast_fields(PhantomData::<DispatchLeaf>) {
        Ok(cause) => return InDomain::Dispatch(cause),
        Err(rest) => rest,
    };
    let last = rest.downcast_fields(PhantomData::<ErrorLeaf>);
    InDomain::Error(last.finalize_extract_result())
}

// Property: for all causes of a domain, narrowing the leaf that the cause widens into gives the
//   cause back, under the same domain. Checked for one cause of each domain; the types hold that
//   every variant of `Leaf` has a domain.
#[test]
fn a_widened_cause_narrows_to_its_domain() {
    let causes = [
        InDomain::Field(FieldLeaf::UnderivedFields(UnderivedFields {
            names: vec!["height".to_owned(), "width".to_owned()],
            owner: "Rectangle".to_owned(),
        })),
        InDomain::Wiring(WiringLeaf::MissingDispatchEntry(MissingDispatchEntry {
            key: "Tagged<Bytes>".to_owned(),
            table: "SinkHandlers".to_owned(),
            abstract_type: None,
        })),
        InDomain::Provider(ProviderLeaf::NotAProvider(NotAProvider {
            provider: "SayBye".to_owned(),
            provider_trait: "Greeter".to_owned(),
            fix: NotAProviderFix::default(),
        })),
        InDomain::Bound(BoundLeaf::Bound(Bound {
            summary: "f64: Eq".to_owned(),
            fix: None,
        })),
        InDomain::Data(DataLeaf::VariantAlreadyExtracted(VariantAlreadyExtracted {
            name: "Circle".to_owned(),
            owner: "Shape".to_owned(),
        })),
        InDomain::Dispatch(DispatchLeaf::FieldlessVariant(FieldlessVariant {
            variant: "Empty".to_owned(),
            trait_name: "HasArea".to_owned(),
            owner: Some("Shape".to_owned()),
        })),
        InDomain::Error(ErrorLeaf::SourceWithoutErrorKind(SourceWithoutErrorKind {
            source: "ConfigError".to_owned(),
            context: "App".to_owned(),
            fix: ErrorKindFix::default(),
        })),
    ];
    for cause in causes {
        assert_eq!(narrowed(widened(cause.clone())), cause);
    }
}
