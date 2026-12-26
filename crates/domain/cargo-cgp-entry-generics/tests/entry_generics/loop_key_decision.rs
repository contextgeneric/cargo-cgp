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
            (true, false) => "@?",
            (false, true) => "@app.T",
            (false, false) => "@?.T",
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
    for key in [
        "@app.ShowComponent.String",
        "ShowComponent",
        "String",
        "Wrap<U>",
    ] {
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

// Property: of the entries at the caret, the first that skips the variable under a key with a
//   wording is reported, whatever stands before it, over every order of an entry of each kind.
// Concern: a loop whose first key uses the variable kept the compiler's errors on a later one.
// Handled: every entry at the caret is tried.
#[test]
fn the_first_entry_with_a_mistake_is_reported() {
    let entry = |name, key| {
        let mut entry = in_loop(context_entry(&["U"], key, "Provider"));
        entry.name = name;
        entry
    };
    let mut plain = context_entry(&["T"], "ShowComponent", "ShowWith<T>");
    plain.name = "an entry of no loop";
    let mut registration = namespace_entry(&["T"], "ShowComponent", "ShowWith<T>");
    registration.name = "a registration";
    let kinds = [
        entry("an entry that uses `T`", "@app.T"),
        entry("an entry whose key has no wording", "@?"),
        entry("one that skips `T`", "ShowComponent"),
        entry("another that skips `T`", "String"),
        plain,
        registration,
        provider_impl(&["T"]),
    ];
    for order in orders(kinds.len()) {
        let impls: Vec<_> = order.iter().map(|&place| kinds[place].clone()).collect();
        let found = program(impls.clone()).classify_loop_key_without_variable("T");
        let mut skipping = impls.iter().filter(|found| found.name.contains("skips"));
        let first = skipping.next().expect("two entries skip `T`");
        assert_eq!(
            found.map(|mistake| mistake.key).as_deref(),
            first.first_arg,
            "{order:?}"
        );
    }
}

// Property: without an entry that skips the variable under a key with a wording, nothing is
//   reported.
#[test]
fn entries_without_the_mistake_are_left() {
    for keys in [["@app.T", "@?"], ["@?", "@app.T"]] {
        let [first, mut second] = keys.map(|key| in_loop(context_entry(&["U"], key, "Provider")));
        second.name = "the second entry";
        let found = program(vec![first, second]).classify_loop_key_without_variable("T");
        assert_eq!(found, None, "{keys:?}");
    }
}

/// Every order of `count` places.
fn orders(count: usize) -> Vec<Vec<usize>> {
    let Some(last) = count.checked_sub(1) else {
        return vec![Vec::new()];
    };
    let shorter = orders(last);
    shorter
        .iter()
        .flat_map(|order| {
            (0..=order.len()).map(|at| {
                let mut order = order.clone();
                order.insert(at, last);
                order
            })
        })
        .collect()
}
