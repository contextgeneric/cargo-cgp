[![Crates.io](https://img.shields.io/crates/v/cargo-cgp.svg)](https://crates.io/crates/cargo-cgp)
[![Docs.rs](https://docs.rs/cargo-cgp/badge.svg)](https://docs.rs/cargo-cgp)
![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust 1.96+](https://img.shields.io/badge/rustc-1.96+-blue.svg)
[![Tests](https://github.com/contextgeneric/cargo-cgp/actions/workflows/tests.yml/badge.svg)](https://github.com/contextgeneric/cargo-cgp/actions/workflows/tests.yml)

# cargo-cgp: CGP's error toolchain

**A cargo subcommand that makes the compiler errors of
[Context-Generic Programming (CGP)](https://contextgeneric.dev/) readable.**

`cargo cgp check` stands in for `cargo check`, compiling your workspace through a `rustc` wrapper
that recognizes CGP's errors and rewrites them, much as Clippy layers its own analysis on top of
`rustc`. `cargo cgp check` leads with the root cause for the classes it recognizes. Alongside it,
`cargo cgp expand` shows the Rust your CGP macros generate, with CGP's type-level constructs spelled
the way you wrote them.

**[Website](https://contextgeneric.dev/docs/tooling/cargo-cgp/) · [Installation](https://contextgeneric.dev/docs/tooling/cargo-cgp/installation) · [Reading the output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output) · [Error codes](https://contextgeneric.dev/docs/tooling/cargo-cgp/error-codes) · [crates.io](https://crates.io/crates/cargo-cgp)**

CGP itself is an ordinary library on the stable toolchain. It lets one trait have many
interchangeable implementations and lets each type choose which one it uses: you write that choice
as *wiring* in one place, and the compiler resolves it at compile time, without a runtime lookup.
The [website](https://contextgeneric.dev/) documents CGP itself, while this repository documents the
tool.

## What it solves

A CGP macro expands to ordinary Rust, so the compiler type-checks the *generated* code, not the code
you wrote. When a provider needs a value its context does not supply, the mistake surfaces as an error
about types you never typed, under machinery names like `IsProviderFor` and `CanUseComponent`, with
the missing field written as a nested `Symbol<6, Chars<…>>` type or absent from the output. The tool
reads those diagnostics inside the compiler and rewrites them to name the real cause and the
dependency chain that leads to it. An ordinary Rust mistake inside one definition, such as a
misspelled variable, keeps the message that `rustc` gives it.

A small program with one deliberate mistake shows the difference. A provider computes a rectangle's
area from `width` and `height` fields, but the `Rectangle` context has no `height`:

```rust
use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new RectangleArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}

#[derive(HasField)]
pub struct Rectangle {
    pub width: f64,
    // the `height` field the provider needs is missing:
    // pub height: f64,
}

delegate_components! {
    Rectangle {
        AreaCalculatorComponent: RectangleArea,
    }
}

check_components! {
    Rectangle {
        AreaCalculatorComponent,
    }
}
```

Plain `cargo check` reports an unsatisfied bound on a generated check trait and leaves you to work
out the field from the type and the chain in its notes:

```text
error[E0277]: the trait bound `Rectangle: CanUseComponent<AreaCalculatorComponent>` is not satisfied
   |
   |         AreaCalculatorComponent,
   |         ^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
   |
help: the trait `HasField<Symbol<6, Chars<..>>>` is not implemented for `Rectangle`
      but trait `HasField<Symbol<5, Chars<..>>>` is implemented for it
   = note: required for `UseContext` to implement `FieldGetter<Rectangle, Symbol<6, Chars<..>>>`
   = note: required for `CopyField` to implement `ValueGetter<Rectangle, Symbol<6, Chars<..>>>`
note: required for `RectangleArea` to implement `IsProviderFor<AreaCalculatorComponent, Rectangle>`
   = note: required for `Rectangle` to implement `CanUseComponent<AreaCalculatorComponent>`
note: required by a bound in `__CheckRectangle`
```

`cargo cgp check` names the missing field in its headline, shows the chain that requires it, and says
what to add:

```text
error[E0277]: [CGP-E001] missing field `height` on `Rectangle`
   |
   |         AreaCalculatorComponent,
   |         ^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: root cause: [CGP-E110] missing field `height` on `Rectangle`
           this is required through the dependency chain:
             [CGP-E101] consumer trait impl `CanCalculateArea` for context `Rectangle`
             └─ [CGP-E102] provider trait impl `AreaCalculator` with context `Rectangle` for provider `RectangleArea`
               └─ [CGP-E104] trait impl `ValueGetter<Rectangle, Symbol!("height")>` for `CopyField`
                 └─ [CGP-E104] trait impl `FieldGetter<Rectangle, Symbol!("height")>` for `UseContext`
                   └─ [CGP-E110] missing field `height` on `Rectangle`
   = help: add the field `height` to `Rectangle`
```

The Rust error code stays, so `rustc --explain E0277` still works, and the
[error-code catalog](https://contextgeneric.dev/docs/tooling/cargo-cgp/error-codes) explains each `[CGP-Exxx]`
code. An error the tool does not recognize passes through as `rustc` wrote it. The
[reading guide](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output) walks through the rewritten
output in more detail.

The check runs on a pinned nightly compiler, whose next-generation trait solver reports CGP
dependency errors that stable Rust hides, so its errors can differ from those of your project's own
`cargo check`. The tool does not add a way to build, run, or test, so keep using plain cargo for
those.

## Installing

The tool is two binaries, the `cargo-cgp` front-end you invoke and a `cargo-cgp-driver` that links the
compiler's internals, plus the exact nightly toolchain the driver is built against. It forces that
nightly only for its own check, so your project keeps its toolchain. Install with cargo if you have
rustup, or with Nix.

### With cargo

The front-end builds under the toolchain you already have, which must be Rust 1.96 or newer. Then
`cargo cgp setup` installs the pinned nightly and builds the matching driver against it:

```sh
cargo install --locked cargo-cgp
cargo cgp setup
```

### With Nix

The flake at the repository root builds both binaries against the pinned nightly and wraps them so
they run without rustup:

```sh
nix profile install github:contextgeneric/cargo-cgp/v0.2.0
```

To try the tool without installing it, run the flake from your project's directory. Everything after
`--` goes to the check, and your project's toolchain and `target/` stay untouched:

```sh
nix run github:contextgeneric/cargo-cgp/v0.2.0 -- check
```

The [installation guide](https://contextgeneric.dev/docs/tooling/cargo-cgp/installation) covers updating,
uninstalling, and installing from a source checkout.

## Expanding the generated code

`cargo cgp expand` prints one target after macro expansion, with type-level constructs restored to
macro notation: a field tag reads `Symbol!("width")` rather than the raw `Symbol<5, Chars<…>>` type.
Reach for it when an error names types you never wrote and you need to see the impl behind them.

```sh
cargo cgp expand --lib                              # the whole library target
cargo cgp expand --lib --item contexts::MockApp     # one module, type, or trait
cargo cgp expand --help                             # the options
```

A package with a library and a binary needs `--lib` or `--bin NAME`, and every other argument goes to
`cargo rustc`. `--item <path>` narrows the output: a module gives its contents, a type its declaration
and every impl written for it, and a trait its definition and every impl of it. That last form suits a
component, whose generated items are almost all impls. The command is not a check, since it stops once
the macros are expanded, so its success says nothing about your wiring. The
[expand guide](https://contextgeneric.dev/docs/tooling/cargo-cgp/expand) shows the output on a worked example.

## Editor integration

Rust Analyzer can run `cargo cgp check` as its on-save check, so the rewritten errors appear inline.
The command is two words and must emit JSON, so wire it through `check.overrideCommand`:

```jsonc
"rust-analyzer.check.overrideCommand": [
  "cargo", "cgp", "check", "--workspace", "--all-targets", "--message-format=json"
]
```

The check builds into its own `target/cgp` directory, so it does not wait on your normal builds. The
[editor integration guide](https://contextgeneric.dev/docs/tooling/cargo-cgp/editor-integration) lists what
this override changes in the editor.

## Command reference

The [command reference](https://contextgeneric.dev/docs/tooling/cargo-cgp/command-reference) covers every
subcommand and flag. In short: `check` runs the rewritten check, `expand` prints an expanded target,
`setup` provisions the pinned nightly and driver, and `update` moves the tool to a newer release.

## Troubleshooting

When the tool itself will not run, the
[troubleshooting guide](https://contextgeneric.dev/docs/tooling/cargo-cgp/troubleshooting) covers the common
causes: a missing driver, a toolchain mismatch, and a project that needs its own nightly. The
[known issues](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/README.md)
list the errors the tool does not yet present well.

## Development

Run the checks from the repository root:

```sh
cargo build
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --document-private-items
CARGO_INCREMENTAL=0 cargo test
CARGO_INCREMENTAL=1 cargo test -p cargo-cgp-ui-tests --test ui -- log-fields/ provider_header implicit_conflicting
CARGO_INCREMENTAL=0 cargo test -p cargo-cgp-ui-tests --test ui -- --threads default --iterations 3
cargo +stable test --locked $(printf -- '-p %s ' $(basename -a crates/{text,model,domain}/*)) \
  -p cargo-cgp-expand -p cargo-cgp -p cargo-cgp-front-end -p cargo-cgp-handshake
```

The driver and the crates under `crates/rustc/` and `crates/emitter/` build only with the pinned
nightly that carries `rustc-dev`. `rust-toolchain.toml` names it, so rustup selects it for every
command here but the last, and CI installs that exact channel. `cargo test` includes the UI snapshot
suite, which expects a sibling `cgp` checkout at `../cgp` and a sibling `cgp-crates` checkout at
`../cgp-crates`, where one of its auxiliary crates finds an error backend. The snapshots are made
without incremental compilation, because rustc lays out a few of its errors differently with it, so
`cargo test` runs with it turned off. The next command turns it on for the fixtures on log fields,
provider headers, and repeated errors, since a user's check is incremental by default. The one
after it runs the suite again with rustc's own thread count, three times over, to check that the
output does not depend on the threads.

The last command needs a stable toolchain. It tests the crates that link no compiler internals: the
text, model, and domain crates, `cargo-cgp-expand`, and the three crates of the front end, which
users build with their own Rust. They promise to build on Rust 1.96 and newer, so CI runs the
command on 1.96 too, and tests the front end on macOS and Windows as well.

No CI job builds the Nix package. After a change to `Cargo.lock` or `flake.nix`, run `nix build` as
well: it fails when a Git source has moved without its hash in the flake.

## Learn more

The [website](https://contextgeneric.dev/docs/tooling/cargo-cgp/) documents the tool for its users, and the
[CGP knowledge base](https://github.com/contextgeneric/cgp-knowledge-base) holds the deeper record for
contributors and agents:

- [Usage](https://contextgeneric.dev/docs/tooling/cargo-cgp/check): running the check and reading its output.
- [Installation](https://contextgeneric.dev/docs/tooling/cargo-cgp/installation): every install, update, and uninstall path.
- [Error codes](https://contextgeneric.dev/docs/tooling/cargo-cgp/error-codes): the `[CGP-Exxx]` codes in the output.
- [Troubleshooting](https://contextgeneric.dev/docs/tooling/cargo-cgp/troubleshooting): what to do when the tool itself will not run.
- [Release notes](https://contextgeneric.dev/docs/release-notes/): what each release changed and how to upgrade.
- [Implementation](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/implementation/README.md): the two binaries, the driver, and how diagnostics are transformed.

Two guides in this repository introduce its code:

- [The path of an error](https://github.com/contextgeneric/cargo-cgp/blob/main/docs/error-path.md): one error followed from `rustc`'s message to the tool's output, with the file behind each step.
- [Extending the tool](https://github.com/contextgeneric/cargo-cgp/blob/main/docs/extending.md): the steps to add a question to the compiler, a root cause, or a class of mistake.

Contributors and agents start from [AGENTS.md](https://github.com/contextgeneric/cargo-cgp/blob/main/AGENTS.md), and
[sibling-projects.md](https://github.com/contextgeneric/cargo-cgp/blob/main/sibling-projects.md) lists the related repositories.
