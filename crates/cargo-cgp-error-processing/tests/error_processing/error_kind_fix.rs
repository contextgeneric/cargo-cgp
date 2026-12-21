//! The fixes of a source error without an error kind, decided over the facts the driver reads.
//!
//! The specification is `error_kind_fix`'s postcondition. The domain is three booleans and five
//! kinds of entry, so the property is checked over every combination.

use cargo_cgp_error_processing::{
    ErrorKindFacts, ErrorRoute, FormatTrait, RaiserEntryFacts, error_kind_fix,
};

const BOOLS: [bool; 2] = [false, true];

/// The entries the facts can hold: none, a redirect whose facts also say it names the raiser, which
/// checks that the redirect wins, a redirect alone, a bare key naming the raiser, and a bare key
/// naming another provider.
fn all_entries() -> Vec<Option<RaiserEntryFacts>> {
    let entry = |redirect_path: Option<&str>, names_raiser| RaiserEntryFacts {
        component: "ErrorRaiserComponent".to_owned(),
        provider: "RaiseAnyhowError".to_owned(),
        redirect_path: redirect_path.map(str::to_owned),
        names_raiser,
    };
    vec![
        None,
        Some(entry(Some("@app.errors"), true)),
        Some(entry(Some("@ErrorRaiserComponent"), false)),
        Some(entry(None, true)),
        Some(entry(None, false)),
    ]
}

/// The format the postcondition gives, written apart from the code.
fn expected_format(display: bool, debug: bool) -> Option<FormatTrait> {
    match (display, debug) {
        (true, _) => Some(FormatTrait::Display),
        (false, true) => Some(FormatTrait::Debug),
        (false, false) => None,
    }
}

/// The route the postcondition gives, written apart from the code.
fn expected_route(entry: &Option<RaiserEntryFacts>) -> Option<ErrorRoute> {
    let entry = entry.as_ref()?;
    if let Some(path) = &entry.redirect_path {
        return Some(ErrorRoute::Redirect { path: path.clone() });
    }
    entry.names_raiser.then(|| ErrorRoute::BareKey {
        component: entry.component.clone(),
        provider: entry.provider.clone(),
    })
}

// Property: the postcondition of error_kind_fix.
#[test]
fn error_kind_fix_follows_the_postcondition_for_every_fact_combination() {
    for local in BOOLS {
        for display in BOOLS {
            for debug in BOOLS {
                for entry in all_entries() {
                    let facts = ErrorKindFacts {
                        local,
                        display,
                        debug,
                        entry: entry.clone(),
                    };
                    let fix = error_kind_fix(facts.clone());
                    assert_eq!(fix.local, local, "local for {facts:?}");
                    assert_eq!(
                        fix.format,
                        expected_format(display, debug),
                        "format for {facts:?}"
                    );
                    assert_eq!(fix.route, expected_route(&entry), "route for {facts:?}");
                }
            }
        }
    }
}
