//! The generic key a near miss names when it lacks a segment for one of its component's
//! parameters, decided over facts the driver reads, so the decision is tested without a compiler.

/// What the driver reads about a missing redirect path and the near miss the context wires.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeySegmentFacts {
    /// The missing path, e.g. `@ComputerComponent.Area.Shape`.
    pub missing: String,
    /// The key the context wires that is a near miss of it, e.g. `@ComputerComponent.Shape`.
    pub similar: String,
    /// The type parameters of the component the path's first segment names, in order, e.g.
    /// `Code` and `Input` for `ComputerComponent`.
    pub params: Vec<String>,
    /// The segment positions at which the context wires a key that matches the missing path at
    /// every other position, with a concrete type there, e.g. `1` for
    /// `@ComputerComponent.Area.Shape` beside `@ComputerComponent.Draw.Shape`.
    pub concrete_positions: Vec<usize>,
}

/// The generic key that a near miss without a parameter's segment should be written as.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeySegment {
    /// The parameter whose segment the near miss lacks, e.g. `Code`.
    pub param: String,
    /// The key written with that segment generic, e.g. `@ComputerComponent.<Code> Code.Shape`.
    pub key: String,
}

/// The generic key for a near miss that lacks one parameter's segment.
///
/// Postcondition: `Some` when the missing path has one segment for the component and one per
/// parameter, the near miss equals it without the segment at a position `i` other than the first
/// and the last, and `concrete_positions` lacks `i`; the parameter is `params[i - 1]`, and the key
/// is the near miss with `<P> P` at position `i`. The first such position decides. `None`
/// otherwise, since a generic key beside a concrete one at that position would overlap it.
pub fn key_segment_fix(facts: KeySegmentFacts) -> Option<KeySegment> {
    let missing = segments(&facts.missing);
    let similar = segments(&facts.similar);
    if missing.len() != facts.params.len() + 1 || similar.len() + 1 != missing.len() {
        return None;
    }
    (1..missing.len() - 1).find_map(|at| {
        let without: Vec<&str> = missing
            .iter()
            .enumerate()
            .filter(|(position, _)| *position != at)
            .map(|(_, segment)| *segment)
            .collect();
        if without != similar || facts.concrete_positions.contains(&at) {
            return None;
        }
        let param = facts.params[at - 1].clone();
        let mut written: Vec<String> = similar
            .iter()
            .map(|segment| (*segment).to_owned())
            .collect();
        written.insert(at, format!("<{param}> {param}"));
        Some(KeySegment {
            key: format!("@{}", written.join(".")),
            param,
        })
    })
}

/// How a segment of a key that the context wires compares with the missing path's segment at the
/// same position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WiredSegment {
    /// The same type as the missing path's segment.
    Same,
    /// A generic segment, which matches any type.
    Generic,
    /// Another concrete type.
    Other,
}

/// The position at which a wired key of the missing path's length keys the path's other segments
/// under a concrete type of its own, for [`KeySegmentFacts::concrete_positions`].
///
/// Postcondition: `Some(i)` when `wired[i]` is the only `Other`, and `None` when no segment or
/// several segments are `Other`.
pub fn concrete_position(wired: &[WiredSegment]) -> Option<usize> {
    let mut others = wired
        .iter()
        .enumerate()
        .filter(|(_, segment)| **segment == WiredSegment::Other)
        .map(|(at, _)| at);
    match (others.next(), others.next()) {
        (Some(at), None) => Some(at),
        _ => None,
    }
}

/// The segments of an `@`-path.
fn segments(path: &str) -> Vec<&str> {
    path.trim_start_matches('@').split('.').collect()
}
