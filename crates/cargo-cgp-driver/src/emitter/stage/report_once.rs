//! The claim on a mistake that rustc reports as several errors: a loop's key and value variables,
//! or each parameter of an entry, are unconstrained in the entry and in its `IsProviderFor` twin,
//! and a check entry listed three times conflicts twice.

use cargo_cgp_error_processing::Claim;

/// The claim on `mistake`: `reshape` when `reported` does not hold the mistake yet, which it then
/// does, or a `Claim::Drop` for a repeat.
pub fn report_once<Mistake: PartialEq, Reshape>(
    reported: &mut Vec<Mistake>,
    mistake: Mistake,
    reshape: Reshape,
) -> Claim<Reshape> {
    if reported.contains(&mistake) {
        return Claim::Drop;
    }
    reported.push(mistake);
    Claim::Take(reshape)
}
