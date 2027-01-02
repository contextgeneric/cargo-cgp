//! Tests for the decision on a loop whose key skips its variable, over a program given as lists.

use cargo_cgp_entry_generics::{
    ClassifyLoopKeyWithoutVariable as _, EntryTable, LoopKeyWithoutVariable,
};

use crate::entry_generics::entry_cx::{
    context_entry, in_loop, namespace_entry, program, provider_impl, twin_of,
};

// Property: a loop is reported exactly when the parameter at the caret is of an entry, a table
//   bounds one of its parameters, the key leaves that one out, and the key has a wording. The entry
//   is one of a context or of a namespace.
#[test]
fn a_loop_is_reported_only_with_each_of_its_signs() {
    for signs in 0..32_u32 {
        let [on_entry, has_table, skips, worded, in_context] =
            [0, 1, 2, 3, 4].map(|place| signs & (1 << place) != 0);
        let key = match (skips, worded) {
            (true, true) => "@app.ShowComponent",
            (true, false) => "@?",
            (false, true) => "@app.T",
            (false, false) => "@?.T",
        };
        let of_table = if in_context {
            context_entry
        } else {
            namespace_entry
        };
        let mut entry = in_loop(of_table(&["U"], key, "Provider"));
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
             the key has a wording: {worded}, in a context: {in_context}"
        );
    }
}

// Property: the mistake names the table that the loop is in, the variable that the loop's own table
//   bounds, and the key, at the place of either variable and on either impl of a context's entry.
//   It comes with that impl at both places.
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
        let of_namespace = in_loop(namespace_entry(&[], key, "Provider"));
        let person = || EntryTable::Context("Person".to_owned());
        let namespace = EntryTable::Namespace("AppNamespace".to_owned());
        for (found, table) in [
            (entry, person()),
            (twin, person()),
            (of_namespace, namespace),
        ] {
            for caret in ["T", "Provider"] {
                assert_eq!(
                    program(vec![found.clone()]).classify_loop_key_without_variable(caret),
                    Some((
                        found.name,
                        LoopKeyWithoutVariable {
                            table: table.clone(),
                            variable: "T".to_owned(),
                            key: key.to_owned(),
                        }
                    ))
                );
            }
        }
    }
}

// Concern: a registration copies the bounds of its provider's impl, which can name a table too.
// Handled: the impl of the provider beside it tells a registration.
// Property: a registration is no entry of a loop, whatever bounds it copies.
#[test]
fn a_registration_is_no_loop() {
    let registration = in_loop(namespace_entry(&[], "ShowComponent", "ShowWith<T>"));
    let impls = vec![registration, provider_impl(&["T"])];
    assert_eq!(program(impls).classify_loop_key_without_variable("T"), None);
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
//   wording is reported, with its impl, whatever stands before it, over every order of an entry of
//   each kind.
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
            found
                .as_ref()
                .map(|(entry, mistake)| (*entry, &*mistake.key)),
            first.first_arg.map(|key| (first.name, key)),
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
