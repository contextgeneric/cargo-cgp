//! The readers of this crate as one provider.

use cargo_cgp_wiring_conflicts::{
    CgpMacroSpanRecognizerComponent, ImplOverlapRecognizerComponent, KeyComparerComponent,
    MacroCallComparerComponent, NamespaceDescriberComponent, OrphanCandidateListerComponent,
    OrphanTriggerReaderComponent, ProviderMarkerRecognizerComponent,
};
use cgp::prelude::*;

use crate::{
    CompareExpansions, CompareImplsByUnifying, CompareKeysByUnifying, DescribeLookupTrait,
    ListOrphanImpls, ReadTriggerOfTableParam, RecognizeByMacroDefinition, RecognizeIsProviderFor,
};

/// Answers the questions that `cargo-cgp-wiring-conflicts` defines, each with a reader of this
/// crate. A context that joins `DefaultNamespace` wires it at the path
/// `@cargo_cgp.wiring_conflicts`.
pub struct WiringConflictReaders;

delegate_components! {
    WiringConflictReaders {
        OrphanCandidateListerComponent: ListOrphanImpls,
        OrphanTriggerReaderComponent: ReadTriggerOfTableParam,
        CgpMacroSpanRecognizerComponent: RecognizeByMacroDefinition,
        ProviderMarkerRecognizerComponent: RecognizeIsProviderFor,
        NamespaceDescriberComponent: DescribeLookupTrait,
        KeyComparerComponent: CompareKeysByUnifying,
        ImplOverlapRecognizerComponent: CompareImplsByUnifying,
        MacroCallComparerComponent: CompareExpansions,
    }
}
