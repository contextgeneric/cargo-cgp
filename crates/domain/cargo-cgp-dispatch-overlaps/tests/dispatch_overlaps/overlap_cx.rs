//! A program with conflicting impls, given as a list, in place of the compiler.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_dispatch::{AutoDispatchRecognizer, AutoDispatchRecognizerComponent};
use cargo_cgp_dispatch_overlaps::{
    AutoDispatchImplRecognizer, AutoDispatchImplRecognizerComponent, BuiltInTypeRecognizer,
    BuiltInTypeRecognizerComponent,
};
use cargo_cgp_facts::{
    ByteRangeReader, ByteRangeReaderComponent, DefIdTypeProviderComponent, HasDefIdType,
    HasLocalImplType, HasSpanType, HasTyType, ItemNamer, ItemNamerComponent, LocalImpl,
    LocalImplLister, LocalImplListerComponent, LocalTypeRecognizer, LocalTypeRecognizerComponent,
    NilRecognizer, NilRecognizerComponent, OwnNameTyPrinter, OwnNameTyPrinterComponent,
    ParamRecognizer, ParamRecognizerComponent, SpanTypeProviderComponent, TyTypeProviderComponent,
    TypeNamer, TypeNamerComponent,
};
use cgp::prelude::*;

/// An impl of the program, at the place where the compiler puts its caret.
#[derive(Debug, Clone, Copy)]
pub struct PlacedImpl {
    /// The name of the impl, by which the program tells it from the others.
    pub impl_did: &'static str,
    /// The first byte of its place, which two impls that a macro writes can share.
    pub place: u32,
    /// The path of its trait.
    pub trait_did: &'static str,
    /// The type that it is for.
    pub self_ty: &'static str,
    /// Whether `#[cgp_auto_dispatch]` wrote it.
    pub is_macros: bool,
}

/// What the compiler says of a program. A type is the path that it is written by. One without a
/// path is no struct, enum, or union: a lowercase one is built in, and an uppercase one is a type
/// parameter. One that starts with `<` is an associated type. The program's own crate is `shop`.
#[derive(Clone, HasField)]
pub struct OverlapCx {
    /// The impls of the program's own crate.
    pub impls: Vec<PlacedImpl>,
}

/// The macro's blanket impl of `shop::HasArea`, at the trait's name.
pub const BLANKET: PlacedImpl = PlacedImpl {
    impl_did: "the macro's impl",
    place: 10,
    trait_did: "shop::HasArea",
    self_ty: "__Variants__",
    is_macros: true,
};

/// An impl of `shop::HasArea` for `self_ty` that the program writes, at a place of its own.
pub fn written(self_ty: &'static str) -> PlacedImpl {
    PlacedImpl {
        impl_did: "the program's impl",
        place: 20,
        trait_did: "shop::HasArea",
        self_ty,
        is_macros: false,
    }
}

/// Answers each fact from the list.
pub struct AnswerFromProgram;

/// The span of an impl is the first byte of its place.
#[cgp_impl(AnswerFromProgram)]
#[use_type(HasSpanType.{Span = u32})]
impl ByteRangeReader {
    fn byte_range(span: Span) -> ByteRange {
        ByteRange {
            lo: span,
            hi: span + 5,
        }
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = &'static str},
    HasLocalImplType.{open LocalImpl},
)]
impl LocalImplLister {
    fn local_impls_at(
        &self,
        #[implicit] impls: &Vec<PlacedImpl>,
        range: ByteRange,
    ) -> Vec<LocalImpl> {
        let there = impls.iter().filter(|found| {
            range
                == ByteRange {
                    lo: found.place,
                    hi: found.place + 5,
                }
        });
        there
            .map(|found| LocalImpl {
                impl_did: found.impl_did,
                trait_did: found.trait_did,
                self_ty: found.self_ty,
            })
            .collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl AutoDispatchImplRecognizer {
    fn is_auto_dispatch_impl(&self, #[implicit] impls: &Vec<PlacedImpl>, impl_did: DefId) -> bool {
        impls
            .iter()
            .any(|found| found.impl_did == impl_did && found.is_macros)
    }
}

/// The traits of the crate `shapes` are dispatched, and so is one that the macro has an impl of.
#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl AutoDispatchRecognizer {
    fn is_auto_dispatch_trait(
        &self,
        #[implicit] impls: &Vec<PlacedImpl>,
        trait_did: DefId,
    ) -> bool {
        let mut of_macro = impls.iter().filter(|found| found.is_macros);
        trait_did.starts_with("shapes::") || of_macro.any(|found| found.trait_did == trait_did)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl BuiltInTypeRecognizer {
    fn is_built_in_type(&self, ty: Ty) -> bool {
        !ty.contains("::") && !ty.starts_with(|first: char| first.is_uppercase())
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl ParamRecognizer {
    fn is_type_param(&self, ty: Ty) -> bool {
        is_param(ty)
    }

    fn holds_param(&self, ty: Ty) -> bool {
        is_param(ty)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ItemNamer {
    fn item_name(&self, item: DefId) -> String {
        own_name(item)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl TypeNamer {
    fn type_name(&self, ty: Ty) -> Option<String> {
        (ty.contains("::") && !ty.starts_with('<')).then(|| own_name(ty))
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl NilRecognizer {
    fn is_nil(&self, ty: Ty) -> bool {
        ty == "cgp::Nil"
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl LocalTypeRecognizer {
    fn is_local_type(&self, ty: Ty) -> bool {
        ty.starts_with("shop::")
    }
}

/// Marks the text, so a test sees that the type is printed for a message.
#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl OwnNameTyPrinter {
    fn print_ty_by_own_name(&self, ty: Ty) -> String {
        format!("printed {}", own_name(ty))
    }
}

/// Whether the type `ty` is a type parameter.
fn is_param(ty: &str) -> bool {
    !ty.contains("::") && ty.starts_with(|first: char| first.is_uppercase())
}

/// The last segment of a path.
fn own_name(path: &str) -> String {
    let (_, name) = path.rsplit_once("::").unwrap_or(("", path));
    name.to_owned()
}

delegate_components! {
    OverlapCx {
        namespace DefaultNamespace;

        @cargo_cgp.facts.types.SpanTypeProviderComponent: UseType<u32>,
        @cargo_cgp.facts.types.DefIdTypeProviderComponent: UseType<&'static str>,
        @cargo_cgp.facts.types.TyTypeProviderComponent: UseType<&'static str>,
        @cargo_cgp.dispatch: AnswerFromProgram,
        [
            ByteRangeReaderComponent,
            LocalImplListerComponent,
            AutoDispatchImplRecognizerComponent,
            BuiltInTypeRecognizerComponent,
            ParamRecognizerComponent,
            ItemNamerComponent,
            TypeNamerComponent,
            NilRecognizerComponent,
            LocalTypeRecognizerComponent,
            OwnNameTyPrinterComponent,
        ]: AnswerFromProgram,
    }
}
