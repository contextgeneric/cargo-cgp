//! Builders for the values several test modules construct by hand: field leaves, trait hops, and
//! redirect hops. A module with fixed defaults wraps these in a shorter local helper. [`LeafCx`]
//! and the names beside it give the chain's types and functions over the shipped leaf, and
//! [`NamesCx`] runs those that also look a component's names up.

use std::collections::HashSet;

use cargo_cgp_cause::{
    CanDescribeCause as _, CanHelpCause as _, CanMergeCauses as _, CanNameFieldlessVariant as _,
    CanRecognizeDataState as _, CauseDescriberComponent, CauseHelperComponent, CauseIdentity as _,
    CauseReconcilerComponent, DataStateRecognizerComponent, DepNode, DependencyTreeLeaf as _,
    FieldlessVariantNamerComponent, FixClearerComponent, Grouped, Help, LeafTypeProviderComponent,
    StepOmitterComponent, Subject, UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_error_processing::{
    CauseNotes as _, FailureClassWorderComponent, GroupBySharedCause as _, Leaf, RealLeaf,
    Resolved, SharedWordings,
};
use cargo_cgp_fields::{Field, FieldFix, FieldIssue};
use cargo_cgp_plan::{CanPlanClass, ClassPlan, ClassPlannerComponent};
use cargo_cgp_rewrite::ComponentNameMap;
use cgp::core::field::traits::HasField;
use cgp::prelude::*;

/// A context over the shipped leaf, wired as the driver's contexts are.
pub struct LeafCx;

delegate_components! {
    LeafCx {
        LeafTypeProviderComponent: UseType<Leaf>,
        [
            CauseDescriberComponent,
            CauseHelperComponent,
            CauseReconcilerComponent,
            ClassPlannerComponent,
            DataStateRecognizerComponent,
            FailureClassWorderComponent,
            FieldlessVariantNamerComponent,
            FixClearerComponent,
            StepOmitterComponent,
            UnimplementedProviderRecognizerComponent,
        ]: SharedWordings,
    }
}

/// A context over the shipped leaf that also holds a name map, as the driver's contexts do. It
/// borrows the map, so a test can use one map for several calls.
pub struct NamesCx<'a> {
    /// The traits behind each component marker.
    pub names: &'a ComponentNameMap,
}

// The derive would give the borrow itself as the field's type, where the rewrite asks for the map.
impl HasField<Symbol!("names")> for NamesCx<'_> {
    type Value = ComponentNameMap;

    fn get_field(&self, _tag: PhantomData<Symbol!("names")>) -> &ComponentNameMap {
        self.names
    }
}

delegate_components! {
    <'a> NamesCx<'a> {
        LeafTypeProviderComponent: UseType<Leaf>,
        [CauseDescriberComponent, CauseHelperComponent, FailureClassWorderComponent]: SharedWordings,
    }
}

/// A node of a chain that ends at a shipped leaf.
pub type ChainNode = cargo_cgp_cause::ChainNode<RealLeaf>;

/// A cause over the shipped leaf.
pub type Cause = cargo_cgp_cause::Cause<RealLeaf>;

/// The causes of a failure over the shipped leaf.
pub type Causes = cargo_cgp_cause::Causes<RealLeaf>;

/// `causes` folded into one set, one at a time.
pub fn causes_of(causes: impl IntoIterator<Item = Cause>) -> Causes {
    let mut merged = Causes::default();
    for cause in causes {
        LeafCx.add_cause(&mut merged, cause);
    }
    merged
}

/// The sentence that states `leaf`.
pub fn describe_cause(leaf: &Leaf) -> String {
    LeafCx.describe_cause(leaf)
}

/// The code of `leaf`.
pub fn cause_code(leaf: &Leaf) -> &'static str {
    LeafCx.cause_code(leaf)
}

/// The entry of `leaf` in the dependency tree.
pub fn dependency_tree_leaf(leaf: &Leaf) -> String {
    LeafCx.dependency_tree_leaf(leaf)
}

/// The identity of `leaf`, without the facts for its `help`s.
pub fn identity(leaf: &Leaf) -> Leaf {
    LeafCx.cause_identity(leaf)
}

/// The groups of the failures in `resolveds` that share a root cause.
pub fn group_by_shared_cause(resolveds: &[&Resolved]) -> Vec<Vec<usize>> {
    LeafCx.group_by_shared_cause(resolveds)
}

/// The `help`s of `leaf`.
pub fn cause_helps(leaf: &Leaf) -> Vec<Help> {
    LeafCx.cause_helps(leaf)
}

/// The `help` messages of a block with `causes`.
pub fn fix_help_messages(causes: &[Cause]) -> Vec<String> {
    cargo_cgp_cause::merge_helps(causes.iter().map(|cause| cause_helps(&cause.leaf)))
}

/// The `help` messages of `leaf` alone.
pub fn help_messages(leaf: &Leaf) -> Vec<String> {
    cargo_cgp_cause::merge_helps([cause_helps(leaf)])
}

/// The group in which a headline states `leaf` together with others.
pub fn shared_lead(leaf: &Leaf) -> Option<Grouped> {
    LeafCx.shared_lead(leaf)
}

/// Whether `leaf` is the state of a field or a variant.
pub fn is_data_state(leaf: &Leaf) -> bool {
    LeafCx.is_data_state(leaf)
}

/// Name `variant` as the fieldless variant that `leaf` is below.
pub fn below_fieldless_variant(leaf: &mut Leaf, variant: &str) {
    LeafCx.name_fieldless_variant(leaf, variant);
}

/// The note of `causes`, rendered alone.
pub fn cause_notes(causes: &[Cause], header_leaf: Option<&Leaf>) -> Vec<String> {
    LeafCx.cause_notes(causes, header_leaf, &mut HashSet::new())
}

/// The plan of `class`.
pub fn plan_class<Class>(class: &Class) -> ClassPlan
where
    LeafCx: CanPlanClass<Class>,
{
    LeafCx.plan_class(class)
}

/// The leaf for `owner`'s `name` field, in the given state.
/// A missing field gets the usual fix: its struct derives `HasField` for its other fields, so
/// adding the field is confirmed, with no stated type.
pub fn field_leaf(name: &str, owner: &str, issue: FieldIssue) -> Leaf {
    let fix = FieldFix {
        confirmed: issue == FieldIssue::Missing,
        ..FieldFix::default()
    };
    Leaf::Field(Field {
        name: name.to_owned(),
        owner: owner.to_owned(),
        issue,
        fix,
    })
}

/// A hop through an ordinary trait impl, `self_ty: trait_ref`.
pub fn trait_hop(trait_ref: &str, self_ty: &str) -> ChainNode {
    ChainNode::Hop(DepNode::Trait {
        trait_ref: trait_ref.to_owned(),
        subject: Subject::Type(self_ty.to_owned()),
    })
}

/// A hop through a namespace redirect along `path`, looked up in `table` for `key`.
pub fn redirect(path: &str, table: &str, key: &str) -> ChainNode {
    ChainNode::Hop(DepNode::Redirect {
        path: path.to_owned(),
        table: table.to_owned(),
        key: key.to_owned(),
    })
}
