//! Tests for splitting the arguments of a type's text.

use cargo_cgp_rewrite::split_top_level;

// Property: for all lists of up to three of these arguments, the list joined by commas is split
//   into the same arguments.
#[test]
fn a_joined_list_is_split_into_its_arguments() {
    let arguments = [
        "App",
        "'a",
        "&'a (u8, u16)",
        "Vec<(bool, [u8; 2])>",
        "fn(u8, &u16) -> Vec<u8>",
        "'a'",
        "'<'",
        "')'",
        "','",
        r"'\''",
        r"'\\'",
        r"'\u{301}'",
        "Chars<'>', Chars<',', Nil>>",
    ];
    let check = |list: &[&str]| {
        let split = split_top_level(&list.join(","))
            .iter()
            .map(|argument| argument.to_string())
            .collect::<Vec<_>>();
        assert_eq!(split, list, "`{}`", list.join(","));
    };
    for first in arguments {
        check(&[first]);
        for second in arguments {
            check(&[first, second]);
            for third in arguments {
                check(&[first, second, third]);
            }
        }
    }
}
