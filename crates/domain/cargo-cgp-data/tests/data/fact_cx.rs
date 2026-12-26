//! A fact context that answers from lists, in place of the compiler.

use cargo_cgp_data::{
    DataBound, DataBoundReader, DataBoundReaderComponent, DataCall, DataOperation, FieldStepLister,
    FieldStepListerComponent, HasDataBoundType, HasDataCallType, OnlyMethodNamer,
    OnlyMethodNamerComponent, OptionalConversionFinder, OptionalConversionFinderComponent,
    PartialCounterpartFinder, PartialCounterpartFinderComponent, RequiredStateReader,
    RequiredStateReaderComponent, SimilarVariantFinder, SimilarVariantFinderComponent,
};
use cargo_cgp_facts::{
    DataDeriveNamer, DataDeriveNamerComponent, DefIdTypeProviderComponent, DeriveChecker,
    DeriveCheckerComponent, FieldBound, FieldBoundReader, FieldBoundReaderComponent, HasDefIdType,
    HasFieldBoundType, HasObligationType, HasProjectionMismatchType, HasTraitRefType, HasTyType,
    HoldsChecker, HoldsCheckerComponent, ImportPathFinder, ImportPathFinderComponent, ItemNamer,
    ItemNamerComponent, MemberNamer, MemberNamerComponent, ObligationTypeProviderComponent,
    OwnerImplFinder, OwnerImplFinderComponent, ProjectionMismatch, ProjectionResolver,
    ProjectionResolverComponent, SimilarFieldFinder, SimilarFieldFinderComponent, SymbolDecoder,
    SymbolDecoderComponent, TraitRefTypeProviderComponent, TyPrinter, TyPrinterComponent,
    TyTypeProviderComponent,
};
use cargo_cgp_partial::{
    HasPartialReadType, Marker, PartialKind, PartialMembers, PartialRead, PartialReader,
    PartialReaderComponent,
};
use cgp::prelude::*;

/// A type of a test's program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestTy {
    /// A type, by its name.
    Named(&'static str),
    /// The partial value of the kind over the struct or enum of the name.
    Partial(PartialKind, &'static str),
    /// The tag of a named field or of a variant.
    Symbol(&'static str),
    /// The tag of a tuple's field.
    Index(usize),
    /// The marker of a state.
    State(Marker),
}

/// An obligation of a test's program: a type, a trait, and an argument of the trait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestBound {
    pub ty: TestTy,
    pub trait_name: &'static str,
    pub arg: TestTy,
}

/// The obligation that `ty` implements `trait_name` for `arg`.
pub fn bound(ty: TestTy, trait_name: &'static str, arg: TestTy) -> TestBound {
    TestBound {
        ty,
        trait_name,
        arg,
    }
}

/// The mismatch of the associated type `assoc` of `bound`, which has to be `expected`.
pub fn mismatch(
    bound: TestBound,
    assoc: &'static str,
    expected: TestTy,
) -> ProjectionMismatch<TestFactCx> {
    ProjectionMismatch::<TestFactCx> {
        trait_ref: bound,
        trait_did: bound.trait_name,
        owner: bound.ty,
        assoc_did: assoc,
        alias: bound.arg,
        expected,
    }
}

/// A program, as lists.
#[derive(Default, HasField)]
pub struct TestFactCx {
    /// The members of every partial value, each with its state.
    pub members: Vec<(&'static str, Marker)>,
    /// The builder steps: the struct, the field, and the method.
    pub steps: Vec<(&'static str, &'static str, &'static str)>,
    /// The names that are close to another one: the struct or enum, that name, and the close one.
    pub similar: Vec<(&'static str, &'static str, &'static str)>,
    /// The derives that a type can gain.
    pub derivable: Vec<(&'static str, &'static str)>,
    /// The impls that are written for a type: the trait and the type.
    pub impls: Vec<(&'static str, &'static str)>,
    /// The traits whose requirements hold.
    pub holding: Vec<&'static str>,
    /// The traits that are not called by one method.
    pub without_method: Vec<&'static str>,
    /// The payload of each variant, by its tag.
    pub payloads: Vec<(TestTy, TestTy)>,
}

/// Answers each fact from the values above.
pub struct AnswerFromLists;

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasDataBoundType.{open DataBound, open DataOperation},
)]
impl DataBoundReader {
    fn data_bound(&self, bound: TraitRef) -> Option<DataBound> {
        let operation = match bound.trait_name {
            "UpdateField" => DataOperation::UpdateField(bound.arg),
            "FinalizeBuild" => DataOperation::FinalizeBuild,
            "ExtractField" => DataOperation::ExtractField(bound.arg),
            "FinalizeExtract" => DataOperation::FinalizeExtract,
            "FromVariant" => DataOperation::FromVariant(bound.arg),
            "Clone" => return None,
            _ => DataOperation::Other,
        };
        Some(DataBound {
            trait_did: bound.trait_name,
            owner: bound.ty,
            operation,
        })
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy}, HasPartialReadType.{open PartialRead})]
impl PartialReader {
    fn read_partial(
        &self,
        #[implicit] members: &Vec<(&'static str, Marker)>,
        ty: Ty,
    ) -> Option<PartialRead> {
        let TestTy::Partial(kind, target) = ty else {
            return None;
        };
        let members = members
            .iter()
            .map(|&(name, state)| (name.to_owned(), state));
        Some(PartialRead {
            kind,
            target: TestTy::Named(target),
            members: PartialMembers(members.collect()),
        })
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasFieldBoundType.{open FieldBound},
)]
impl FieldBoundReader {
    fn field_bound(&self, bound: TraitRef) -> Option<FieldBound> {
        (bound.trait_name == "HasField").then_some(FieldBound {
            trait_did: bound.trait_name,
            owner: bound.ty,
            tag: bound.arg,
        })
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl SymbolDecoder {
    fn decode_symbol(&self, ty: Ty) -> Option<String> {
        match ty {
            TestTy::Symbol(name) => Some(name.to_owned()),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl MemberNamer {
    fn member_name(&self, tag: Ty) -> Option<String> {
        match tag {
            TestTy::Symbol(name) => Some(name.to_owned()),
            TestTy::Index(position) => Some(position.to_string()),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasProjectionMismatchType.{open ProjectionMismatch},
)]
impl RequiredStateReader {
    fn required_state(&self, mismatch: &ProjectionMismatch) -> Option<Marker> {
        match (mismatch.assoc_did, mismatch.expected) {
            ("Mapper", TestTy::State(state)) => Some(state),
            ("Mapper", _) => Some(Marker::Other),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl TyPrinter {
    fn print_ty(&self, ty: Ty) -> String {
        match ty {
            TestTy::Named(name) => name.to_owned(),
            other => format!("{other:?}"),
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl FieldStepLister {
    fn field_steps(
        &self,
        #[implicit] steps: &Vec<(&'static str, &'static str, &'static str)>,
        target: Ty,
        name: &str,
    ) -> Vec<String> {
        let steps = steps.iter();
        steps
            .filter(|(owner, field, _)| target == TestTy::Named(owner) && *field == name)
            .map(|&(_, _, method)| method.to_owned())
            .collect()
    }
}

/// The name that `similar` gives for `name` on `owner`.
fn close_name(
    similar: &[(&'static str, &'static str, &'static str)],
    owner: TestTy,
    name: &str,
) -> Option<String> {
    similar
        .iter()
        .find(|(ty, slip, _)| owner == TestTy::Named(ty) && *slip == name)
        .map(|&(_, _, close)| close.to_owned())
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl SimilarFieldFinder {
    fn similar_field(
        &self,
        #[implicit] similar: &Vec<(&'static str, &'static str, &'static str)>,
        owner: Ty,
        name: &str,
    ) -> Option<String> {
        close_name(similar, owner, name)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl SimilarVariantFinder {
    fn similar_variant(
        &self,
        #[implicit] similar: &Vec<(&'static str, &'static str, &'static str)>,
        owner: Ty,
        name: &str,
    ) -> Option<String> {
        close_name(similar, owner, name)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl DataDeriveNamer {
    fn data_derive(&self, trait_did: DefId) -> Option<&'static str> {
        match trait_did {
            "HasFields" => Some("HasFields"),
            "HasExtractor" => Some("ExtractField"),
            "FromVariant" => Some("FromVariant"),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl DeriveChecker {
    fn derive_applies(
        &self,
        #[implicit] derivable: &Vec<(&'static str, &'static str)>,
        ty: Ty,
        derive: &str,
    ) -> bool {
        let mut derivable = derivable.iter();
        derivable.any(|(owner, found)| ty == TestTy::Named(owner) && *found == derive)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl OwnerImplFinder {
    fn owner_has_impl_of(
        &self,
        #[implicit] impls: &Vec<(&'static str, &'static str)>,
        trait_did: DefId,
        owner: Ty,
    ) -> bool {
        let mut impls = impls.iter();
        impls.any(|(found, ty)| *found == trait_did && owner == TestTy::Named(ty))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl ProjectionResolver {
    fn resolve_projection(
        &self,
        #[implicit] payloads: &Vec<(TestTy, TestTy)>,
        ty: Ty,
    ) -> Option<Ty> {
        let mut payloads = payloads.iter();
        payloads.find(|(tag, _)| *tag == ty).map(|&(_, ty)| ty)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasObligationType.{Obligation = TestBound})]
impl HoldsChecker {
    fn holds(&self, #[implicit] holding: &Vec<&'static str>, obligation: Obligation) -> bool {
        holding.contains(&obligation.trait_name)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl OnlyMethodNamer {
    fn only_method(
        &self,
        #[implicit] without_method: &Vec<&'static str>,
        trait_did: DefId,
    ) -> Option<String> {
        if without_method.contains(&trait_did) {
            return None;
        }
        let method = match trait_did {
            "FinalizeBuild" => "finalize_build",
            "ToOptional" => "to_optional",
            "CanDowncast" => "downcast",
            "CanDowncastFields" => "downcast_fields",
            _ => return None,
        };
        Some(method.to_owned())
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ItemNamer {
    fn item_name(&self, item: DefId) -> String {
        item.to_owned()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ImportPathFinder {
    fn import_path(&self, item: DefId) -> Option<String> {
        Some(format!("cgp::{item}"))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasObligationType.{Obligation = TestBound},
    HasDataCallType.{open DataCall},
)]
impl OptionalConversionFinder {
    fn optional_conversion(&self, builder: Ty) -> Option<DataCall> {
        Some(DataCall {
            trait_did: "ToOptional",
            obligation: bound(builder, "ToOptional", builder),
        })
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTraitRefType.{TraitRef = TestBound},
    HasObligationType.{Obligation = TestBound},
    HasDataCallType.{open DataCall},
)]
impl PartialCounterpartFinder {
    fn partial_counterpart(&self, called: TraitRef) -> Option<DataCall> {
        (called.trait_name == "CanDowncast").then_some(DataCall {
            trait_did: "CanDowncastFields",
            obligation: TestBound {
                trait_name: "CanDowncastFields",
                ..called
            },
        })
    }
}

delegate_components! {
    TestFactCx {
        DefIdTypeProviderComponent: UseType<&'static str>,
        TyTypeProviderComponent: UseType<TestTy>,
        TraitRefTypeProviderComponent: UseType<TestBound>,
        ObligationTypeProviderComponent: UseType<TestBound>,
        [
            DataBoundReaderComponent,
            FieldBoundReaderComponent,
            SymbolDecoderComponent,
            PartialReaderComponent,
            MemberNamerComponent,
            RequiredStateReaderComponent,
            TyPrinterComponent,
            FieldStepListerComponent,
            SimilarFieldFinderComponent,
            SimilarVariantFinderComponent,
            DataDeriveNamerComponent,
            DeriveCheckerComponent,
            OwnerImplFinderComponent,
            ProjectionResolverComponent,
            HoldsCheckerComponent,
            OnlyMethodNamerComponent,
            ItemNamerComponent,
            ImportPathFinderComponent,
            OptionalConversionFinderComponent,
            PartialCounterpartFinderComponent,
        ]: AnswerFromLists,
    }
}
