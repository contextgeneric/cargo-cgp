//! The plan of a context that has no `help` for any cause.

use cargo_cgp_cause::{
    CauseDescriberComponent, CauseGrouperComponent, CauseHelperComponent,
    LeafTypeProviderComponent, NoHelp,
};
use cargo_cgp_diagnosis_plan::FailureClassWorderComponent;
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;

use super::super::leaf_operations::every_leaf;
use super::*;

/// A context with the shipped wordings, apart from the `help`s.
#[derive(HasField)]
struct SilentCx {
    names: ComponentNameMap,
}

delegate_components! {
    SilentCx {
        LeafTypeProviderComponent: UseType<Leaf>,
        [
            CauseDescriberComponent,
            CauseGrouperComponent,
            FailureClassWorderComponent,
        ]: SharedWordings,
        CauseHelperComponent: NoHelp,
    }
}

/// The failure of a check on `App` with a cause for each of `leaves`.
fn check_failure(leaves: impl IntoIterator<Item = Leaf>) -> Resolved {
    let cause = |leaf| one_path(leaf, vec![consumer("CanGreet", "App")]);
    cgp_resolved(
        "App",
        &["CanGreet"],
        leaves.into_iter().map(cause).collect(),
    )
}

/// Plans `resolved` with the shipped `help`s and without any, checks that only the `help`s differ,
/// and returns the shipped plan.
fn plan_with_and_without_helps(resolved: &Resolved) -> DiagnosisPlan {
    let message = "the trait bound `App: CanUseComponent<GreeterComponent>` is not satisfied";
    let silent = SilentCx {
        names: empty_names(),
    };
    let shipped = plan_resolved(DiagKind::Check, Some(message), resolved, &empty_names());
    let without_helps = DiagnosisPlan {
        helps: Vec::new(),
        ..shipped.clone()
    };
    let plan = silent.plan_resolved(DiagKind::Check, Some(message), &[], resolved);
    assert_eq!(plan, without_helps, "{resolved:?}");
    assert_eq!(
        silent.render_note(&plan.note, &mut HashSet::new()),
        notes(&shipped),
        "{resolved:?}"
    );
    shipped
}

// Property: for all causes, a context whose provider gives no `help` for them words the headline
//   and the note as the shipped one does (`CanHelpCause`'s doc).
// Concern: a new `help` could change what a block says of the cause.
// Handled: a headline asks `CanDescribeCause` and `CanGroupCause` alone.
#[test]
fn a_cause_without_helps_keeps_its_headline_and_its_note() {
    let helped = every_leaf()
        .into_iter()
        .map(|leaf| plan_with_and_without_helps(&check_failure([leaf])))
        .filter(|shipped| !shipped.helps.is_empty())
        .count();
    assert!(helped > 0, "the shipped context has `help`s to leave out");
}

// Property: the same for several causes, which one headline states together, or counts.
#[test]
fn causes_without_helps_keep_their_shared_headline() {
    let field = |name| field_leaf(name, "App", FieldIssue::Missing);
    let entry = Leaf::MissingWiring(MissingWiring {
        component: "GreeterComponent".to_owned(),
        owner: "App".to_owned(),
        abstract_type: None,
        fix: MissingWiringFix::default(),
    });
    for (leaves, headline) in [
        (
            [field("name"), field("age")],
            "[CGP-E001] missing fields `name` and `age` on `App`",
        ),
        (
            [field("name"), entry],
            "[CGP-E001] the consumer trait `CanGreet` is not implemented for context `App`: 2 root causes",
        ),
    ] {
        let shipped = plan_with_and_without_helps(&check_failure(leaves));
        assert_eq!(shipped.header.as_deref(), Some(headline));
        assert!(!shipped.helps.is_empty(), "{headline}");
    }
}
