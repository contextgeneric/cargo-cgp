//! Tests for the decision on a module type without its context.

use cargo_cgp_module_types::{
    AliasUse, ClassifyModuleTypeWithoutContext as _, ModuleAlias, ModuleTypeWithoutContext,
};

use crate::module_types::program_cx::{DEFINITION, ProgramCx};

/// The place of the path that each test is about.
const CARET: &str = "Slot in the body";

/// The decision on a path to `alias` in an item of `impl_did`, with `contexts` around it, inside
/// the call of `matches!`.
fn decide(
    alias: &'static str,
    impl_did: Option<&'static str>,
    contexts: &[&str],
) -> Option<ModuleTypeWithoutContext> {
    let slot = ModuleAlias {
        name: "Slot".to_owned(),
        params_after_context: 2,
    };
    let used = AliasUse::<ProgramCx> {
        alias,
        written: "super::Slot".to_owned(),
        impl_did,
        contexts_around: contexts.iter().map(|&context| context.to_owned()).collect(),
        macro_call: Some("matches".to_owned()),
    };
    let program = ProgramCx {
        definition_contexts: None,
        module_types: Vec::new(),
        aliases: vec![("Slot", slot)],
        uses: vec![(CARET, used)],
    };
    program.classify_module_type_without_context(CARET)
}

/// The mistake on `Slot` with the context `context`, in the call of `macro_call`.
fn mistake(context: Option<&str>, macro_call: Option<&str>) -> Option<ModuleTypeWithoutContext> {
    Some(ModuleTypeWithoutContext {
        name: "Slot".to_owned(),
        written: "super::Slot".to_owned(),
        context: context.map(str::to_owned),
        params_after_context: 2,
        macro_call: macro_call.map(str::to_owned),
    })
}

// Property: in the impl of a CGP definition, the context is the one that the header or the
//   signature gives, or else `Self`, and the macro around the path is named.
#[test]
fn a_definition_has_its_own_context() {
    let decide = |contexts: &[&str]| decide("Slot", Some(DEFINITION), contexts);
    assert_eq!(decide(&[]), mistake(Some("Self"), Some("matches")));
    assert_eq!(decide(&["Self"]), mistake(Some("Self"), Some("matches")));
    assert_eq!(decide(&["Bank"]), mistake(Some("Bank"), Some("matches")));
    assert_eq!(decide(&["Self", "Bank"]), mistake(None, Some("matches")));
}

// Property: in any other function, the context is the only one that the signature gives, and is
//   unknown without one.
// Concern: the call of a macro has no part in the mistake there.
// Handled: no macro is named.
#[test]
fn a_plain_function_has_the_context_of_its_signature() {
    for impl_did in [None, Some("the impl of the program")] {
        let decide = |contexts: &[&str]| decide("Slot", impl_did, contexts);
        assert_eq!(decide(&["App"]), mistake(Some("App"), None));
        assert_eq!(decide(&[]), mistake(None, None));
        assert_eq!(decide(&["A", "B"]), mistake(None, None));
    }
}

// Property: a path to an alias that no module declares is left.
#[test]
fn an_alias_of_the_programs_own_is_left() {
    assert_eq!(decide("Place", Some(DEFINITION), &["Self"]), None);
}
