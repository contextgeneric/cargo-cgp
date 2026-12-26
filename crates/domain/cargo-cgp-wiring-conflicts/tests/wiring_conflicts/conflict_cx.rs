//! A program with conflicting impls, given as lists, in place of the compiler.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{
    ByteRangeReader, ByteRangeReaderComponent, ComponentParamsReader,
    ComponentParamsReaderComponent, DefIdTypeProviderComponent, DelegateReader,
    DelegateReaderComponent, HasDefIdType, HasLocalImplType, HasSpanType, HasTyType,
    HasWiringEntryType, JoinedDelegateReader, JoinedDelegateReaderComponent, KeyDescriber,
    KeyDescriberComponent, LocalImpl, LocalImplLister, LocalImplListerComponent,
    NamespaceRecognizer, NamespaceRecognizerComponent, ParamRecognizer, ParamRecognizerComponent,
    RedirectReader, RedirectReaderComponent, SpanTypeProviderComponent, TyPrinter,
    TyPrinterComponent, TyTypeProviderComponent, WiringEntry, WiringEntryLister,
    WiringEntryListerComponent,
};
use cargo_cgp_wiring_conflicts::{
    ConflictSide, HasConflictSideType, ImplOverlapRecognizer, ImplOverlapRecognizerComponent,
    KeyComparer, KeyComparerComponent, MacroCallComparer, MacroCallComparerComponent,
    NamespaceDescriber, NamespaceDescriberComponent, ProviderMarkerRecognizer,
    ProviderMarkerRecognizerComponent,
};
use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

use crate::wiring_conflicts::fact_cx::TestSpan;

/// The key of an entry for every key, a type parameter of its impl. It reads as the trait that
/// bounds it, which [`ConflictCx::bounds`] gives.
pub const EVERY_KEY: &str = "T";
/// A path with a segment that `Path!` cannot write, which has no wording.
pub const UNWORDED_KEY: &str = "@app.?";
/// A component with one type parameter, `Shape`.
pub const AREA: &str = "AreaCalculatorComponent";

/// The impls of a program, and what the compiler says of them. A definition and a type are their
/// own names. A type that starts with `@` is a path as a key, and a redirect to that path as what
/// an entry maps its key to.
#[derive(Clone, Default, HasField)]
pub struct ConflictCx {
    /// Each trait impl, with the place that it is spanned on.
    pub impls: Vec<(LocalImpl<ConflictCx>, ByteRange)>,
    /// The entries of the wiring tables.
    pub entries: Vec<WiringEntry<ConflictCx>>,
    /// What each entry maps its key to, by its impl.
    pub delegates: Vec<(&'static str, &'static str)>,
    /// The trait that bounds the key of each entry for every key, by its impl.
    pub bounds: Vec<(&'static str, &'static str)>,
    /// What each entry for every key maps one key to, by its impl and the key.
    pub joined: Vec<(&'static str, &'static str, &'static str)>,
    /// The entries whose key covers another entry's, by the two impls, the covering one first.
    pub covering: Vec<(&'static str, &'static str)>,
    /// The key that two entries share, by the two impls, the earlier one first.
    pub shared: Vec<(&'static str, &'static str, &'static str)>,
    /// The impls that do not overlap, by the two, in either order. Any others do.
    pub apart: Vec<(&'static str, &'static str)>,
    /// The impls that a call of the program's macro writes, each with the number of the call. The
    /// others come from none.
    pub calls: Vec<(&'static str, u32)>,
}

impl ConflictCx {
    /// Add an impl of `trait_did` for `self_ty` at `range`.
    pub fn with_impl(
        mut self,
        impl_did: &'static str,
        trait_did: &'static str,
        self_ty: &'static str,
        range: ByteRange,
    ) -> Self {
        let local_impl = LocalImpl::<ConflictCx> {
            impl_did,
            trait_did,
            self_ty,
        };
        self.impls.push((local_impl, range));
        self
    }

    /// Add the entry `impl_did` of `table`, which maps `key` to `delegate`, at `range`.
    pub fn with_entry(
        mut self,
        impl_did: &'static str,
        table: &'static str,
        (key, delegate): (&'static str, &'static str),
        range: ByteRange,
    ) -> Self {
        self.entries.push(WiringEntry::<ConflictCx> {
            impl_did,
            table,
            key,
        });
        self.delegates.push((impl_did, delegate));
        self.with_impl(impl_did, "DelegateComponent", table, range)
    }

    /// Add the entry `impl_did` of `namespace`, which maps `key` to `delegate`, at `range`.
    pub fn with_registration(
        mut self,
        impl_did: &'static str,
        namespace: &'static str,
        (key, delegate): (&'static str, &'static str),
        range: ByteRange,
    ) -> Self {
        self.delegates.push((impl_did, delegate));
        self.with_impl(impl_did, namespace, key, range)
    }
}

/// Answers each fact from the lists above, and from the form of a name.
pub struct AnswerFromProgram;

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasSpanType.{Span = TestSpan})]
impl ByteRangeReader {
    fn byte_range(span: Span) -> ByteRange {
        span.range
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasLocalImplType.{open LocalImpl})]
impl LocalImplLister {
    fn local_impls_at(
        &self,
        #[implicit] impls: &Vec<(LocalImpl, ByteRange)>,
        range: ByteRange,
    ) -> Vec<LocalImpl> {
        let at_range = impls.iter().filter(|(_, place)| *place == range);
        at_range.map(|(found, _)| *found).collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.Ty, HasWiringEntryType.{open WiringEntry})]
impl WiringEntryLister {
    fn wiring_entries(
        &self,
        #[implicit] entries: &Vec<WiringEntry>,
        table: Ty,
    ) -> Vec<WiringEntry> {
        let of_table = entries.iter().filter(|entry| entry.table == table);
        of_table.cloned().collect()
    }

    fn local_wiring_entries(&self, #[implicit] entries: &Vec<WiringEntry>) -> Vec<WiringEntry> {
        entries.clone()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ProviderMarkerRecognizer {
    fn is_provider_marker(&self, trait_did: DefId) -> bool {
        trait_did == "IsProviderFor"
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ImplOverlapRecognizer {
    fn do_impls_overlap(
        &self,
        #[implicit] apart: &Vec<(&'static str, &'static str)>,
        one: DefId,
        other: DefId,
    ) -> bool {
        !apart.contains(&(one, other)) && !apart.contains(&(other, one))
    }
}

#[cgp_impl(AnswerFromProgram)]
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

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl NamespaceRecognizer {
    fn is_namespace(&self, trait_did: DefId) -> bool {
        trait_did.ends_with("Namespace")
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasLocalImplType.{open LocalImpl})]
impl NamespaceDescriber {
    fn describe_namespace(
        &self,
        #[implicit] impls: &Vec<(LocalImpl, ByteRange)>,
        impl_did: DefId,
    ) -> String {
        let found = impls.iter().find(|(found, _)| found.impl_did == impl_did);
        found.expect("the impl of an entry").0.trait_did.to_owned()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl KeyDescriber {
    fn describe_key(
        &self,
        #[implicit] bounds: &Vec<(&'static str, &'static str)>,
        key: Ty,
        impl_did: DefId,
    ) -> Option<WiringKey> {
        match key {
            EVERY_KEY => {
                let bound = bounds.iter().find(|(entry, _)| *entry == impl_did);
                bound.map(|(_, name)| WiringKey::Blanket((*name).to_owned()))
            }
            UNWORDED_KEY => None,
            _ if key.starts_with('@') => Some(WiringKey::Path(key.to_owned())),
            _ => Some(WiringKey::Component(key.to_owned())),
        }
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl ParamRecognizer {
    fn is_type_param(&self, ty: Ty) -> bool {
        ty == EVERY_KEY
    }

    fn holds_param(&self, ty: Ty) -> bool {
        ty == EVERY_KEY || ty.ends_with("<T>")
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl TyPrinter {
    fn print_ty(&self, ty: Ty) -> String {
        ty.to_owned()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl RedirectReader {
    fn redirect_path(&self, delegate: Ty) -> Option<String> {
        delegate.starts_with('@').then(|| delegate.to_owned())
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl ComponentParamsReader {
    fn component_params(&self, key: Ty) -> Vec<String> {
        let params = (key == AREA).then(|| "Shape".to_owned());
        params.into_iter().collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl DelegateReader {
    fn delegate_of(
        &self,
        #[implicit] delegates: &Vec<(&'static str, &'static str)>,
        impl_did: DefId,
    ) -> Option<Ty> {
        let found = delegates.iter().find(|(entry, _)| *entry == impl_did);
        found.map(|(_, delegate)| *delegate)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl JoinedDelegateReader {
    fn joined_delegate(
        &self,
        #[implicit] joined: &Vec<(&'static str, &'static str, &'static str)>,
        join_did: DefId,
        _join_key: Ty,
        key: Ty,
    ) -> Option<Ty> {
        let mut found = joined.iter();
        found
            .find(|(join, joined_key, _)| *join == join_did && *joined_key == key)
            .map(|(_, _, delegate)| *delegate)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str}, HasConflictSideType.{open ConflictSide})]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl KeyComparer {
    fn covers_key(
        &self,
        #[implicit] covering: &Vec<(&'static str, &'static str)>,
        general: &ConflictSide,
        specific: &ConflictSide,
    ) -> bool {
        covering.contains(&(general.impl_did, specific.impl_did))
    }

    fn shared_key(
        &self,
        #[implicit] shared: &Vec<(&'static str, &'static str, &'static str)>,
        first: &ConflictSide,
        second: &ConflictSide,
    ) -> Option<Ty> {
        let mut found = shared.iter();
        found
            .find(|(one, other, _)| *one == first.impl_did && *other == second.impl_did)
            .map(|(_, _, key)| *key)
    }
}

delegate_components! {
    ConflictCx {
        DefIdTypeProviderComponent: UseType<&'static str>,
        TyTypeProviderComponent: UseType<&'static str>,
        SpanTypeProviderComponent: UseType<TestSpan>,
        [
            ByteRangeReaderComponent,
            LocalImplListerComponent,
            WiringEntryListerComponent,
            ProviderMarkerRecognizerComponent,
            NamespaceRecognizerComponent,
            NamespaceDescriberComponent,
            KeyDescriberComponent,
            ParamRecognizerComponent,
            TyPrinterComponent,
            RedirectReaderComponent,
            ComponentParamsReaderComponent,
            DelegateReaderComponent,
            JoinedDelegateReaderComponent,
            KeyComparerComponent,
            ImplOverlapRecognizerComponent,
            MacroCallComparerComponent,
        ]: AnswerFromProgram,
    }
}
