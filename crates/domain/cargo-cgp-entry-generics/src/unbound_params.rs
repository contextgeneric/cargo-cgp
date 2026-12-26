//! Telling the parameters of an impl that nothing binds.

use std::collections::HashSet;

use crate::{ImplParam, ParamBinding, ParamKind};

/// The parameters among `params`, those that an impl declares, that the compiler rejects because
/// nothing binds them, in the same order. `header` names the parameters of the impl's trait
/// reference, `bindings` its bounds on associated types, and `value` the parameters of the type
/// that the impl gives its own associated type.
///
/// Postcondition: a parameter is bound when `header` names it, or when a binding whose inputs are
/// all bound has it among its outputs. A lifetime that nothing binds is listed only when `value`
/// names it, since the compiler accepts any other. The compiler applies the same rules before it
/// reports an `E0207`.
///
/// Precondition: `bindings` leaves out a bound on the impl's own trait reference, which binds
/// nothing, as [`CanListImplParams`](crate::CanListImplParams) does.
pub fn unbound_params(
    header: &[u32],
    bindings: &[ParamBinding],
    value: &[u32],
    params: Vec<ImplParam>,
) -> Vec<ImplParam> {
    let mut bound: HashSet<u32> = header.iter().copied().collect();
    // Invariant: every index in `bound` is of a bound parameter. A round that adds none ends the
    // loop, since the next would find the same bindings.
    loop {
        let before = bound.len();
        for binding in bindings {
            if binding.inputs.iter().all(|index| bound.contains(index)) {
                bound.extend(&binding.outputs);
            }
        }
        if bound.len() == before {
            break;
        }
    }
    params
        .into_iter()
        .filter(|param| !bound.contains(&param.index))
        .filter(|param| param.kind != ParamKind::Lifetime || value.contains(&param.index))
        .collect()
}
