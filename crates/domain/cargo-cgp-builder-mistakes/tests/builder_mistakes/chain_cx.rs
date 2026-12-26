//! A program with composites, given as lists, in place of the compiler.

use cargo_cgp_builder_mistakes::{
    CompositeImplRecognizer, CompositeImplRecognizerComponent, OutputBoundLister,
    OutputBoundListerComponent,
};
use cargo_cgp_facts::{
    BodyCall, BodyCallLister, BodyCallListerComponent, BuilderStepMethodNamer,
    BuilderStepMethodNamerComponent, CallTypeProviderComponent, DefIdTypeProviderComponent,
    HasBodyCallTypes, HasDefIdType, HasImplHeaderType, HasSpanType, HasTyType, ImplHeader,
    ImplHeaderReader, ImplHeaderReaderComponent, LifetimeTyPrinter, LifetimeTyPrinterComponent,
    SpanTypeProviderComponent, TyTypeProviderComponent,
};
use cgp::prelude::*;

/// A trait of the program.
#[derive(Debug, Clone, Copy)]
pub struct Trait {
    pub path: &'static str,
    /// Its method.
    pub method: &'static str,
    /// Whether it is a builder step.
    pub is_step: bool,
}

/// A bound of an impl on an associated type: the impl, the trait that declares the type, the type
/// that the bound is on, and the type that it sets.
pub type OutputBound = (&'static str, &'static str, &'static str, &'static str);

/// What the compiler says of a program. A place is its name, a definition its path, a call its
/// number, and a type its text.
#[derive(Clone, HasField)]
pub struct ProgramCx {
    /// The calls, each with the place of the function's name.
    pub calls: Vec<(&'static str, BodyCall<ProgramCx>)>,
    /// The impls that `#[cgp_builder]` wrote.
    pub composites: Vec<&'static str>,
    pub traits: Vec<Trait>,
    pub bounds: Vec<OutputBound>,
}

/// The caret of the test programs, on a call's name.
pub const CARET: &str = "the call";

/// The impl of the composite that the test programs hold.
pub const COMPOSITE: &str = "impl BuildApp";

/// The call `call` at the caret of the method `function`, in the impl `impl_did`.
pub fn call_in(
    impl_did: &'static str,
    call: usize,
    function: &str,
) -> (&'static str, BodyCall<ProgramCx>) {
    let found = BodyCall::<ProgramCx> {
        call,
        function: function.to_owned(),
        qualifier: None,
        impl_did: Some(impl_did),
    };
    (CARET, found)
}

/// The builder step `path`, whose method is `method`.
pub fn step(path: &'static str, method: &'static str) -> Trait {
    Trait {
        path,
        method,
        is_step: true,
    }
}

/// A composite that declares the steps `BuildConfig`, `BuildDatabase`, and `BuildCache`, in this
/// order, and calls the second one first.
pub fn shop() -> ProgramCx {
    ProgramCx {
        calls: vec![call_in(COMPOSITE, 1, "build_database")],
        composites: vec![COMPOSITE],
        traits: vec![
            step("shop::BuildConfig", "build_config"),
            step("shop::BuildDatabase", "build_database"),
            step("shop::BuildCache", "build_cache"),
        ],
        bounds: vec![
            (COMPOSITE, "shop::BuildConfig", "Self", "WithConfig"),
            (
                COMPOSITE,
                "shop::BuildDatabase",
                "WithConfig",
                "WithDatabase",
            ),
            (COMPOSITE, "shop::BuildCache", "WithDatabase", "Built"),
        ],
    }
}

/// Answers each fact from the lists.
pub struct AnswerFromProgram;

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasSpanType.{Span = &'static str}, HasBodyCallTypes.{open BodyCall})]
impl BodyCallLister {
    fn body_calls_at(
        &self,
        #[implicit] calls: &Vec<(&'static str, BodyCall)>,
        caret: Span,
    ) -> Vec<BodyCall> {
        let at_caret = calls.iter().filter(|(place, _)| *place == caret);
        at_caret.map(|(_, call)| call.clone()).collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl CompositeImplRecognizer {
    fn is_composite_impl(
        &self,
        #[implicit] composites: &Vec<&'static str>,
        impl_did: DefId,
    ) -> bool {
        composites.contains(&impl_did)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl BuilderStepMethodNamer {
    fn builder_step_method(
        &self,
        #[implicit] traits: &Vec<Trait>,
        trait_did: DefId,
    ) -> Option<String> {
        let mut steps = traits.iter().filter(|declared| declared.is_step);
        let found = steps.find(|declared| declared.path == trait_did)?;
        Some(found.method.to_owned())
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl OutputBoundLister {
    fn output_bounds(
        &self,
        #[implicit] bounds: &Vec<OutputBound>,
        impl_did: DefId,
    ) -> Vec<(DefId, Ty, Ty)> {
        let of_impl = bounds.iter().filter(|(of, ..)| *of == impl_did);
        of_impl
            .map(|(_, trait_did, on, set)| (*trait_did, *on, *set))
            .collect()
    }
}

/// Every impl of the test programs is for `Self`.
#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = &'static str},
    HasImplHeaderType.{open ImplHeader},
)]
impl ImplHeaderReader {
    fn impl_header(&self, _impl_did: DefId) -> ImplHeader {
        ImplHeader {
            trait_did: "shop::BuildApp",
            self_type: "Self",
            first_argument: None,
        }
    }
}

/// Marks the text, so a test sees which printing the decision asks for.
#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl LifetimeTyPrinter {
    fn print_ty_with_lifetimes(&self, ty: Ty) -> String {
        format!("printed {ty}")
    }
}

delegate_components! {
    ProgramCx {
        [
            SpanTypeProviderComponent,
            DefIdTypeProviderComponent,
            TyTypeProviderComponent,
        ]: UseType<&'static str>,
        CallTypeProviderComponent: UseType<usize>,
        [
            BodyCallListerComponent,
            CompositeImplRecognizerComponent,
            BuilderStepMethodNamerComponent,
            OutputBoundListerComponent,
            ImplHeaderReaderComponent,
            LifetimeTyPrinterComponent,
        ]: AnswerFromProgram,
    }
}
