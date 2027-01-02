//! Where a finished diagnostic goes in the buffer.

/// What the flush does with a finished diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Placement<Failure> {
    /// Render the root-cause note of this resolved failure, and group it with the others that share
    /// a cause.
    Resolved(Failure),
    /// Drop it when its span contains that of a recognized CGP failure.
    PendingCascade,
    /// Drop it when a resolved failure recorded one of these coded headlines.
    PendingDeclined {
        /// Its coded class headlines.
        headers: Vec<String>,
    },
    /// Emit it as it stands.
    Plain,
}

/// The placement of a diagnostic: of the failure the resolver traced, if any, whether it is a
/// `?`-operator error, and the coded headlines that the text rewrite gave it when the resolver
/// declined it.
///
/// Postcondition: a resolved failure stays one whatever else holds, and a `?`-operator error is a
/// cascade candidate even when it has a coded headline.
pub fn placement<Failure>(
    resolved: Option<Failure>,
    is_cascade: bool,
    declined_headers: Vec<String>,
) -> Placement<Failure> {
    match resolved {
        Some(failure) => Placement::Resolved(failure),
        None if is_cascade => Placement::PendingCascade,
        None if !declined_headers.is_empty() => Placement::PendingDeclined {
            headers: declined_headers,
        },
        None => Placement::Plain,
    }
}
