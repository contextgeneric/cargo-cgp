//! Telling the parameters of an impl that nothing binds.

use std::collections::HashSet;

use crate::detect::{ImplParam, ParamBinding, ParamKind};

/// The type and const parameters among `params`, those that an impl declares, that nothing binds,
/// in the same order. `header` names the parameters of the impl's trait reference, and `bindings`
/// its bounds on associated types.
///
/// Postcondition: a parameter is bound when `header` names it, or when a binding whose inputs are
/// all bound has it among its outputs. The compiler applies the same rule before it reports an
/// `E0207`, except that it leaves out a bound on the impl's own trait. A parameter that only such a
/// bound names is bound here, so its error stays as the compiler wrote it. A lifetime is never
/// listed.
pub fn unbound_params(
    header: &[u32],
    bindings: &[ParamBinding],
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
        .filter(|param| param.kind != ParamKind::Lifetime && !bound.contains(&param.index))
        .collect()
}
