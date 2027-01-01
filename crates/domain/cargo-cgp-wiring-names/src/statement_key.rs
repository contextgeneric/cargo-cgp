//! Deciding whether a `type` statement of a wiring table names something else than the key of an
//! abstract type, with the wording of that mistake.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{
    BoundType, CanFindConsumerTrait, CanFindImportPath, CanFindKeyedTrait, CanFindShortNames,
    CanNameItem, CanPrintTyWithLifetimes, HasBoundTypeType, HasDefIdType, HasSpanType,
};
use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

use crate::code::STATEMENT_ON_OTHER_KEY;
use crate::{CanListStatementKeys, HasStatementKeyType, StatementKey};

/// A `type` statement on something else than the key of an abstract type (`[CGP-E063]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementOnOtherKey {
    /// What the statement names.
    pub named: NamedInStatement,
    /// The keys whose short name is the name that the program wrote.
    pub keys: Vec<SimilarShortName>,
}

/// What a `type` statement names in place of the key of an abstract type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NamedInStatement {
    /// A type that is no component's key, as the compiler prints it.
    Type(String),
    /// The key of a component that is not an abstract type.
    Component {
        /// The key.
        component: String,
        /// The consumer trait of the component.
        consumer: String,
    },
    /// A trait, by the name that the program wrote.
    Trait(String),
}

/// The key of an abstract type, by the short name that a program may have meant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimilarShortName {
    /// The trait of the abstract type.
    pub consumer: String,
    /// The path by which the module of the statement can write the short name.
    pub path: String,
}

/// What an error at the key of a `type` statement says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatementKeyError {
    /// That the key does not meet the statement's own bound, or that it is a trait. The compiler
    /// reports one of the two for every wrong key.
    WrongKey,
    /// That another requirement on the key is not met, such as the one that
    /// `delegate_and_check_components!` checks.
    Requirement,
}

/// What becomes of the error `error` at `caret`, when a `type` statement names a wrong key there,
/// or `None` when none does, as for the key of a `:` entry.
///
/// The error on the wrong key itself is reported. Another one on the same key only follows from it,
/// and is dropped.
///
/// Postcondition: an error is dropped only when every statement at `caret` has a wrong key. Several
/// statements share a place when one macro of the program writes them, and a right key can fail a
/// requirement for a reason of its own.
#[cgp_fn]
#[uses(CanListStatementKeys, WordStatementKey)]
#[use_type(HasSpanType.Span, HasStatementKeyType.{open StatementKey})]
pub fn classify_statement_key(
    &self,
    caret: Span,
    error: StatementKeyError,
) -> Option<Claim<StatementOnOtherKey>> {
    let keys = self.statement_keys_at(caret);
    match error {
        StatementKeyError::WrongKey => {
            let mistake = keys
                .into_iter()
                .find_map(|key| self.word_statement_key(key))?;
            Some(Claim::Take(mistake))
        }
        StatementKeyError::Requirement => {
            let all_wrong = keys.iter().all(|key| {
                let StatementKey::Right = key else {
                    return true;
                };
                false
            });
            (all_wrong && !keys.is_empty()).then_some(Claim::Drop)
        }
    }
}

/// The mistake of a statement with the key `key`, or `None` when the key is right.
#[cgp_fn]
#[uses(
    CanFindKeyedTrait,
    CanFindConsumerTrait,
    CanNameItem,
    CanPrintTyWithLifetimes,
    SimilarShortNames
)]
#[use_type(HasStatementKeyType.{open StatementKey})]
pub fn word_statement_key(&self, key: StatementKey) -> Option<StatementOnOtherKey> {
    let (named, name, impl_did) = match key {
        StatementKey::Right => return None,
        StatementKey::Trait { name, impl_did } => {
            (NamedInStatement::Trait(name.clone()), Some(name), impl_did)
        }
        StatementKey::OtherType { ty, name, impl_did } => {
            let provider_trait = self.provider_trait_keyed_by(ty);
            let consumer = provider_trait.and_then(|found| self.consumer_trait_of(found, None));
            let printed = self.print_ty_with_lifetimes(ty);
            let named = match consumer {
                Some(consumer) => NamedInStatement::Component {
                    component: printed,
                    consumer: self.item_name(consumer),
                },
                None => NamedInStatement::Type(printed),
            };
            (named, name, impl_did)
        }
    };
    let keys = name.map(|name| self.similar_short_names(&name, impl_did));
    Some(StatementOnOtherKey {
        named,
        keys: keys.unwrap_or_default(),
    })
}

/// The keys with the short name `name` that the module of the impl `impl_did` can import.
#[cgp_fn]
#[uses(CanFindShortNames, CanFindImportPath, CanNameItem)]
#[use_type(HasDefIdType.DefId, HasBoundTypeType.{open BoundType})]
pub fn similar_short_names(&self, name: &str, impl_did: DefId) -> Vec<SimilarShortName> {
    let found = self.short_names_called(name).into_iter();
    let importable = found.filter_map(|bound| {
        Some(SimilarShortName {
            consumer: self.item_name(bound.consumer),
            path: self.import_path(bound.short_name?, Some(impl_did))?,
        })
    });
    importable.collect()
}

/// Plans a statement on a wrong key (`[CGP-E063]`).
#[cgp_impl(new PlanStatementOnOtherKey)]
#[default_impl(StatementOnOtherKey in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<StatementOnOtherKey> {
    fn plan_class(&self, mistake: &StatementOnOtherKey) -> ClassPlan {
        let sentence = match &mistake.named {
            NamedInStatement::Type(name) => format!(
                "`{name}` is not the key of an abstract type, but a `type` statement binds one"
            ),
            NamedInStatement::Component {
                component,
                consumer,
            } => format!(
                "`{component}` is the component of `{consumer}`, which is not an abstract type"
            ),
            NamedInStatement::Trait(name) => format!(
                "`{name}` is a trait, but a `type` statement binds the key of an abstract type"
            ),
        };
        ClassPlan {
            header: format!("[{STATEMENT_ON_OTHER_KEY}] {sentence}"),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &StatementOnOtherKey) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a statement on a wrong key: the keys with the short name that the program wrote.
/// There is no help when no key has it.
#[cgp_impl(new HelpStatementOnOtherKey)]
#[default_impl(StatementOnOtherKey in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<StatementOnOtherKey> {
    fn class_helps(&self, mistake: &StatementOnOtherKey) -> Vec<String> {
        let help = match mistake.keys.as_slice() {
            [] => return Vec::new(),
            [SimilarShortName { consumer, path }] => {
                format!("name the key of `{consumer}` instead: `{path}`")
            }
            several => {
                let paths: Vec<String> = several
                    .iter()
                    .map(|SimilarShortName { consumer, path }| format!("`{path}` of `{consumer}`"))
                    .collect();
                format!("name one of these keys instead: {}", paths.join(", "))
            }
        };
        vec![help]
    }
}
