//! Which types the impl behind a requirement is written for.

use cargo_cgp_walk::CanRecognizeImplSubject as _;

use crate::rustc_solver::support::{clause, with_subject};

// Property: an impl is for a type when its header writes the form of `Self`, by a name or without
//   one, whatever the parameters inside it. One whose `Self` is a bare parameter is not, and
//   neither is a requirement without an impl.
// Property: where both kinds match, the answer is about the impl that the requirement is read
//   through, which is the one for the type.
#[test]
fn an_impl_is_for_a_type_when_its_header_writes_the_form() {
    let blanket = "pub trait IsFew {} pub struct Pack<T>(pub T);\n\
                   pub trait IsKept {} impl<T: IsFew> IsKept for T {}";
    let special = "pub struct Pack<T>(pub T);\n\
                   pub trait IsFew {} pub trait IsKept {}\n\
                   impl<T: IsFew> IsKept for Pack<T> {}\n\
                   impl<T: IsFew> IsKept for &T {}\n\
                   impl<T: IsFew> IsKept for (T, T) {}";
    let both = "pub trait IsFew {} pub struct Pack<T>(pub T);\n\
                pub trait IsKept {} impl<T: IsFew> IsKept for T {}\n\
                impl IsKept for Pack<u8> {}";
    for (items, ty, expected) in [
        (blanket, "Pack<u8>", false),
        (special, "Pack<u8>", true),
        (special, "&'static u8", true),
        (special, "(u8, u8)", true),
        (special, "u8", false),
        (both, "Pack<u8>", true),
        (both, "Pack<i8>", false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            let kept = clause(cx, "IsKept", &[subject]);
            assert_eq!(
                cx.is_met_by_impl_for_type(kept),
                expected,
                "{ty} in {items}"
            );
        });
    }
}
