//! Finding near misses: similar field names and similar wiring keys.

use cargo_cgp_similar::{similar_key, similar_name};

// Property: a candidate equal to the target ignoring ASCII case, or within the edit limit counting
//   a swap of adjacent characters as one edit, is a near miss (`similar_name`'s doc).
#[test]
fn a_transposed_or_recased_name_is_a_near_miss() {
    assert_eq!(
        similar_name("frist_name", ["last_name", "first_name"]),
        Some("first_name")
    );
    assert_eq!(similar_name("Height", ["width", "height"]), Some("height"));
    // Case alone is never too far, however many letters it changes.
    assert_eq!(
        similar_name("FIRST_NAME", ["last_name", "first_name"]),
        Some("first_name")
    );
}

// Property: a candidate past the edit limit, or equal to the target, is no near miss
//   (`similar_name`'s doc).
#[test]
fn a_distant_or_identical_name_is_not_a_near_miss() {
    assert_eq!(similar_name("height", ["width"]), None);
    // Two names sharing a long stem stay apart: three edits are more than a slip.
    assert_eq!(similar_name("bar_provider", ["foo_provider"]), None);
    assert_eq!(similar_name("name", ["name"]), None);
}

// Property: for all targets of one or two characters, a candidate is a near miss exactly when it
//   differs from the target and has its letters, in another case or in the reverse order
//   (`similar_name`'s doc).
// Concern: one edit makes any name of one letter out of another, so `x` was similar to `z`.
#[test]
fn a_short_name_is_near_only_its_own_letters() {
    let names = short_names(&['a', 'b', 'A'], 3);
    for target in names.iter().filter(|name| name.len() <= 2) {
        for candidate in &names {
            let reversed: String = candidate.chars().rev().collect();
            let recased = candidate.to_lowercase() == target.to_lowercase();
            let has_its_letters = candidate != target && (recased || reversed == *target);
            assert_eq!(
                similar_name(target, [candidate.as_str()]).is_some(),
                has_its_letters,
                "`{candidate}` for a missing `{target}`"
            );
        }
    }
    assert_eq!(similar_name("z", ["x", "y"]), None);
    assert_eq!(similar_name("id", ["io"]), None);
    assert_eq!(similar_name("id", ["io", "di"]), Some("di"));
}

/// Every name of one to `longest` letters over `letters`.
fn short_names(letters: &[char], longest: usize) -> Vec<String> {
    let mut names = Vec::new();
    let mut of_length = vec![String::new()];
    for _ in 0..longest {
        of_length = of_length
            .iter()
            .flat_map(|name| letters.iter().map(move |letter| format!("{name}{letter}")))
            .collect();
        names.extend(of_length.iter().cloned());
    }
    names
}

// Property: among candidates within the limit, the one closest to the target is returned
//   (`similar_name`'s doc).
#[test]
fn the_closest_name_wins() {
    assert_eq!(similar_name("widht", ["wide", "width"]), Some("width"));
}

// Property: a key that differs from the target in one segment by ASCII case alone is a near miss
//   (`similar_key`'s doc).
#[test]
fn a_key_with_one_segment_recased_is_a_near_miss() {
    assert_eq!(
        similar_key("@app.GreeterComponent", ["@App.GreeterComponent"]),
        Some("@App.GreeterComponent")
    );
}

// Property: a key whose one differing segment is a symbol within `similar_name`'s limit is a near
//   miss (`similar_key`'s doc).
#[test]
fn a_key_with_one_symbol_misspelled_is_a_near_miss() {
    assert_eq!(
        similar_key("@app.GreeterComponent", ["@ap.GreeterComponent"]),
        Some("@ap.GreeterComponent")
    );
}

// Property: a key with one segment more or fewer, other than the last, is a near miss
//   (`similar_key`'s doc).
#[test]
fn a_key_with_a_segment_doubled_or_missing_is_a_near_miss() {
    assert_eq!(
        similar_key(
            "@app.ShowImplComponent.ShowImplComponent.String",
            ["@app.ShowImplComponent.String"]
        ),
        Some("@app.ShowImplComponent.String")
    );
    // A bare component looked up where the program wired it under a prefix.
    assert_eq!(
        similar_key("GreeterComponent", ["@app.GreeterComponent"]),
        Some("@app.GreeterComponent")
    );
}

// Property: two differing type segments, primitives included, or a dropped last segment never make
//   a near miss (`similar_key`'s doc).
#[test]
fn different_types_or_a_dropped_last_segment_are_not_near_misses() {
    // Two type segments name two different types, however close their spelling.
    assert_eq!(
        similar_key("BarProviderComponent", ["BazProviderComponent"]),
        None
    );
    assert_eq!(
        similar_key("@ItemEncoderComponent.u64", ["@ItemEncoderComponent.u32"]),
        None
    );
    // A primitive is a type segment too, not a symbol.
    assert_eq!(
        similar_key(
            "@VariantEncoderComponent.f64",
            ["@VariantEncoderComponent.u64"]
        ),
        None
    );
    // The last segment names what is looked up, so a key without it is another key.
    assert_eq!(similar_key("@app.GreeterComponent", ["@app"]), None);
    // Two segments more is two slips, not one.
    assert_eq!(
        similar_key("GreeterComponent", ["@app.inner.GreeterComponent"]),
        None
    );
    assert_eq!(
        similar_key("@app.GreeterComponent", ["@app.GreeterComponent"]),
        None
    );
}
