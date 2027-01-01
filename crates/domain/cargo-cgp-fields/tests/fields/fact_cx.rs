//! A fact context that answers from lists, in place of the compiler.

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_facts::{
    BorrowShapeReader, BorrowShapeReaderComponent, BoundParts, BoundPartsReader,
    BoundPartsReaderComponent, CanPrintTy, ComponentKeyReader, ComponentKeyReaderComponent,
    DefIdTypeProviderComponent, FieldBound, FieldBoundReader, FieldBoundReaderComponent,
    HasBoundPartsType, HasDefIdType, HasFieldBoundType, HasObligationType, HasTraitRefType,
    HasTyType, ItemNamer, ItemNamerComponent, LocalTypeRecognizer, LocalTypeRecognizerComponent,
    MemberNamer, MemberNamerComponent, ObligationTypeProviderComponent, OmittedLifetimeChecker,
    OmittedLifetimeCheckerComponent, OwnerImplFinder, OwnerImplFinderComponent, ProjectionResolver,
    ProjectionResolverComponent, ProviderContextReader, ProviderContextReaderComponent,
    SimilarFieldFinder, SimilarFieldFinderComponent, SymbolDecoder, SymbolDecoderComponent,
    TraitNamer, TraitNamerComponent, TraitRefTypeProviderComponent, TyPrinter, TyPrinterComponent,
    TyRenderer, TyRendererComponent, TyTypeProviderComponent,
};
use cargo_cgp_fields::{
    CanReadFieldType, CloneChecker, CloneCheckerComponent, CopiedTypeReader,
    CopiedTypeReaderComponent, DeclaredFieldFinder, DeclaredFieldFinderComponent,
    DerefTargetReader, DerefTargetReaderComponent, FieldOwnerFinder, FieldOwnerFinderComponent,
    FieldTypeReader, FieldTypeReaderComponent, HasOwnedReadType, HasRequiredAssocTypeType,
    NamedFieldsRecognizer, NamedFieldsRecognizerComponent, OwnedGetter, OwnedRead, OwnedReadReader,
    OwnedReadReaderComponent, RequiredAssocType, RequiredAssocTypeReader,
    RequiredAssocTypeReaderComponent, RequiredFieldTypeReader, RequiredFieldTypeReaderComponent,
    TupleIndexNamer, TupleIndexNamerComponent,
};
use cgp::prelude::*;

/// A type of a test's program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestTy {
    /// A type, by its name.
    Named(&'static str),
    /// The builder of the struct of the name.
    Builder(&'static str),
    /// The tag of a named field.
    Symbol(&'static str),
    /// The tag of a tuple's field.
    Index(usize),
    /// The getter that reads a field by value.
    Getter(OwnedGetter),
}

/// An obligation of a test's program: a type, a trait, and an argument of the trait. The obligation
/// of a getter has the type that it reads, and the tag for its argument. That of a provider trait
/// has the context that the provider serves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestBound {
    pub ty: TestTy,
    pub trait_name: &'static str,
    pub arg: TestTy,
    pub context: Option<TestTy>,
}

/// A program, as lists.
#[derive(Default, HasField)]
pub struct TestFactCx {
    /// The fields that a struct declares by name: the struct, the field, and its type.
    pub fields: Vec<(&'static str, &'static str, TestTy)>,
    /// The types that dereference, each with what it dereferences to.
    pub derefs: Vec<(TestTy, TestTy)>,
    /// The types that another crate defines.
    pub foreign: Vec<TestTy>,
    /// The structs with an impl of `HasField` for some field.
    pub derived: Vec<&'static str>,
    /// The types that an impl requires: the trait of the impl, the field, and its type.
    pub required: Vec<(&'static str, TestTy, TestTy)>,
    /// The types whose text leaves out a lifetime.
    pub borrowing: Vec<TestTy>,
    /// The fields that are close to another name: that name, and the field.
    pub similar: Vec<(&'static str, &'static str)>,
    /// The tuple structs, each with the number of its fields.
    pub tuples: Vec<(&'static str, usize)>,
    /// The associated types that the program settles, each with the type that it stands for. A
    /// type of another kind stands for itself.
    pub settled: Vec<(TestTy, TestTy)>,
    /// The types that a resolution leaves open.
    pub open: Vec<TestTy>,
    /// The types that implement `Clone`.
    pub cloneable: Vec<TestTy>,
    /// The provider traits.
    pub provider_traits: Vec<&'static str>,
    /// The associated types that an impl reads a field as: the trait of the impl, the field, and
    /// the type.
    pub read_as: Vec<(&'static str, TestTy, RequiredAssocType<TestFactCx>)>,
}

/// Answers each fact from the values above.
pub struct AnswerFromLists;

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
impl FieldTypeReader {
    fn field_type(
        &self,
        #[implicit] fields: &Vec<(&'static str, &'static str, TestTy)>,
        ty: Ty,
        name: &str,
    ) -> Option<Ty> {
        let mut fields = fields.iter();
        fields
            .find(|(owner, field, _)| ty == TestTy::Named(owner) && *field == name)
            .map(|&(_, _, field_ty)| field_ty)
    }
}

#[cgp_impl(AnswerFromLists)]
#[uses(CanReadFieldType)]
#[use_type(HasTyType.{Ty = TestTy})]
impl DeclaredFieldFinder {
    fn declares_field(&self, ty: Ty, name: &str) -> bool {
        self.field_type(ty, name).is_some()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl NamedFieldsRecognizer {
    fn has_named_fields(
        &self,
        #[implicit] fields: &Vec<(&'static str, &'static str, TestTy)>,
        ty: Ty,
    ) -> bool {
        fields.iter().any(|(owner, ..)| ty == TestTy::Named(owner))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl LocalTypeRecognizer {
    fn is_local_type(&self, #[implicit] foreign: &Vec<TestTy>, ty: Ty) -> bool {
        !foreign.contains(&ty)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl DerefTargetReader {
    fn deref_target(&self, #[implicit] derefs: &Vec<(TestTy, TestTy)>, ty: Ty) -> Option<Ty> {
        let mut derefs = derefs.iter();
        derefs
            .find(|(owner, _)| *owner == ty)
            .map(|&(_, target)| target)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl FieldOwnerFinder {
    fn field_owner(&self, ty: Ty) -> Ty {
        match ty {
            TestTy::Builder(target) => TestTy::Named(target),
            other => other,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl TupleIndexNamer {
    fn tuple_index_tag(
        &self,
        #[implicit] tuples: &Vec<(&'static str, usize)>,
        ty: Ty,
        name: &str,
    ) -> Option<String> {
        let mut tuples = tuples.iter();
        let (_, len) = tuples.find(|(owner, _)| ty == TestTy::Named(owner))?;
        let position: usize = name.parse().ok()?;
        (position < *len).then(|| format!("Index<{position}>"))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl OwnerImplFinder {
    fn owner_has_impl_of(
        &self,
        #[implicit] derived: &Vec<&'static str>,
        trait_did: DefId,
        owner: Ty,
    ) -> bool {
        trait_did == "HasField" && derived.iter().any(|name| owner == TestTy::Named(name))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy}, HasTraitRefType.{TraitRef = TestBound})]
impl RequiredFieldTypeReader {
    fn required_field_type(
        &self,
        #[implicit] required: &Vec<(&'static str, TestTy, TestTy)>,
        parent: TraitRef,
        bound: TraitRef,
    ) -> Option<Ty> {
        let mut required = required.iter();
        required
            .find(|(trait_name, tag, _)| *trait_name == parent.trait_name && *tag == bound.arg)
            .map(|&(_, _, ty)| ty)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl OmittedLifetimeChecker {
    fn omits_lifetime(&self, #[implicit] borrowing: &Vec<TestTy>, ty: Ty) -> bool {
        borrowing.contains(&ty)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl SimilarFieldFinder {
    fn similar_field(
        &self,
        #[implicit] similar: &Vec<(&'static str, &'static str)>,
        _owner: Ty,
        name: &str,
    ) -> Option<String> {
        let mut similar = similar.iter();
        similar
            .find(|(slip, _)| *slip == name)
            .map(|&(_, field)| field.to_owned())
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl ProjectionResolver {
    fn resolve_projection(
        &self,
        #[implicit] settled: &Vec<(TestTy, TestTy)>,
        #[implicit] open: &Vec<TestTy>,
        ty: Ty,
    ) -> Option<Ty> {
        if open.contains(&ty) {
            return None;
        }
        let found = settled.iter().find(|(alias, _)| *alias == ty);
        Some(found.map_or(ty, |&(_, resolved)| resolved))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasOwnedReadType.{open OwnedRead},
)]
impl OwnedReadReader {
    fn owned_read(&self, obligation: TraitRef) -> Option<OwnedRead> {
        let TestTy::Getter(getter) = obligation.ty else {
            return None;
        };
        (obligation.trait_name == "ValueGetter").then_some(OwnedRead {
            getter,
            context: obligation.context?,
            tag: obligation.arg,
        })
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy}, HasObligationType.{Obligation = TestBound})]
impl CopiedTypeReader {
    fn copied_type(&self, #[implicit] open: &Vec<TestTy>, clause: Obligation) -> Option<Ty> {
        (clause.trait_name == "Copy" && !open.contains(&clause.ty)).then_some(clause.ty)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl CloneChecker {
    fn is_clone(&self, #[implicit] cloneable: &Vec<TestTy>, ty: Ty) -> bool {
        cloneable.contains(&ty)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl BorrowShapeReader {
    fn borrow_shape(&self, ty: Ty) -> BorrowShape {
        if ty == TestTy::Named("String") {
            BorrowShape::Str
        } else {
            BorrowShape::Ref
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[uses(CanPrintTy)]
#[use_type(HasTyType.{Ty = TestTy})]
impl TyRenderer {
    fn render_ty(&self, ty: Ty) -> String {
        self.print_ty(ty)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasBoundPartsType.{open BoundParts},
)]
impl BoundPartsReader {
    fn bound_parts(&self, bound: TraitRef) -> BoundParts {
        BoundParts {
            trait_did: bound.trait_name,
            owner: bound.ty,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl ComponentKeyReader {
    fn component_key_of(
        &self,
        #[implicit] provider_traits: &Vec<&'static str>,
        trait_did: DefId,
    ) -> Option<Ty> {
        provider_traits
            .contains(&trait_did)
            .then_some(TestTy::Named("Key"))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy}, HasTraitRefType.{TraitRef = TestBound})]
impl ProviderContextReader {
    fn provider_context(&self, bound: TraitRef) -> Option<Ty> {
        bound.context
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasRequiredAssocTypeType.{open RequiredAssocType},
)]
impl RequiredAssocTypeReader {
    fn required_assoc_type(
        &self,
        #[implicit] read_as: &Vec<(&'static str, TestTy, RequiredAssocType)>,
        parent: TraitRef,
        read: TraitRef,
    ) -> Option<RequiredAssocType> {
        let mut read_as = read_as.iter();
        read_as
            .find(|(trait_name, tag, _)| *trait_name == parent.trait_name && *tag == read.arg)
            .map(|(_, _, ty)| ty.clone())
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
impl TraitNamer {
    fn trait_name(&self, trait_did: DefId) -> String {
        trait_did.to_owned()
    }
}

delegate_components! {
    TestFactCx {
        namespace DefaultNamespace;

        @cargo_cgp.facts.types.ObligationTypeProviderComponent: UseType<TestBound>,
        @cargo_cgp.facts.types.DefIdTypeProviderComponent: UseType<&'static str>,
        @cargo_cgp.facts.types.TyTypeProviderComponent: UseType<TestTy>,
        @cargo_cgp.facts.types.TraitRefTypeProviderComponent: UseType<TestBound>,
        @cargo_cgp.fields: AnswerFromLists,
        [
            BoundPartsReaderComponent,
            ComponentKeyReaderComponent,
            ProviderContextReaderComponent,
            FieldBoundReaderComponent,
            SymbolDecoderComponent,
            MemberNamerComponent,
            TyPrinterComponent,
            OwnerImplFinderComponent,
            LocalTypeRecognizerComponent,
            OmittedLifetimeCheckerComponent,
            SimilarFieldFinderComponent,
            ProjectionResolverComponent,
            BorrowShapeReaderComponent,
            TyRendererComponent,
            ItemNamerComponent,
            TraitNamerComponent,
        ]: AnswerFromLists,
    }
}
