//! The steps that a composite's chains declare, and where a step stands among them.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/builder-mistakes.md`.

/// A builder step that the impl of a composite declares, from the type that it runs on to the type
/// that it gives: `Self: BuildConfig<Output = WithConfig>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainStep<Ty> {
    /// The method of the step, such as `build_config`.
    pub method: String,
    /// The type that the step runs on.
    pub input: Ty,
    /// The type that the step gives.
    pub output: Ty,
}

/// The step to run before `method`, for a body that has reached the type `at`: the last one on the
/// way from `at` to a type that a step `method` runs on. `None` when no way leads there, and when
/// `method` already runs on `at`.
///
/// Every chain that leads on from `at` counts, and the shortest way wins, then the one of the step
/// that stands first in `steps`. A way never runs a step `method` itself, since that is the call to
/// explain. `None` too when no steps lead from `context` to `at`, since `at` is then in no chain.
pub fn step_before<'a, Ty: Copy + PartialEq>(
    steps: &'a [ChainStep<Ty>],
    context: Ty,
    at: Ty,
    method: &str,
) -> Option<&'a ChainStep<Ty>> {
    let runs_on = |ty: Ty| {
        steps
            .iter()
            .any(|step| step.method == method && step.input == ty)
    };
    if runs_on(at) || !leads_to(steps, context, at) {
        return None;
    }
    let others = steps.iter().filter(|step| step.method != method);
    steps_onward(others, at)
        .into_iter()
        .find(|step| runs_on(step.output))
}

/// Whether a body that has reached the type `at` has run a step `method`: some steps lead from
/// `context` to `at`, and each such way runs one.
pub fn has_run<Ty: Copy + PartialEq>(
    steps: &[ChainStep<Ty>],
    context: Ty,
    at: Ty,
    method: &str,
) -> bool {
    let others = steps.iter().filter(|step| step.method != method);
    leads_to(steps, context, at) && !leads_to(others, context, at)
}

/// Whether some steps lead from the type `from` to the type `to`, none of them when the two are
/// one.
fn leads_to<'a, Ty: Copy + PartialEq + 'a>(
    steps: impl IntoIterator<Item = &'a ChainStep<Ty>>,
    from: Ty,
    to: Ty,
) -> bool {
    from == to
        || steps_onward(steps, from)
            .iter()
            .any(|step| step.output == to)
}

/// The steps that a body at the type `from` can still run, each one that first gives its type: the
/// nearest first, and of those as near, in the order of `steps`.
fn steps_onward<'a, Ty: Copy + PartialEq + 'a>(
    steps: impl IntoIterator<Item = &'a ChainStep<Ty>>,
    from: Ty,
) -> Vec<&'a ChainStep<Ty>> {
    let steps: Vec<_> = steps.into_iter().collect();
    let mut reached = vec![from];
    let mut onward = Vec::new();
    let mut next = 0;
    // Invariant: `reached` holds each type once, so the loop ends after as many rounds as there are
    // types.
    while let Some(&at) = reached.get(next) {
        next += 1;
        for &step in &steps {
            if step.input == at && !reached.contains(&step.output) {
                reached.push(step.output);
                onward.push(step);
            }
        }
    }
    onward
}
