# Extending the tool

You have an error that `cargo-cgp` words badly, or not at all. What do you have to change? Not every
such error is work for the tool, so
[the first section](#whether-the-tool-should-explain-it) helps you decide that. For a wiring error,
the answer then depends on how the tool can find the mistake, which
[the path of an error](error-path.md) explains:

- **A root cause** is a requirement at which the walk ends, such as a missing field. Add one when
  the tool finds the right requirement and describes it badly.
- **A class of mistake** shows in the form of one error, such as two entries for one key. Add one
  when the error itself tells the mistake, without a walk through the wiring.
- **A question** is something that the code asks the compiler about the program. A new cause or
  class often needs one or two.

Each kind has its steps below. The getters and the source errors serve as examples, because their
crates are small.

## Whether the tool should explain it

Before you change anything, ask one question: does each definition and each table compile by itself,
so that the error appears only where they meet? If so, the error is semantic, and the tool should
explain it. A field that a context lacks is an example, because the provider that reads the field
and the context are each right by themselves.

Otherwise one definition or one table is wrong by itself, as with a misspelled name or a missing
`#[uses]`. Such a local mistake stays with rustc, and the steps below are not for it.
[AGENTS.md](../AGENTS.md#what-the-tool-is-for) has the whole rule, with its exceptions for the
wiring tables and for faults of the tool itself.

## Start with a fixture

Write the program that shows the error before you change the tool. Put it under
[`tests/ui/`](../tests/ui), as [its README](../tests/README.md#adding-a-fixture) describes, and
record today's output:

```sh
CARGO_INCREMENTAL=0 cargo test -p cargo-cgp-ui-tests --test ui -- my_fixture --bless
```

Your change then shows up as a difference in the snapshot. A change that words one program better
can hide the error of another one, so also try
[the variants](../tests/README.md#programs-to-try-with-a-change) that the same README lists.

## Add a question

The code that decides about a mistake links no compiler. It asks its context instead, and a test
answers with plain values. A question therefore has two halves: a trait in the crate that asks, and
a provider in a crate that reads the compiler. This is one of the questions about getters:

```rust
#[cgp_component(ReturnCopyChecker)]
#[prefix(@cargo_cgp.getters in DefaultNamespace)]
#[use_type(HasCopiedReturnType.{CopiedReturn, CopyAnswer})]
pub trait CanCheckReturnCopy {
    fn return_copy(&self, copied: CopiedReturn) -> CopyAnswer;
}
```

1. **Look for the question first.** The crate [`cargo-cgp-facts`](../crates/model/cargo-cgp-facts)
   has the questions that several domains ask.
2. **Write the trait** in the crate of your domain under [`crates/domain/`](../crates/domain), or in
   `cargo-cgp-facts` when several domains need it. Its doc comment says what the answer means and
   what it leaves out. Give it the `#[prefix]` of its neighbors, if they have one.
3. **Write the provider** in the matching crate under [`crates/rustc/`](../crates/rustc). It takes
   the compiler's handle through `HasTcx`, as those in
   [`return_copy.rs`](../crates/rustc/cargo-cgp-rustc-getters/src/return_copy.rs) do.
4. **Wire the provider.** With a prefix, it needs an entry in the provider that gathers the readers
   of its own crate, such as `GetterReaders` in
   [`readers.rs`](../crates/rustc/cargo-cgp-rustc-getters/src/readers.rs). Without one, it needs an
   entry on `RustcCx`, the context that answers for the compiler, in
   [`cargo-cgp-rustc-context`](../crates/rustc/cargo-cgp-rustc-context).
5. **Check the wiring.** Add the component to a `check_components!` of `RustcCx`: in
   `class_wiring.rs` for a class, in `fact_wiring.rs` for a cause, and in `ctx.rs` for a question of
   `cargo-cgp-facts`. The check fails when the entry of step 4 is missing.
6. **Test both halves.** A test of the decision answers the question from plain values, as
   [`getter_cx.rs`](../crates/domain/cargo-cgp-getters/tests/getters/getter_cx.rs) does. A test of
   the provider compiles a small program with the helpers of
   [`cargo-cgp-rustc-testing`](../crates/rustc/cargo-cgp-rustc-testing).

## Add a root cause

A root cause is a struct with the text that its message needs. The crate
[`cargo-cgp-errors`](../crates/domain/cargo-cgp-errors) has a single one, `SourceWithoutErrorKind`,
so it shows every part:

1. **Write the struct** in the crate of its domain, with a variant of the same name in the enum of
   that domain. When some of its facts serve a `help` alone, keep them together in one field. Two
   causes that differ only there count as one.
2. **Give it a code.** Take the next free `CGP-E1xx` from the
   [catalog](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/error-code.md),
   and add its constant to `code.rs`.
3. **Add a variant to [`Leaf`](../crates/model/cargo-cgp-leaf/src/leaf.rs),** with the name of the
   struct.
4. **Word it.** A provider of `CauseDescriber` gives the sentence and the code, and one of
   `CauseHelper` the `help`s. Suggest a fix only where the program confirms that it applies, and do
   not add a `help` that the maintainer has not asked for.
5. **Answer the questions about it** in
   [`shared_wordings.rs`](../crates/model/cargo-cgp-wording-wiring/src/shared_wordings.rs), with one
   entry for each component of the table below.
6. **Recognize it.** A provider of `LeafCaseClassifier` returns the cause for the requirements that
   it explains, as in [`leaf_cases.rs`](../crates/domain/cargo-cgp-errors/src/leaf_cases.rs). Add it
   to the list in [`leaf.rs`](../crates/rustc/cargo-cgp-rustc-context/src/leaf.rs) of the compiler's
   context. An existing case of the domain can also return the new cause. A component that a program
   defines fails for the same reasons as one that ships with `cgp`, so recognize a component by its
   definition or its form rather than by its name. [AGENTS.md](../AGENTS.md#what-the-tool-is-for)
   says which constructs may have a special case.
7. **Test it.** Besides the tests of your own crate, the tests of `cargo-cgp-wording-wiring` cover
   every cause. They fail until the new one joins the leaves in `clear_fix.rs` or
   `leaf_operations.rs`, and its code the list in `codes.rs`.

These are the questions of step 5. Where one does not concern your cause, a shared provider gives
the usual answer:

| Component | What it decides | The usual answer |
| --- | --- | --- |
| `CauseDescriberComponent` | The sentence and the code | None: each cause has its own |
| `CauseHelperComponent` | The `help`s | `NoHelp` |
| `CauseGrouperComponent` | How a headline states several such causes together | `NeverGrouped` |
| `FixClearerComponent` | Which facts serve a `help` alone | `LeaveUnchanged`, for a cause without such facts |
| `CauseReconcilerComponent` | What remains of those facts when two routes lead to the cause | `LeaveUnchanged`, for a cause without such facts |
| `DataStateRecognizerComponent` | Whether the cause is the state of a builder or an extractor | `AnswerNo` |

A cause with such facts names their field in `ResetField` and, for a single fix, in
`KeepAgreedField`. When the field holds several facts, the cause has a provider of its own that
merges them, as in [`reconcile.rs`](../crates/domain/cargo-cgp-errors/src/reconcile.rs).

The other three questions in that file each concern one existing cause. They need no entry for
yours, because [`one_cause.rs`](../crates/model/cargo-cgp-leaf/src/one_cause.rs) answers them for
all of `Leaf`.

The first case that claims a requirement decides it, so the order in the list matters where two
cases would take the same requirement. Add a test for such a pair to
[`leaf_order.rs`](../crates/rustc/cargo-cgp-rustc-context/tests/rustc_context/leaf_order.rs).

## Add a class of mistake

Most classes in the tool word local mistakes. They stay, and new ones are not added without the
maintainer's word.

A class has a struct, a wording, and a stage that recognizes it. The crate
[`cargo-cgp-getters`](../crates/domain/cargo-cgp-getters) has all three for a getter that returns a
type without `Copy`:

1. **Write the struct** in the crate of its domain, and take the next free `CGP-E0xx` in the block
   of its family from the
   [catalog](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/error-code.md#codes).
2. **Word it with two providers.** One of `ClassPlanner` gives the header and the notes, and one of
   `ClassHelper` the `help`s. Each registers itself for the struct with `#[default_impl]`, as shown
   below, so no table needs an entry.
3. **Write the decision,** a `#[cgp_fn]` that returns the struct when the mistake is there and
   `None` otherwise. It asks its context every question about the program, as
   [`getter_copy_decision.rs`](../crates/domain/cargo-cgp-getters/src/getter_copy_decision.rs) does.
4. **Write the stage.** It checks the error's code and message before it asks the compiler anything.
   Early errors arrive while a question could abort the compiler, and the check keeps the stage away
   from them.
5. **Add the stage to the list** in
   [`wiring.rs`](../crates/emitter/cargo-cgp-emitter-context/src/wiring.rs) of the emitter's
   context.
6. **Test it.** Test the wording, the decision, and the stage in your crate. The diagnostic for the
   stage comes from [`cargo-cgp-stage-testing`](../crates/model/cargo-cgp-stage-testing). Then add
   the struct to both lists in `classes.rs` and its code to `codes.rs`, in the tests of
   [`cargo-cgp-wording-wiring`](../crates/model/cargo-cgp-wording-wiring).

This is the planner of the getters, without its body:

```rust
#[cgp_impl(new PlanGetterReturnsNonCopy)]
#[default_impl(GetterReturnsNonCopy in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<GetterReturnsNonCopy> {
    fn plan_class(&self, mistake: &GetterReturnsNonCopy) -> ClassPlan { /* the header */ }

    fn span_policy(&self, _class: &GetterReturnsNonCopy) -> SpanPolicy {
        SpanPolicy::Primary
    }
}
```

Two kinds of class do need an entry in `shared_wordings.rs`. A class that never has a fix takes
`NoClassHelp` there in place of a helper. An enum that only chooses among other classes takes
`UseDispatch`, for its plan and for its `help`s.

### The place of a stage

The first entry of the list claims nothing. It only records where a derive rejected a variant, and
it has to see every error, so a new stage goes after it. Any place there will do, unless the stage
takes an error that a present one takes too. The first of the two then decides, so put the right one
first and say why in a comment. Add a test to
[`stage_order.rs`](../crates/emitter/cargo-cgp-emitter-context/tests/emitter_context/stage_order.rs)
that runs both stages alone, and then the whole list.

A stage can also drop an error that only repeats another mistake. It returns `Claim::Drop` and needs
no class. Make sure that the other mistake is always reported, because a dropped error leaves no
trace.

### Names that do not resolve

A stage cannot handle a name in the wiring that does not resolve, because that error arrives before
the compiler can read the wiring. A pass after name resolution rewords these errors, in
[`cargo-cgp-rustc-wiring-names`](../crates/rustc/cargo-cgp-rustc-wiring-names). A new class of this
kind joins that pass, and becomes a variant of the enum `UnresolvedWiringName` in
[`cargo-cgp-wiring-names`](../crates/domain/cargo-cgp-wiring-names). Its struct, its code, and its
wording follow the steps above.

## Before you open a pull request

Run the checks from the [README](../README.md#development), and look at each changed snapshot. A
snapshot that your change does not explain is a sign that it reaches further than you meant.

The rules for new code and new crates are in [AGENTS.md](../AGENTS.md#code-organization). The
[knowledge base](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/README.md)
describes every code, cause, and class, so a change here comes with one there. Its
[table of tasks](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/implementation/README.md#which-documents-a-task-needs)
names the documents for each kind of change.
