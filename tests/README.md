# cargo-cgp UI tests: the fixtures that pin every error class

This directory holds the UI test fixtures for `cargo-cgp`: small, standalone CGP programs, each
compiled through the tool and compared against committed snapshots of its output. It is modeled on
Clippy's `tests/ui/`. The fixtures are the canonical reproductions of CGP's post-codegen error
classes: `cgp`'s
[error catalog](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/README.md)
has a document for each class, and the class's fixtures are here, in a directory of its name.

**[Website](https://contextgeneric.dev/docs/tooling/cargo-cgp/) · [Error codes](https://contextgeneric.dev/docs/tooling/cargo-cgp/error-codes) · [Reading the output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output)**

For how the fixtures fit into the project's testing (the unit tests, the harness mechanics, the
toolchain caveat, and the comparison with Clippy), see the
[Testing](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/implementation/testing/README.md)
implementation document. This README is the quick operational guide.

## Layout

Each fixture `<name>.rs` has three snapshots beside it: `<name>.cgp.stderr`, the tool's rendered
output; `<name>.rust.stderr`, what plain `cargo check` prints for the same program (the
untransformed "before"); and `<name>.expand.rs`, the Rust the fixture's CGP macros generate, as
`cargo cgp expand` shows it. A fixture marked `//@json` also has `<name>.cgp.json`, the compiler
messages of the tool's JSON output. A snapshot depends only on the fixture's content, never on its
directory, so moving a fixture needs no re-bless.

**Fixtures are grouped by the error class they reproduce**, so a fixture moves only when its class
changes, never when the tool's message for it improves. The class directories under [`ui/`](ui)
mirror the error catalog:

- [`ui/checks/`](ui/checks): failures a check trait surfaces, one directory per class
  (`check-trait-failure/`, `check-tables/`, `enum-dispatch/`, `higher-order-provider-layer/`,
  `ordinary-trait-bound/`, `unregistered-namespace-path/`, `verbose-cascade/`). The largest,
  `check-trait-failure/`, keeps concept sub-directories such as `fields/`, `providers/`, and
  `missing-wiring/`.
- [`ui/hidden/unsatisfied-dependency/`](ui/hidden/unsatisfied-dependency): an unmet dependency
  reached by calling a method rather than through a check, whose cause plain `cargo check` hides.
- [`ui/lowering/`](ui/lowering): failures in what a macro lowered the user's input into, among
  them `undeclared-dependency/` (a trait, inner provider, or abstract type a definition uses
  without declaring it), `wrong-component-half/` (a construct that names or sits on the wrong half
  of a component, such as a consumer trait where its provider trait belongs), and
  `module-type-parameters/` (a `#[cgp_module]` type that leaves a parameter unused, lacks an
  outlives bound, or names `Self` in a signature without `Self: Sized`, and an open import whose
  pin takes the wrong arguments), and `module-type-uses/` (a module type that a program uses
  without an open import or without its context).
- [`ui/wiring/`](ui/wiring): structural wiring failures, such as conflicting wiring, orphan-rule
  violations, cycles, and unconstrained generics, with `dispatch-overlap/` (an impl beside that of
  a dispatch macro) and `unresolved-wiring-name/` (a wiring key, value, provider, or context
  that names nothing, or the wrong kind of item).
- [`ui/data/extensible-data/`](ui/data/extensible-data): a builder, extractor, or cast applied in a
  state its value does not allow, or to a type without the data derive it needs.
- [`ui/uncataloged/`](ui/uncataloged): mistakes that the catalog does not cover, one directory per
  class: `implicit-arguments/`, `macro-defects/` (mistakes a `cgp` macro mishandles),
  `handle-error-bodies/` (mistakes in a `#[handle_error]` body, or in a body that needs the
  attribute), and `log-fields/` (a log field whose value is not a `LogValue`). Most of them
  are [local mistakes](../AGENTS.md#what-the-tool-is-for), and the directory takes no new ones.

Three more directories hold fixtures that belong to no error class:

- [`ui/ok/`](ui/ok): correctly wired programs that compile clean.
- [`ui/pass-through/`](ui/pass-through): plain Rust errors in which nothing CGP is at fault, which
  the tool must render exactly as plain `cargo check` does.
- [`ui/robustness/`](ui/robustness): how the tool degrades when the compilation fails under it, such
  as a compiler crash or a fatal error while it holds diagnostics, which must still print every
  error. The unit tests of `cargo-cgp-emitter` pin how the tool recovers from a panic of its own. A
  program that makes the emitter panic is a defect, so its fixture belongs under its error class.

Every fixture name is unique across the tree, so `find tests/ui -name '<name>.rs'` locates any
fixture.

## The fixture header

A fixture opens with a `//!` comment stating what it demonstrates and the mistake behind it, then
declares **directives**: line comments starting with `//@`, which the compiler ignores and the
harness reads. Every error fixture (everything outside `ok/`, `pass-through/`, and `robustness/`)
declares two:

```rust
//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E110
```

- `//@quality:` records how well the tool presents the error today: `acceptable` (the tool leads
  with the cause), `usability` (the cause is present but buried), `hidden` (the cause is absent from
  the output), or `local` (a [local mistake](../AGENTS.md#what-the-tool-is-for) that the tool does
  not explain, or explains in part, and whose message stays as it is). A local mistake whose message
  leads with the cause is `acceptable`. Improving a message changes this field, not the fixture's
  directory. The fixtures with `usability` or `hidden` show what is still open: a semantic error, a
  mistake in a wiring table that is hard to read, or a fault of the tool.
- `//@codes:` lists the exact set of `[CGP-Exxx]` codes the tool's output carries, or `none`. The
  harness fails a fixture whose output gains or loses a code.

Five more directives are used where they apply:

- `//@aux-build: <crate>`: build an auxiliary crate and depend on it (see below).
- `//@rewrites-falsely: <reason>`: a `pass-through/` fixture whose output still differs from plain
  rustc's, for a fix still to come or a documented limitation; its snapshots pin today's output, and
  a fix that closes the difference removes the marker.
- `//@varies-under-threads: <reason>`: a fixture whose output varies between runs when rustc's front
  end runs on several threads, such as a query cycle that starts from whichever item a thread
  reached first; a run under `--threads` other than one skips the tool's snapshots for it and keeps
  its checks.
- `//@json`: also run the JSON pass.
- `//@env: <KEY>=<VALUE>`: set an environment variable for the tool's runs. A `robustness/`
  fixture sets `RUSTFLAGS=-Ztreat-err-as-bug=2` this way to make the compiler crash.

An unknown directive, or a known one written with a space after `//`, is rejected rather than
ignored.

## The checks

Beside the three snapshot comparisons, each fixture runs these checks:

- **Exit status:** the tool and plain `cargo check` must agree on whether the fixture compiles.
- **Expand status:** `cargo cgp expand` must fail exactly when it reported an error.
- **Pass-through:** for a fixture under `pass-through/`, the tool's output must hold the same
  diagnostics as plain rustc's, each as many times, in any order, since the tool prints in its own
  order.
- **Header:** an error fixture must declare its quality, and its `//@codes:` must match the output.
- **Timeout:** every command must finish within the deadline, ten minutes unless `--timeout` sets
  another; one that runs past it is killed with its children and fails the fixture.

A mismatch prints a line diff for each failing pass, and a missing snapshot fails rather than
passing as empty.

## Cross-crate fixtures

Most fixtures are one standalone crate depending only on `cgp`. Some need more: a cross-crate
scenario, such as the orphan rule or cross-crate coherence, exists only *between* crates, and a
fixture may need a crate beside `cgp`, such as an error backend. For these, the harness supports
**auxiliary crates**. A fixture opts in with a directive naming a companion crate:

```rust
//@aux-build: cgp-test-crate-a
```

The named crate's source lives under
[`crates/cargo-cgp-ui-tests/auxiliary/`](../crates/cargo-cgp-ui-tests/auxiliary). The harness
materializes it against the sibling `cgp` checkout (generating its manifest so its `cgp` path
resolves) and adds it as a path dependency of the throwaway crate before compiling. A fixture may
declare several. The auxiliary crates and the fixtures they back:

- `cgp-test-crate-a` (upstream: a foreign namespace, component, and getter) and `cgp-test-crate-b`
  (downstream: the orphan-safe wirings against it). They back the foreign registrations in
  [`ui/wiring/orphan-rule/`](ui/wiring/orphan-rule), the `upstream_*` fixtures,
  [`ui/wiring/unconstrained-generic/for_loop_upstream_table_of_types.rs`](ui/wiring/unconstrained-generic/for_loop_upstream_table_of_types.rs),
  and the clean [`ui/ok/cross_crate_wiring.rs`](ui/ok/cross_crate_wiring.rs). The second one alone
  backs
  [`ui/wiring/unresolved-wiring-name/component_key_of_indirect_dependency.rs`](ui/wiring/unresolved-wiring-name/component_key_of_indirect_dependency.rs),
  through the provider trait of the first one that it re-exports without its key.
- `cgp-test-foreign-pipeline`: a pipeline context and its wiring for the `foreign_context_*` fixtures
  in [`ui/hidden/unsatisfied-dependency/`](ui/hidden/unsatisfied-dependency), whose root cause the
  tool recovers though the context is defined in another crate, and for
  `glob_imported_error_under_crate_named_module`.
- `cgp-test-dispatch-traits` (upstream: `#[cgp_auto_dispatch]` traits with no implementor, plus a
  `#[cgp_computer]` and a `#[cgp_producer]`) and `cgp-test-dispatch-shapes` (payloads implementing
  those traits and an enum over them). They back the clean
  [`ui/ok/cross_crate_dispatch_enum.rs`](ui/ok/cross_crate_dispatch_enum.rs) and
  [`ui/ok/cross_crate_dispatch_payloads.rs`](ui/ok/cross_crate_dispatch_payloads.rs). The first one
  alone backs
  [`ui/wiring/dispatch-overlap/auto_dispatch_impl_of_foreign_trait.rs`](ui/wiring/dispatch-overlap/auto_dispatch_impl_of_foreign_trait.rs),
  which implements its `HasShape` for an extensible enum.
- `cgp-test-component-library` (a user library over `cgp-test-crate-a`: a component in its own
  `direct` module, and `cgp-test-crate-a` re-exported whole as `core`). It backs
  [`ui/wiring/unresolved-wiring-name/provider_header_dependency_key_not_imported.rs`](ui/wiring/unresolved-wiring-name/provider_header_dependency_key_not_imported.rs),
  whose provider headers import a dependency's provider trait without its key, and, with
  `cgp-test-crate-a` beside it,
  [`ui/wiring/unresolved-wiring-name/component_import_fix.rs`](ui/wiring/unresolved-wiring-name/component_import_fix.rs),
  whose import fix is only maybe correct for a key two public paths reach, and
  [`ui/wiring/unresolved-wiring-name/derived_component_fix_two_paths.rs`](ui/wiring/unresolved-wiring-name/derived_component_fix_two_paths.rs),
  whose provider header needs such a key.
  Its private module `sealed` holds a component whose provider trait alone is public, for
  [`ui/wiring/unresolved-wiring-name/component_key_private.rs`](ui/wiring/unresolved-wiring-name/component_key_private.rs),
  [`ui/wiring/unresolved-wiring-name/component_key_private_beside_own_type.rs`](ui/wiring/unresolved-wiring-name/component_key_private_beside_own_type.rs),
  and
  [`ui/wiring/unresolved-wiring-name/component_key_private_shapes.rs`](ui/wiring/unresolved-wiring-name/component_key_private_shapes.rs).
  Its private module `internals` holds a component that nothing exports, for
  [`ui/wiring/unresolved-wiring-name/component_key_hidden_with_its_traits.rs`](ui/wiring/unresolved-wiring-name/component_key_hidden_with_its_traits.rs),
  and one whose consumer trait alone is public, which `component_key_private_shapes.rs` wires.
  Its public module `mints` holds one whose provider trait alone is at the root too, for
  [`ui/wiring/unresolved-wiring-name/provider_header_crate_root.rs`](ui/wiring/unresolved-wiring-name/provider_header_crate_root.rs).
  Its private module `tallies` holds a component whose consumer trait is public under a new name, for
  [`ui/lowering/undeclared-dependency/undeclared_trait_reexported_name.rs`](ui/lowering/undeclared-dependency/undeclared_trait_reexported_name.rs).
  Its public module `counts` holds one whose consumer trait the root re-exports under a second name, for
  [`ui/lowering/undeclared-dependency/undeclared_trait_two_public_names.rs`](ui/lowering/undeclared-dependency/undeclared_trait_two_public_names.rs)
  and [`ui/lowering/undeclared-dependency/undeclared_items_under_imported_names.rs`](ui/lowering/undeclared-dependency/undeclared_items_under_imported_names.rs).
  Its private module `parcels` holds a component whose provider trait is public under a new name, for
  [`ui/lowering/undeclared-dependency/missing_use_provider_reexported_names.rs`](ui/lowering/undeclared-dependency/missing_use_provider_reexported_names.rs).
  Its private module `freights` holds a component that requires a getter and an abstract type, whose
  traits and provider trait are public under new names, for
  [`ui/lowering/undeclared-dependency/self_type_reexported_trait.rs`](ui/lowering/undeclared-dependency/self_type_reexported_trait.rs),
  [`ui/lowering/undeclared-dependency/supertrait_missing_uses_reexported_names.rs`](ui/lowering/undeclared-dependency/supertrait_missing_uses_reexported_names.rs), and
  [`ui/lowering/unresolved-imported-type/use_type_unknown_assoc_reexported_trait.rs`](ui/lowering/unresolved-imported-type/use_type_unknown_assoc_reexported_trait.rs).
  Its public module `badges` holds a `#[cgp_module]` whose one type holds the other, for
  [`ui/lowering/module-type-uses/cgp_module_types_of_dependency.rs`](ui/lowering/module-type-uses/cgp_module_types_of_dependency.rs).
  Its public module `grades` holds a component and an abstract type with a parameter each, for a
  glob import in
  [`ui/checks/check-trait-failure/missing-wiring/entries_without_open_by_glob.rs`](ui/checks/check-trait-failure/missing-wiring/entries_without_open_by_glob.rs).
- `cgp-test-plain-macros`: attribute macros of a crate with no `cgp` dependency, whose expansions
  fail the way a CGP macro's can. They back
  [`ui/pass-through/generated_lifetime_without_cgp.rs`](ui/pass-through/generated_lifetime_without_cgp.rs)
  and
  [`ui/pass-through/attribute_splice_without_cgp.rs`](ui/pass-through/attribute_splice_without_cgp.rs),
  which pin that a crate without CGP keeps the suggestions the tool drops in one with it, and
  [`ui/pass-through/respanned_token_suggestion.rs`](ui/pass-through/respanned_token_suggestion.rs),
  which pins that a CGP crate keeps a suggestion at a token an attribute macro re-spanned, and
  [`ui/pass-through/function_macro_suggestion.rs`](ui/pass-through/function_macro_suggestion.rs),
  which pins that it keeps one at the end of a function-like macro's call.
- `cgp-test-error-std`: re-exports the `cgp-error-std` backend from a sibling `cgp-crates` checkout,
  through the `__CGP_CRATES_DIR__` placeholder. The backend names `cgp` by Git, so every throwaway
  crate's manifest patches that Git source to the sibling `cgp` checkout. It backs
  [`ui/checks/check-trait-failure/errors/string_routed_to_raise_provider.rs`](ui/checks/check-trait-failure/errors/string_routed_to_raise_provider.rs),
  which routes a `String` to the backend's raise provider.
  [`user_error_routed_to_raise_provider`](ui/checks/check-trait-failure/errors/user_error_routed_to_raise_provider.rs)
  routes a user's error type there instead. Four more fixtures in
  [`ui/checks/check-trait-failure/errors/`](ui/checks/check-trait-failure/errors) raise such a type
  on contexts that wire the backend in other ways: `user_error_raised_under_default_namespace`,
  `user_error_routed_through_open_entry`, `user_error_routed_through_redirect_path`, and
  `raise_provider_in_several_contexts`. Three fixtures in
  [`ui/hidden/unsatisfied-dependency/`](ui/hidden/unsatisfied-dependency) wire the backend for a
  `#[handle_error]` call: `error_backend_path_without_namespace`,
  `error_backend_wired_by_key_without_context`, and `user_error_raised_through_generic_source`.

One mistake compiles clean under the tool: two namespaces that inherit from each other, while no
context uses them, pinned by
[`namespace_inheritance_cycle`](ui/wiring/namespace-inheritance-cycle/namespace_inheritance_cycle.rs).
Stable `rustc` rejects it with an `E0275` overflow, but the pinned nightly uses the next-generation
trait solver, which accepts it, so both snapshots are empty. It is a *missing* error rather than a
suppressed cause, and a documented limitation of checking with that solver (see
[The injected flags](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/implementation/driver/flags.md#choosing-the-trait-solver)).
Its exit-status check fails if a later nightly makes the two commands disagree.

## Running

The suite is a custom Rust test harness in the [`cargo-cgp-ui-tests`](../crates/cargo-cgp-ui-tests)
crate, modeled on Clippy's `compile-test`. Run it with `cargo test`:

```sh
cargo test -p cargo-cgp-ui-tests            # run the whole suite
```

To filter, bless, print, or list, pass an argument to the harness, targeting `--test ui` so the
flag is not also handed to the crate's other tests:

```sh
cargo test -p cargo-cgp-ui-tests --test ui -- wiring/      # only fixtures whose path contains "wiring/"
cargo test -p cargo-cgp-ui-tests --test ui -- --bless      # regenerate the snapshots
cargo test -p cargo-cgp-ui-tests --test ui -- -j 4         # check at most 4 fixtures at once
cargo test -p cargo-cgp-ui-tests --test ui -- --threads default --iterations 3  # under threads, three times
cargo test -q -p cargo-cgp-ui-tests --test ui -- --print unsatisfied_dependency  # raw output of all three passes
cargo test -q -p cargo-cgp-ui-tests --test ui -- --list | grep -E "^(usability|hidden)"  # the fixtures still to improve
```

Fixtures are checked in parallel across a pool of workers, one throwaway crate each, with
`--jobs`/`-j` setting the count (default: the machine's parallelism, capped at 16). Each fixture's
result prints the moment it finishes, so the run streams in completion order. Snapshots are blessed
under the toolchain the repository pins, so a toolchain bump can require a re-bless. They are also
blessed with `CARGO_INCREMENTAL=0`, as CI runs the suite. Set it for a full run and for every bless,
since rustc lays out the labels of some fixtures differently when it compiles incrementally, which
is cargo's default.

By default the tool's passes run rustc's front end on one thread. `--threads N` adds
`-Zthreads=N` to their `RUSTFLAGS`, after the ambient value or a fixture's `//@env:` one, while
`--threads default` adds nothing, so rustc picks its own count as a user's check does. The driver
sets no thread count of its own, so this flag decides. Every snapshot must hold in each mode, which
is how a parallel run shows that the tool's output does not depend on the threads.

Output that depends on thread timing may differ on only some runs, so `--iterations K` runs each
fixture's passes up to K times and reports the first iteration that fails; a bless runs once. Plain
`cargo check` stays on one thread in every mode, because the harness appends `-Zthreads=1` to its
`RUSTFLAGS`, and so `.rust.stderr` keeps rustc's sequential order. CI runs the suite once on one
thread and once with `--threads default --iterations 3`. It also runs the fixtures under
[`ui/uncataloged/log-fields/`](ui/uncataloged/log-fields), and those with `provider_header` or
`implicit_conflicting` in their name, with `CARGO_INCREMENTAL=1`, since the tool compares places
there that an incremental compilation marks with their items.

## Adding a fixture

First ask [whether the tool should explain the error](../AGENTS.md#what-the-tool-is-for). A fixture
shows a semantic error, or pins the repair of a fault of the tool itself, such as a lost error. A
local mistake gets none.

Put a new `<name>.rs` in the directory of the error class it reproduces (or `ok/` for a clean
compile, `pass-through/` for a plain Rust error, `robustness/` for a failure of the tool itself),
with a name no other fixture uses. Give it a `fn main`, since the harness compiles it as a binary.
Open it with a `//!` comment stating what the scenario demonstrates and the mistake behind it,
linking the
[CGP error class](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/README.md)
it reproduces and, for a problem case, the
[issue](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/README.md)
it exposes. Follow it with the `//@quality:` and `//@codes:` directives. `cgp` is available to every
fixture, so a fixture may `use cgp::prelude::*;` with no setup.

Then run `CARGO_INCREMENTAL=0 cargo test -p cargo-cgp-ui-tests --test ui -- --bless`, which writes
the snapshots, and review them before committing. The `.expand.rs` is worth reading as carefully as
the `.stderr` pair: it shows the code the fixture's macros generate, so a surprise there, such as a
construct left as a raw type-level spine, is a finding of its own.

Two catalogs in the knowledge base describe what a fixture shows, so a new fixture changes them too:

- **The error catalog:** correct each sentence of the class document that the fixture's output
  contradicts. When a `cgp` change alters the class, update the fixture and the class document
  together.
- **The tool's
  [error codes](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/error-code.md):**
  compare the entry of each code that the fixture shows with the output, such as its `help`, and
  correct the entry where they differ. An entry names no single fixture, so search the catalog for
  the code.

## Programs to try with a change

A change to the tool can read right on the program it was written for and still hide the error of
another one. Before you add a fixture, try variants of its program with the tool from before your
change and with the new one, and compare the two outputs. An error that only the old output has
needs an explanation, namely another error of the same program that covers its cause.

These variants have found the most mistakes:

- **A second mistake:** beside the mistake that your change words, give the program a missing
  field, a field of another type, a bound that is not met, or a component that is not wired. Also
  pass the value of a failing call to a function that needs a trait which the value lacks. Both
  mistakes should still show, since a change that drops an error can take a second one with it.
- **Other instances:** use the same provider for another type, component, or argument, and give one
  of the uses a mistake that the others lack.
- **Renamed imports:** import the trait, the macro, or the component's key under another name,
  through a glob, or inside a function. A program can also have two items of one name in two
  modules.
- **Macros of the program:** let a `macro_rules!` macro write the whole definition, take the name
  as an argument, or write two items in one call, and call one macro twice. All that one call
  writes can share a place in the source.
- **Other definitions:** put the mistake into each kind of definition that can hold it, such as a
  `#[cgp_fn]`, a `#[cgp_impl]`, a `#[cgp_module]`, and the default method of a component, and also
  into a closure or a nested function.
- **Generic contexts:** give the context a type parameter, a lifetime, or a `where` clause, and
  check a provider with a parameter of its own.
- **Incremental builds:** run the fixture with `CARGO_INCREMENTAL=1` when your change compares
  places in the source, because rustc then marks each place inside a function with the function's
  item.
- **Threads:** run it with `--threads default --iterations 6` when two errors are at one place,
  since their order can vary.

A variant becomes a fixture when it shows a semantic error that no other fixture has, or a fault of
the tool. One fixture for each finding is enough.

## Rules for the fixtures

Each fixture pins one class and today's output, so a change to the tool shows up as a reviewed
snapshot diff:

- Run the three passes: the tool run, the plain `cargo check` baseline, and the expand run.
- File a fixture under its error class, mirroring the knowledge base's error catalog.
- Record a fixture's output [quality](#the-fixture-header) in its `//@quality:` header.
- Bless a new or changed fixture with the pinned toolchain, and review each diff.
- Format the auxiliary crates' sources directly, because their manifests are templates.
- Run the suite alone with `cargo test -p cargo-cgp-ui-tests` when only the fixtures change.
