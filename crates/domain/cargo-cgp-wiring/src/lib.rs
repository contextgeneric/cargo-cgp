#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod answer;
mod code;
mod describe;
mod fix;
mod group_cause;
mod groups;
mod help;
mod key_segment_fix;
mod leaf_cases;
mod leaves;
mod missing_entry;
mod missing_route;
mod missing_segment;
mod namespace_lookup;
mod path;
mod reconcile;
mod routing_hint;
mod similar_wired_key;

pub use answer::NameNilPayloadVariant;
pub use code::{DEP_MISSING_DELEGATE_ENTRY, DEP_MISSING_DISPATCH_ENTRY};
pub use describe::{
    DescribeMissingDispatchEntry, DescribeMissingRedirectWiring, DescribeMissingWiring,
};
pub use fix::{MissingRedirectWiringFix, MissingWiringFix, NilPayloadFix};
pub use group_cause::{GroupMissingDispatchEntry, GroupMissingRedirectWiring, GroupMissingWiring};
pub use help::{HelpMissingDispatchEntry, HelpMissingRedirectWiring, HelpMissingWiring};
pub use key_segment_fix::{
    KeySegment, KeySegmentFacts, WiredSegment, concrete_position, key_segment_fix,
};
pub use leaf_cases::ClassifyNamespaceLookup;
pub use leaves::{MissingDispatchEntry, MissingRedirectWiring, MissingWiring, WiringLeaf};
pub use missing_entry::{CanNameMissingComponent, CanNameMissingEntry, CanNameMissingPath};
pub use missing_route::{
    CanDecideMissingRoute, CanFindRegisteredPath, CanReadJoinForComponent, CanReadNamespaceJoin,
    NamespaceJoinReader, NamespaceJoinReaderComponent, RegisteredPathFinder,
    RegisteredPathFinderComponent,
};
pub use missing_segment::{
    CanCompareSegments, CanDecideMissingSegment, SegmentComparer, SegmentComparerComponent,
};
pub use namespace_lookup::{
    CanDecideNamespaceLookup, CanReadNamespaceLookup, HasNamespaceLookupType, NamespaceLookup,
    NamespaceLookupReader, NamespaceLookupReaderComponent,
};
pub use path::{CanListPathSegments, CanRenderPath, PathRenderer, PathRendererComponent};
pub use reconcile::{ReconcileMissingRedirectWiring, ReconcileMissingWiring};
pub use routing_hint::{JoinedNamespace, RoutingFacts, RoutingHint, is_under_path, routing_hint};
pub use similar_wired_key::CanFindSimilarWiredKey;
