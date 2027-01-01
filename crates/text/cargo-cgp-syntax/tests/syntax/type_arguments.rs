//! Tests for splitting the arguments of a type's text.

use cargo_cgp_syntax::{split_once_top_level, split_top_level};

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
        "Tagged<{ 1 }, \"a, <b\">",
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

// Property: for all texts `a` and `b`, `a` joined to `b` by a separator is split at that place,
//   whatever `a` holds inside its brackets, strings, and characters. The closing bracket of the
//   whole text can start the separator. Without a separator outside of them, there is no split.
#[test]
fn a_text_is_split_at_the_first_separator_outside_of_its_parts() {
    for first in [
        "App",
        "Shop<<App as HasItem>::Item>",
        "Tagged<\"a: b as c>::\">",
        "Shop<{closure@src/main.rs:5:10: 5:12}>",
        "Chars<'<', Chars<'\"', Nil>>",
        "Shop<fn(u8) -> u8>",
        "View<'_>",
    ] {
        for separator in [": ", " as ", ">::"] {
            for second in ["CanGreet", "CanShow<u8>: a as b>::c"] {
                let text = format!("{first}{separator}{second}");
                let split = split_once_top_level(&text, separator);
                assert_eq!(split, Some((first, second)), "{text}");
            }
            assert_eq!(split_once_top_level(first, separator), None, "{first}");
        }
    }
}
