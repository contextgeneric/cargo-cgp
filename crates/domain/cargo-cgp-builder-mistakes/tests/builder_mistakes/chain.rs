//! Tests for the way through a composite's chains, over types that are letters.

use cargo_cgp_builder_mistakes::{ChainStep, step_before};

/// The steps that `chains` declare. `"c a, a b"` runs a step on `c` that gives `a`, and one on `a`
/// that gives `b`. Each step is named after its two types, and `"c a=x"` names it `x`.
pub fn steps(chains: &str) -> Vec<ChainStep<char>> {
    let read = |written: &str| {
        let (types, name) = written.split_once('=').unwrap_or((written, ""));
        let mut letters = types.chars().filter(|letter| *letter != ' ');
        let (input, output) = (letters.next(), letters.next());
        let (input, output) = (input.expect("an input"), output.expect("an output"));
        let own = format!("{input}{output}");
        ChainStep {
            method: if name.is_empty() {
                own
            } else {
                name.to_owned()
            },
            input,
            output,
        }
    };
    chains.split(", ").map(read).collect()
}

/// The step to run before `method` for a body at `at`, where `c` is the context: its method, and
/// the type that it gives.
fn before(chains: &str, at: char, method: &str) -> Option<(String, char)> {
    let steps = steps(chains);
    let step = step_before(&steps, 'c', at, method)?;
    Some((step.method.clone(), step.output))
}

/// The answer `method`, which gives `output`.
fn step(method: &str, output: char) -> Option<(String, char)> {
    Some((method.to_owned(), output))
}

// Property: for a chain of steps, a body at any type of it, and a later step of it than the next
//   one, the step before that one in the chain is the answer. For the next step and for each one
//   that the body has run, there is none.
// The chain has four steps, so a body can skip one step, or two.
#[test]
fn in_one_chain_the_step_before_the_called_one_is_the_answer() {
    let chain = "c 1, 1 2, 2 3, 3 4";
    let methods = ["c1", "12", "23", "34"];
    let types = ['c', '1', '2', '3', '4'];
    for (done, at) in types.into_iter().enumerate() {
        for (called, method) in methods.into_iter().enumerate() {
            let expected = (called > done).then(|| (methods[called - 1].to_owned(), types[called]));
            assert_eq!(before(chain, at, method), expected, "{method} at {at}");
        }
    }
}

// Property: only a chain that leads on from the body's type gives the answer, whatever the order of
//   the chains.
// Concern: two chains declare the called step, and the first bound of it is of the other chain.
// Handled: the way starts at the body's type.
#[test]
fn the_chain_of_the_body_gives_the_answer() {
    let first = "c 1=config, 1 2=cache, 2 9=log";
    let second = "c 5=database, 5 6=log, 6 9=cache";
    for chains in [format!("{first}, {second}"), format!("{second}, {first}")] {
        assert_eq!(before(&chains, '5', "cache"), step("log", '6'), "{chains}");
        assert_eq!(before(&chains, '1', "log"), step("cache", '2'), "{chains}");
        // No step `database` runs after `config`, and no step at all after the last one.
        assert_eq!(before(&chains, '1', "database"), None, "{chains}");
        assert_eq!(before(&chains, '9', "cache"), None, "{chains}");
    }
}

// Property: of several ways, the shortest wins, and of those as short, the one whose step stands
//   first.
#[test]
fn the_shortest_way_wins() {
    let far_first = "c 1=config, 1 2=log, 2 9=cache, c 5=database, 5 9=cache";
    assert_eq!(before(far_first, 'c', "cache"), step("database", '5'));
    let as_near = "c 5=database, 5 9=cache, c 1=config, 1 9=cache";
    assert_eq!(before(as_near, 'c', "cache"), step("database", '5'));
}

// Property: a way never runs the called step itself.
// Concern: a composite's own bound can run the step on its own output, which reads as if the step
//   came before itself.
#[test]
fn the_called_step_is_not_its_own_predecessor() {
    let own_bound_first = "9 1=database, c 1=config, 1 9=database";
    assert_eq!(
        before(own_bound_first, 'c', "database"),
        step("config", '1')
    );
    assert_eq!(before("c 1=config, 1 1=database", '1', "database"), None);
    let only_through_itself = "c 1=log, 1 2=config, 2 3=log";
    assert_eq!(before(only_through_itself, 'c', "log"), None);
    assert_eq!(before("x 1=log, 1 2=config, 2 3=log", 'x', "log"), None);
}

// Property: a type that no steps lead to from the context gives no answer, even where bounds lead
//   on from it.
// Concern: a composite's own bounds can run steps on another parameter, which is in no chain.
#[test]
fn a_type_outside_the_chains_gives_no_answer() {
    let beside = "x 1=config, 1 2=database, c 5=cache";
    assert_eq!(before(beside, 'x', "database"), None);
    assert_eq!(before(beside, '1', "database"), None);
    assert_eq!(before(beside, 'z', "database"), None);
    let from_context = "c 1=config, 1 2=database, c 5=cache";
    assert_eq!(before(from_context, 'c', "database"), step("config", '1'));
}

// Property: the search ends on bounds that lead in a circle.
#[test]
fn a_circle_of_bounds_ends() {
    let circle = "c 1=config, 1 2=cache, 2 c=log, 7 8=database";
    assert_eq!(before(circle, '1', "database"), None);
    assert_eq!(before(circle, '1', "config"), step("log", 'c'));
}
