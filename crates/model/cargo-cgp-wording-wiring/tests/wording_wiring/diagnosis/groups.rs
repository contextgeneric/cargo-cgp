//! The names and the wordings of the groups that causes share.

use std::collections::{BTreeMap, BTreeSet};

use cargo_cgp_cause::{Group, Grouped, Help};
use cargo_cgp_dispatch::PayloadFix;
use cargo_cgp_wiring::TypeStatement;

use super::super::support::{cause_helps, shared_leads};
use super::*;

/// The abstract type of two of the leaves.
fn scalar() -> Option<UnboundType> {
    Some(UnboundType {
        name: "Scalar".to_owned(),
        trait_name: "HasScalarType".to_owned(),
    })
}

/// One leaf for each group that a help or a headline states, and the two pairs that share one.
fn leaves_with_groups() -> [Leaf; 11] {
    [
        Leaf::Field(Field {
            name: "name".to_owned(),
            owner: "App".to_owned(),
            issue: FieldIssue::Missing,
            fix: cargo_cgp_fields::FieldFix {
                confirmed: true,
                ..Default::default()
            },
        }),
        field_leaf("name", "App", FieldIssue::Present),
        Leaf::UnderivedFields(cargo_cgp_fields::UnderivedFields {
            names: vec!["name".to_owned(), "age".to_owned()],
            owner: "App".to_owned(),
        }),
        Leaf::MissingWiring(MissingWiring {
            component: "GreeterComponent".to_owned(),
            owner: "App".to_owned(),
            abstract_type: None,
            fix: MissingWiringFix::default(),
        }),
        Leaf::MissingRedirectWiring(MissingRedirectWiring {
            path: "@app.GreeterComponent".to_owned(),
            context: "App".to_owned(),
            abstract_type: None,
            fix: MissingRedirectWiringFix::default(),
        }),
        Leaf::MissingDispatchEntry(MissingDispatchEntry {
            key: "String".to_owned(),
            table: "Handlers".to_owned(),
            abstract_type: None,
        }),
        Leaf::MissingWiring(MissingWiring {
            component: "ScalarTypeProviderComponent".to_owned(),
            owner: "App".to_owned(),
            abstract_type: scalar(),
            fix: MissingWiringFix {
                statement: Some(TypeStatement {
                    key: "Scalar".to_owned(),
                    import: None,
                }),
                ..MissingWiringFix::default()
            },
        }),
        Leaf::MissingDispatchEntry(MissingDispatchEntry {
            key: "ScalarTypeProviderComponent".to_owned(),
            table: "Types".to_owned(),
            abstract_type: scalar(),
        }),
        Leaf::DataTraitUnimplemented(DataTraitUnimplemented {
            owner: "Shape".to_owned(),
            trait_name: "HasFields".to_owned(),
            derive: Some("HasFields".to_owned()),
        }),
        Leaf::PayloadWithoutTrait(PayloadWithoutTrait {
            payload: "Square".to_owned(),
            variant: "Square".to_owned(),
            trait_name: "HasArea".to_owned(),
            owner: Some("Shape".to_owned()),
            fix: PayloadFix { local: true },
        }),
        Leaf::FieldlessVariant(FieldlessVariant {
            variant: "Empty".to_owned(),
            trait_name: "HasArea".to_owned(),
            owner: Some("Shape".to_owned()),
        }),
    ]
}

// Property: no two kinds of group share a name, and every cause of one kind words the group alike
//   (`Group::kind`'s and `Grouped`'s docs). Two kinds are told apart by the text they give one
//   group.
#[test]
fn each_kind_of_group_has_a_name_and_a_wording_of_its_own() {
    let mut wordings: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for leaf in leaves_with_groups() {
        let helps = cause_helps(&leaf)
            .into_iter()
            .filter_map(|help| match help {
                Help::Grouped(help) => Some(help),
                Help::Whole(_) | Help::Unwritable(_) => None,
            });
        for Grouped { group, word, .. } in helps.chain(shared_leads(&leaf)) {
            let samples = [None, Some("Detail".to_owned())]
                .into_iter()
                .flat_map(|detail| {
                    let sample = Group {
                        kind: group.kind,
                        owner: "Owner".to_owned(),
                        detail,
                    };
                    [1, 2, 6].map(|count| {
                        let items: Vec<String> =
                            (0..count).map(|item| format!("item{item}")).collect();
                        word(&sample, &items)
                    })
                });
            let text = samples.collect::<Vec<_>>().join("\n");
            wordings.entry(group.kind).or_default().insert(text);
        }
    }
    let texts: BTreeSet<&String> = wordings.values().flatten().collect();
    assert_eq!(wordings.len(), 14, "each kind is reached: {wordings:?}");
    assert_eq!(texts.len(), 14, "one wording for each kind: {wordings:?}");
    assert!(
        wordings.values().all(|texts| texts.len() == 1),
        "{wordings:?}"
    );
}
