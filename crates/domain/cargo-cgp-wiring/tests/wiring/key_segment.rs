//! The generic key a near miss names when it lacks one of its component's parameter segments.
//!
//! The specification is `key_segment_fix`'s postcondition. The domain is a component with one or
//! two parameters, each near miss that drops one segment of the missing path or changes one, and
//! each set of concretely wired positions, so the property is checked over every combination.

use cargo_cgp_wiring::{
    KeySegment, KeySegmentFacts, WiredSegment, concrete_position, key_segment_fix,
};

/// The missing path's segments for `params`: the component, then one concrete value per
/// parameter.
fn missing_segments(params: &[&str]) -> Vec<String> {
    let values = ["Area", "Shape"];
    let mut segments = vec!["ComputerComponent".to_owned()];
    segments.extend(
        values[values.len() - params.len()..]
            .iter()
            .map(|v| (*v).to_owned()),
    );
    segments
}

/// The near misses: the missing path without each of its segments, and with its last segment
/// renamed, which drops none.
fn near_misses(missing: &[String]) -> Vec<Vec<String>> {
    let mut candidates: Vec<Vec<String>> = (0..missing.len())
        .map(|skip| {
            missing
                .iter()
                .enumerate()
                .filter(|(at, _)| *at != skip)
                .map(|(_, segment)| segment.clone())
                .collect()
        })
        .collect();
    let mut renamed = missing.to_vec();
    *renamed.last_mut().unwrap() = "Circle".to_owned();
    candidates.push(renamed);
    candidates
}

/// Every subset of `0..len`.
fn subsets(len: usize) -> Vec<Vec<usize>> {
    (0..1u32 << len)
        .map(|bits| (0..len).filter(|at| bits & (1 << at) != 0).collect())
        .collect()
}

fn path(segments: &[String]) -> String {
    format!("@{}", segments.join("."))
}

/// The key the postcondition gives, written apart from the code: the first position, other than
/// the component's and the last, whose removal gives the near miss and that is not wired
/// concretely.
fn expected_key(
    missing: &[String],
    similar: &[String],
    params: &[&str],
    concrete: &[usize],
) -> Option<KeySegment> {
    if similar.len() + 1 != missing.len() {
        return None;
    }
    for at in 1..missing.len() - 1 {
        let mut restored = similar.to_vec();
        restored.insert(at, missing[at].clone());
        if restored == missing && !concrete.contains(&at) {
            let param = params[at - 1].to_owned();
            let mut written = similar.to_vec();
            written.insert(at, format!("<{param}> {param}"));
            return Some(KeySegment {
                key: path(&written),
                param,
            });
        }
    }
    None
}

// Property: the postcondition of key_segment_fix.
#[test]
fn key_segment_fix_follows_the_postcondition_for_every_fact_combination() {
    for params in [&["Input"][..], &["Code", "Input"][..]] {
        let missing = missing_segments(params);
        for similar in near_misses(&missing) {
            for concrete in subsets(missing.len()) {
                let facts = KeySegmentFacts {
                    missing: path(&missing),
                    similar: path(&similar),
                    params: params.iter().map(|p| (*p).to_owned()).collect(),
                    concrete_positions: concrete.clone(),
                };
                assert_eq!(
                    key_segment_fix(facts.clone()),
                    expected_key(&missing, &similar, params, &concrete),
                    "key for {facts:?}"
                );
            }
        }
    }
}

// Property: a path whose segment count is not one per parameter plus the component gets no key,
// such as a namespace path under `@app`.
#[test]
fn key_segment_fix_declines_a_path_without_one_segment_per_parameter() {
    let facts = KeySegmentFacts {
        missing: "@app.ComputerComponent.Area.Shape".to_owned(),
        similar: "@app.ComputerComponent.Shape".to_owned(),
        params: vec!["Code".to_owned(), "Input".to_owned()],
        concrete_positions: vec![],
    };
    assert_eq!(key_segment_fix(facts), None);
}

// Property: a handler's key that keys the input alone names the `Code` parameter, with the generic
// key that supplies its segment.
#[test]
fn key_segment_fix_names_the_code_parameter_for_a_handler_key() {
    let facts = KeySegmentFacts {
        missing: "@ComputerComponent.Area.Shape".to_owned(),
        similar: "@ComputerComponent.Shape".to_owned(),
        params: vec!["Code".to_owned(), "Input".to_owned()],
        concrete_positions: vec![],
    };
    assert_eq!(
        key_segment_fix(facts),
        Some(KeySegment {
            param: "Code".to_owned(),
            key: "@ComputerComponent.<Code> Code.Shape".to_owned(),
        })
    );
}

/// Every sequence of wired segments up to three long.
fn all_wired_segments() -> Vec<Vec<WiredSegment>> {
    let kinds = [
        WiredSegment::Same,
        WiredSegment::Generic,
        WiredSegment::Other,
    ];
    let mut all = Vec::new();
    let mut layer: Vec<Vec<WiredSegment>> = vec![vec![]];
    for _ in 0..3 {
        layer = layer
            .into_iter()
            .flat_map(|prefix| {
                kinds.iter().map(move |kind| {
                    let mut next = prefix.clone();
                    next.push(*kind);
                    next
                })
            })
            .collect();
        all.extend(layer.clone());
    }
    all
}

// Property: the postcondition of concrete_position, for every sequence of one to three segments.
#[test]
fn concrete_position_finds_the_only_other_segment() {
    for wired in all_wired_segments() {
        let others: Vec<usize> = (0..wired.len())
            .filter(|&at| wired[at] == WiredSegment::Other)
            .collect();
        let expected = if others.len() == 1 {
            Some(others[0])
        } else {
            None
        };
        assert_eq!(
            concrete_position(&wired),
            expected,
            "position for {wired:?}"
        );
    }
}
