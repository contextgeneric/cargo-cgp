//! Tests for the decision on a loop whose key skips its variable, over a program given as lists.

use cargo_cgp_entry_generics::{ClassifyLoopKeyWithoutVariable as _, LoopKeyWithoutVariable};

use crate::entry_generics::entry_cx::{
    context_entry, in_loop, namespace_entry, program, provider_impl, twin_of,
};

// Property: a loop is reported exactly when the parameter at the caret is of an entry, a table
//   bounds one of its parameters, the key leaves that one out, and the key has a wording.
#[test]
fn a_loop_is_reported_only_with_each_of_its_signs() {
    for signs in 0..16_u32 {
        let [on_entry, has_table, skips, worded] =
            [0, 1, 2, 3].map(|place| signs & (1 << place) != 0);
        let key = match (skips, worded) {
            (true, true) => "@app.ShowComponent",
            (true, false) => "Wrap<U>",
            (false, true) => "@app.T",
            (false, false) => "Wrap<T>",
        };
        let mut entry = in_loop(context_entry(&["U"], key, "Provider"));
        if !on_entry {
            entry.trait_name = "ShowImpl";
        }
        if !has_table {
            entry.bounds = vec![("T", "Sized"), ("T", "Display")];
        }
        let mistake = program(vec![entry]).classify_loop_key_without_variable("T");
        assert_eq!(
            mistake.is_some(),
            on_entry && has_table && skips && worded,
            "of an entry: {on_entry}, a table bounds it: {has_table}, the key skips it: {skips}, \
             the key has a wording: {worded}"
        );
    }
}

// Property: the mistake names the context, the variable that the table bounds, and the key, at the
//   place of either variable and on either impl of the entry.
#[test]
fn both_variables_of_a_loop_give_one_mistake() {
    for key in ["@app.ShowComponent.String", "ShowComponent", "String"] {
        let entry = in_loop(context_entry(&[], key, "Provider"));
        let twin = twin_of(&entry);
        for caret in ["T", "Provider"] {
            for impls in [vec![entry.clone()], vec![twin.clone()]] {
                assert_eq!(
                    program(impls).classify_loop_key_without_variable(caret),
                    Some(LoopKeyWithoutVariable {
                        context: "Person".to_owned(),
                        variable: "T".to_owned(),
                        key: key.to_owned(),
                    })
                );
            }
        }
    }
}

// Property: an entry for every key is no loop that a message can name.
#[test]
fn a_loop_over_every_key_is_left() {
    let mut entry = in_loop(context_entry(&["U"], "T", "Provider"));
    entry.bounds = vec![("U", "ShopNamespace")];
    let found = program(vec![entry]).classify_loop_key_without_variable("U");
    assert_eq!(found, None);
}

// Property: of the entries of one loop, which share the place of its variables, the first decides.
#[test]
fn the_first_entry_of_a_loop_decides() {
    let entry = |name, key| {
        let mut entry = in_loop(context_entry(&[], key, "Provider"));
        entry.name = name;
        entry
    };
    let uses = entry("the entry that uses `T`", "@app.T");
    let skips = entry("the entry that skips `T`", "ShowComponent");
    for (impls, reported) in [
        (vec![skips.clone(), uses.clone()], true),
        (vec![uses, skips], false),
    ] {
        let found = program(impls).classify_loop_key_without_variable("T");
        assert_eq!(found.is_some(), reported);
    }
}

// Property: the first impl of an entry decides, and the impls before it that are of no entry are
//   passed.
#[test]
fn the_first_entry_at_the_caret_decides() {
    let of_loop = in_loop(context_entry(&[], "ShowComponent", "Provider"));
    let mut plain = context_entry(&["T"], "ShowComponent", "ShowWith<T>");
    plain.name = "the plain entry";
    let others = [
        provider_impl(&["T"]),
        namespace_entry(&["T"], "ShowComponent", "ShowWith<T>"),
    ];
    let [provider, registration] = others.map(|mut other| {
        other.name = "another impl";
        other
    });
    for (impls, reported) in [
        (vec![provider, of_loop.clone()], true),
        (vec![registration, of_loop.clone()], true),
        (vec![plain, of_loop], false),
    ] {
        let found = program(impls.clone()).classify_loop_key_without_variable("T");
        assert_eq!(found.is_some(), reported, "{impls:?}");
    }
}
