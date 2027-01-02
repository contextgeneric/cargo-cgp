# The path of an error

What happens to an error between the moment `rustc` reports it and the moment you read it? The
[README](../README.md#what-it-solves) has a program whose `Rectangle` lacks a `height` field.
`rustc` reports it as an unmet `CanUseComponent` bound, and `cargo cgp check` prints
``[CGP-E001] missing field `height` on `Rectangle` ``. This page follows that error through the
code, and names the file to open at each step.

## From cargo to the driver

`cargo cgp check` runs `cargo check` with a wrapper around `rustc`. The front-end builds that
command in [`command.rs`](../crates/cargo-cgp-front-end/src/launch/command.rs), which names the
driver in `RUSTC_WORKSPACE_WRAPPER`. Cargo then calls the driver for each crate of the workspace,
and the plain `rustc` for the dependencies.

The driver runs the real compiler inside its own process. Its
[`run.rs`](../crates/cargo-cgp-driver/src/run.rs) adds a flag that keeps long types whole. Its
[`callbacks.rs`](../crates/cargo-cgp-driver/src/callbacks.rs) replaces the compiler's emitter, which
receives every error, with one of the tool's. From here on, everything happens inside the compiler,
where the tool can still ask questions about the program.

## Waiting for the analysis

`rustc` reports the unmet bound of `Rectangle` while it type-checks the crate. The tool must not ask
the compiler anything at that moment, because `rustc` holds a lock on its errors, and such a
question may need the same lock. So the emitter puts the error in a queue
([`deferred.rs`](../crates/emitter/cargo-cgp-emitter/src/deferred.rs)). Once the analysis is over,
it sorts the queue and transforms the errors one after the other.

An error that arrives before the analysis is transformed at once. One group of these needs special
care: the names in the wiring that do not resolve. The compiler cannot answer questions about the
wiring yet when they arrive. The emitter therefore buffers them as `rustc` wrote them, and
[`after_expansion.rs`](../crates/emitter/cargo-cgp-emitter-context/src/after_expansion.rs) rewrites
them there after name resolution.

## The stages

[`transform.rs`](../crates/emitter/cargo-cgp-emitter/src/transform.rs) decides what becomes of each
error. It first offers the error to a list of **stages**. Most stages recognize one class of mistake
by the error's code and text, and then confirm it by asking the compiler. The first stage that
claims an error decides it, either by rewriting the error or by dropping it as a consequence of
another one. The list is in [`wiring.rs`](../crates/emitter/cargo-cgp-emitter-context/src/wiring.rs)
of the emitter's context.

No stage claims the error of `Rectangle`. A missing field can lie behind errors of many forms, so
its form alone does not show the mistake. A getter that returns a `String` by value is different:
its error always comes from the same call in the macro's code. The stage in
[`getter_copy_stage.rs`](../crates/domain/cargo-cgp-getters/src/getter_copy_stage.rs) recognizes
that call and reports `[CGP-E071]`.

## The anchor

An error that no stage claims goes to the **resolver**, in
[`resolve.rs`](../crates/emitter/cargo-cgp-rustc-resolver/src/resolve.rs). The resolver looks for
the requirement that the program failed to meet. For `Rectangle`, `rustc`'s message names the
requirement of a generated trait, so the resolver reads the place of the error instead.

A list of **anchors** reads that place, in
[`anchor_list.rs`](../crates/rustc/cargo-cgp-rustc-context/src/anchor_list.rs). Each anchor knows
one kind of place, such as a method call or a hand-written impl. The error of `Rectangle` is at an
entry of `check_components!`, so the first anchor takes it
([`check_failure.rs`](../crates/rustc/cargo-cgp-rustc-check-anchors/src/check_failure.rs)). It reads
which component the entry checks, and returns the requirement that the entry stands for:
`Rectangle: CanCalculateArea`.

## The walk

The **walk** starts at that requirement and asks the trait solver why it does not hold. The impl
that should apply has bounds of its own. The walk takes each bound that fails and asks the same
question again, in [`node.rs`](../crates/model/cargo-cgp-walk/src/node.rs). For `Rectangle`, it goes
from the consumer trait to the provider `RectangleArea`, then to the two getters that read the
field, and ends at a requirement without an impl: `Rectangle` has no field `height`.

A requirement at which the walk ends is a **root cause**. A list of cases tells what kind of cause
it is, in [`leaf.rs`](../crates/rustc/cargo-cgp-rustc-context/src/leaf.rs) of the compiler's
context. The case for fields takes this one and returns a `Field`, one of the variants of the enum
[`Leaf`](../crates/model/cargo-cgp-leaf/src/leaf.rs). The cause holds plain data and nothing of the
compiler's, so the code that words it can be tested without a compiler.

## The message

The walk returns a [`Resolved`](../crates/model/cargo-cgp-leaf/src/resolved.rs): the trait that
failed, and each cause with the steps that lead to it. The function `plan_resolved` turns it into a
message, in [`diagnosis_plan.rs`](../crates/model/cargo-cgp-diagnosis-plan/src/diagnosis_plan.rs).
It chooses the headline with its `CGP-E` code and collects the `help`s. The sentence about the field
comes from the crate of its domain, `cargo-cgp-fields`. The table `SharedWordings` names the
provider of each such sentence, in
[`shared_wordings.rs`](../crates/model/cargo-cgp-wording-wiring/src/shared_wordings.rs).

The resolver can also find no cause. A simpler rewrite then works on the text of the error alone,
and names the traits behind the generated types that it knows. Where it knows none, the message
stays the one that `rustc` wrote.

## The flush

The finished message is not printed yet. The emitter first cleans up the types in its text and
leaves out an error that it has already reported. It then buffers the rest, in
[`emitter_core.rs`](../crates/emitter/cargo-cgp-emitter/src/emitter_core.rs). When the compilation
ends, the **flush** sorts the buffer and joins errors that share a root cause. Only then does it
draw the tree under `root cause:`, because a tree leaves out what an earlier one has shown
([`render.rs`](../crates/emitter/cargo-cgp-flush/src/render.rs)).

Last, the compiler's own emitter prints the result. It is the one that `rustc` would use for the
same output format, so cargo receives the errors in the form that it expects.

## Following an error yourself

Each program under [`tests/ui/`](../tests/ui) has the text from before and after this path beside
it: `.rust.stderr` has what `rustc` prints, and `.cgp.stderr` what the tool prints. The fixture
`base_area_1`, under `checks/check-trait-failure/fields/`, is close to the program above. To find
the code behind a message, search the crates for its `CGP-E` code. The constant with that code is in
a file `code.rs`, for most codes in the crate of their domain. The code that uses the constant words
the message.

These pages lead on from here:

- [Extending the tool](extending.md) has the steps to add a question, a root cause, or a class of
  mistake.
- The knowledge base's
  [architecture](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/implementation/architecture.md)
  has the groups of crates and the order between them, and its
  [list of crates](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/implementation/crates.md)
  says what each one holds.
