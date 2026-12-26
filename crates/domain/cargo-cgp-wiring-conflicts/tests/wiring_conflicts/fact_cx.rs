//! A fact context that answers from lists, in place of the compiler.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{
    ByteRangeReader, ByteRangeReaderComponent, DefIdTypeProviderComponent, HasDefIdType,
    HasSpanType, HasTyType, ItemNamer, ItemNamerComponent, OwnNameKeyDescriber,
    OwnNameKeyDescriberComponent, SpanTypeProviderComponent, TyTypeProviderComponent,
};
use cargo_cgp_wiring_conflicts::{
    CgpMacroSpanRecognizer, CgpMacroSpanRecognizerComponent, HasOrphanCandidateType,
    MacroCallComparer, MacroCallComparerComponent, OrphanCandidate, OrphanCandidateLister,
    OrphanCandidateListerComponent, OrphanTrigger, OrphanTriggerReader,
    OrphanTriggerReaderComponent,
};
use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

/// A place in the source, whether a CGP macro generated it, and the call of the program's macro
/// that it comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestSpan {
    pub range: ByteRange,
    pub from_cgp_macro: bool,
    /// The call by its number, or 0 for none.
    pub call: u32,
}

/// The bytes from `lo` to `hi`.
pub fn bytes(lo: u32, hi: u32) -> ByteRange {
    ByteRange { lo, hi }
}

/// A path with a segment that `Path!` cannot write, which has no wording.
pub const UNWORDED_KEY: &str = "@app.?";
/// A key that is a type parameter, which a namespace join has.
pub const BLANKET_KEY: &str = "T";
/// An impl that a re-opened namespace generated. Every other impl is a registration's.
pub const REOPENING_IMPL: &str = "reopening";

/// A program with `candidates` as its rejected registrations. A definition and a type are their own
/// names.
#[derive(Clone, Default, HasField)]
pub struct TestFactCx {
    pub candidates: Vec<OrphanCandidate<TestFactCx>>,
    /// The impls that a call of the program's macro writes, each with the number of the call. The
    /// others come from none.
    pub calls: Vec<(&'static str, u32)>,
}

/// Answers each fact from the values above.
pub struct AnswerFromLists;

#[cgp_impl(AnswerFromLists)]
#[use_type(HasOrphanCandidateType.{open OrphanCandidate})]
impl OrphanCandidateLister {
    fn orphan_candidates(
        &self,
        #[implicit] candidates: &Vec<OrphanCandidate>,
    ) -> Vec<OrphanCandidate> {
        candidates.clone()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasSpanType.{Span = TestSpan})]
impl ByteRangeReader {
    fn byte_range(span: Span) -> ByteRange {
        span.range
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasSpanType.{Span = TestSpan})]
impl CgpMacroSpanRecognizer {
    fn is_from_cgp_macro(&self, span: Span) -> bool {
        span.from_cgp_macro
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
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl OwnNameKeyDescriber {
    fn describe_key_by_own_name(&self, key: Ty, _impl_did: DefId) -> Option<WiringKey> {
        match key {
            UNWORDED_KEY => None,
            BLANKET_KEY => Some(WiringKey::Blanket("AppNamespace".to_owned())),
            _ => Some(WiringKey::Component(key.to_owned())),
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl OrphanTriggerReader {
    fn orphan_trigger(&self, impl_did: DefId) -> OrphanTrigger {
        if impl_did == REOPENING_IMPL {
            OrphanTrigger::Reopen
        } else {
            OrphanTrigger::Register
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasSpanType.{Span = TestSpan})]
impl MacroCallComparer {
    fn is_of_same_call(
        &self,
        #[implicit] calls: &Vec<(&'static str, u32)>,
        impl_did: DefId,
        span: Span,
    ) -> bool {
        let call = calls.iter().find(|(of, _)| *of == impl_did);
        call.map_or(0, |(_, call)| *call) == span.call
    }
}

delegate_components! {
    TestFactCx {
        DefIdTypeProviderComponent: UseType<&'static str>,
        TyTypeProviderComponent: UseType<&'static str>,
        SpanTypeProviderComponent: UseType<TestSpan>,
        [
            OrphanCandidateListerComponent,
            ByteRangeReaderComponent,
            CgpMacroSpanRecognizerComponent,
            ItemNamerComponent,
            OwnNameKeyDescriberComponent,
            OrphanTriggerReaderComponent,
            MacroCallComparerComponent,
        ]: AnswerFromLists,
    }
}

/// A registration of `key` into `AppNamespace`, whose impl is spanned on `range`.
pub fn registration(key: &'static str, range: ByteRange) -> OrphanCandidate<TestFactCx> {
    OrphanCandidate::<TestFactCx> {
        impl_did: "registering",
        trait_did: "AppNamespace",
        key,
        range,
    }
}
