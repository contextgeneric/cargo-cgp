//! Tests for the decision on how a magic method raises a foreign error, over a program given as
//! lists.

use cargo_cgp_body_mistakes::{
    BodySite, DescribeSource as _, DescribeUndeclaredSource as _, RaisedBy,
};

use crate::body_mistakes::body_cx::{BORROWING, BY_HAND, FOREIGN, HOST, ProgramCx, named, site};

// Property: a source is declared exactly when a bound of the impl around it raises that type by the
//   trait that the function calls, also for one that borrows. A caller that knows of no bound
//   leaves them out.
#[test]
fn a_source_is_declared_by_a_bound_of_its_impl() {
    for source in [FOREIGN, BORROWING] {
        for (raised, is_declared) in [
            (vec![], false),
            (vec![(HOST, true, "String")], false),
            (vec![(BY_HAND, true, source)], false),
            (vec![(HOST, false, source)], false),
            (vec![(HOST, true, source)], true),
            (
                vec![
                    (HOST, true, "String"),
                    (HOST, false, source),
                    (HOST, true, source),
                ],
                true,
            ),
        ] {
            let program = ProgramCx {
                raised: raised.clone(),
                ..ProgramCx::default()
            };
            let place = || site(Some(HOST));
            let undeclared = program.describe_undeclared_source(source, place());
            let found = program.describe_source(source, place());
            assert_ne!(undeclared.raised_by, RaisedBy::DeclaredBound);
            assert_eq!(found.ty, format!("written {source}"));
            let expected = if is_declared {
                RaisedBy::DeclaredBound
            } else {
                undeclared.raised_by
            };
            assert_eq!(found.raised_by, expected, "{raised:?}");
        }
    }
}

// Property: a source without a bound is named at the call, and one that borrows needs a bound over
//   its lifetimes, by the trait for a function that takes the context or for one that does not.
#[test]
fn a_source_that_borrows_needs_a_bound_over_its_lifetimes() {
    let program = ProgramCx::default();
    for (takes_context, trait_name) in
        [(true, "CanRaiseErrorWithContext"), (false, "CanRaiseError")]
    {
        let place = || BodySite::<ProgramCx> {
            takes_context,
            ..site(Some(HOST))
        };
        assert_eq!(program.describe_source(FOREIGN, place()), named(FOREIGN));
        let borrowing = program.describe_source(BORROWING, place());
        let bound = format!("for<'a> {trait_name}<written Misread<'a>>");
        assert_eq!(borrowing.raised_by, RaisedBy::BoundOverLifetimes(bound));
    }
}
