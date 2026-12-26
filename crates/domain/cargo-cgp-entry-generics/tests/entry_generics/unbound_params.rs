//! Tests for which parameters of an impl nothing binds.

use cargo_cgp_entry_generics::{ParamBinding, unbound_params};

use crate::entry_generics::entry_cx::param;

/// Whether `index` is bound, by a search for a chain of bindings that ends in the header. `seen`
/// holds the parameters that the chain is on already, which cannot bind themselves.
fn is_bound(index: u32, header: &[u32], bindings: &[ParamBinding], seen: &[u32]) -> bool {
    if header.contains(&index) {
        return true;
    }
    if seen.contains(&index) {
        return false;
    }
    let seen = [seen, &[index]].concat();
    bindings.iter().any(|binding| {
        binding.outputs.contains(&index)
            && binding
                .inputs
                .iter()
                .all(|&input| is_bound(input, header, bindings, &seen))
    })
}

/// The parameters of the three type parameters whose bit is set in `bits`.
fn subset(bits: u32) -> Vec<u32> {
    (0..3).filter(|place| bits & (1 << place) != 0).collect()
}

// Property: the postcondition of `unbound_params`, over every header and every two bindings of
//   three type parameters, against a search that starts from the parameter instead of the header.
// Concern: a binding whose inputs a later binding settles has to count too.
// Handled: the function goes over the bindings until a round adds nothing.
#[test]
fn a_parameter_is_bound_by_the_header_or_by_a_chain_of_bindings() {
    let names = ["T", "U", "Provider"];
    let bindings: Vec<ParamBinding> = (0..24)
        .map(|case| ParamBinding {
            inputs: subset(case / 3),
            outputs: vec![case % 3],
        })
        .collect();
    for header in (0..8).map(subset) {
        for first in &bindings {
            for second in &bindings {
                let pair = [first.clone(), second.clone()];
                let expected: Vec<_> = names
                    .map(param)
                    .into_iter()
                    .filter(|found| !is_bound(found.index, &header, &pair, &[]))
                    .collect();
                let unbound = unbound_params(&header, &pair, &[], names.map(param).to_vec());
                assert_eq!(unbound, expected, "header {header:?}, bindings {pair:?}");
            }
        }
    }
}

// Property: an unbound type or constant is listed whatever the value names, and an unbound lifetime
//   exactly when the value names it, in the order of the declaration. A bound one never is.
#[test]
fn a_lifetime_is_listed_when_the_value_names_it() {
    let names = ["'a", "N", "T"];
    let indices = |bits: u32| -> Vec<u32> {
        let named = names.iter().enumerate();
        named
            .filter(|(place, _)| bits & (1 << place) != 0)
            .map(|(_, name)| param(name).index)
            .collect()
    };
    for (header, value) in (0..64).map(|case| (indices(case % 8), indices(case / 8))) {
        let mut expected = names.map(param).to_vec();
        expected.retain(|found| {
            !header.contains(&found.index) && (found.name != "'a" || value.contains(&found.index))
        });
        assert_eq!(
            unbound_params(&header, &[], &value, names.map(param).to_vec()),
            expected,
            "header {header:?}, value {value:?}"
        );
    }
}
