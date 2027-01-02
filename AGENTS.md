# AGENTS.md: cargo-cgp

Follow these rules for every change to this repository. Read [README.md](README.md) for what the tool
does and its checks, and [sibling-projects.md](sibling-projects.md) for the related repositories.

## Universal rules

These rules hold in every CGP repository. The
[knowledge base's AGENTS.md](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/AGENTS.md)
holds their canonical wording: read it first, and change a rule there before updating this block:

- Learn CGP and its tools from the `/cgp` skill and the knowledge base; never restate them in this
  file.
- Prefer the local sibling checkout when reading another project.
- Write a cross-project link as a GitHub URL on `main`.
- Name official release versions only, never a pre-release.
- Commit only when the user explicitly asks, on the current branch.
- Verify a claim against the source before writing it.
- Keep every view of the same truth in sync in the same change.
- Ask the user when a decision is ambiguous.
- Apply point-first writing to internal prose, and natural writing to public-facing documents
  such as READMEs, using the optional `/point-first-writing` skill when it is available.

## What the tool is for

`cargo-cgp` explains wiring errors, above all to people who are new to CGP. Its subject is a
requirement that is not met somewhere else, in code that compiles by itself: a field that a context
lacks, a component that nobody wired, a type without the trait that a provider needs. Rust reports
such an error far from its cause, or hides the cause in type-level constructs.

Ask this question before any work on a message:

> Does each definition and each table compile by itself, so that the error appears only where they
> meet?

- **Yes: the error is semantic.** It remains although all generated code is well formed, and no
  change to the syntax alone removes it. The tool should explain it. The fix changes what the
  program says: it adds a field, an entry, or an impl.
- **No: the error is a local mistake.** One definition or one table is wrong by itself. Leave it to
  rustc. Examples are a missing `#[uses]`, a misspelled name, a trait in the wrong place of a
  header, two entries for one key, and a parameter that nothing uses.

These rules follow from it:

- Do not add a code, class of mistake, stage, `help`, or fixture for a local mistake. The one
  exception is a fixture that pins the repair of a fault of the tool itself.
- Keep the messages for local mistakes that the tool already has. Change one only where it is worse
  than rustc's own: it loses an error, states something false, or gives advice that fails. Prefer
  to remove the rewrite over adding logic that decides when it is right.
- Take the most care with the wiring tables, `delegate_components!`, `check_components!`, and
  `cgp_namespace!`. They are the core of CGP, and every user writes them, so their messages have to
  stay good, for local mistakes too. A new one still needs the maintainer's word.
- Give the attributes the least attention. They are optional sugar, and a user can write the
  generics and the `where` clause by hand.
- Prefer rustc's error where it is short and names what the programmer wrote.
- Give an advanced use of CGP less attention than a mistake that a beginner makes.
- Do not add a `help`, for a semantic error either, unless the maintainer asks for one. Where a
  message is unclear, improve the statement of the error. Remove a `help` that repeats its headline.

These rules decide which constructs the code may treat in a special way:

- Treat a construct that `cgp` bundles like one from any other crate. A special case in the code is
  allowed only for CGP's core mechanics, such as the wiring tables, the provider traits, the fields,
  the type-level lists and paths, the abstract types, and what the macros generate. A component or
  a provider that is only written with these, as the handlers, the loggers, and the error raisers
  are, gets none. The one exception is a higher mechanism of CGP that such a construct enables, as
  `#[handle_error]` is by `CanRaiseError`.
- A construct counts as core when it was designed to make a feature of CGP work, and not because of
  the crate that holds it.
- Recognize a component by its definition or its form, and not by its name, so that a component of
  a program is explained as well as one of `cgp`.

## Task guides

Each kind of task has a guide that holds its rules. Read the guide before the task, and for a task
on a message first ask [the question above](#what-the-tool-is-for):

- **For a semantic error, adding a question to the compiler, a root cause, a class of mistake, or a
  stage:** [docs/extending.md](docs/extending.md).
- **Adding or changing a UI fixture:** [tests/README.md](tests/README.md#adding-a-fixture), and its
  [rules](tests/README.md#rules-for-the-fixtures).
- **For a semantic error, improving its message against real-world CGP code:** the knowledge base's
  [improving-errors.md](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/implementation/improving-errors.md),
  as [Improving error messages](#improving-error-messages-against-real-world-cgp-code) says.
- **Writing a `cargo-cgp` document in the knowledge base:**
  [cargo-cgp/writing-guide.md](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/writing-guide.md).
- **Writing an error class, or a rule on rustc's codes:**
  [cgp/errors/writing-guide.md](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/writing-guide.md).

## Orient before any task

Read how the tool works, and then only what the task needs:

- Invoke the `/cgp` skill when a task touches CGP constructs or their diagnostics.
- Read the [architecture](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/implementation/architecture.md),
  then the documents that
  [the table of tasks](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/implementation/README.md#which-documents-a-task-needs)
  names for the task.
- Look up a `CGP-E` code by its heading in the
  [error codes](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/error-code.md),
  and a class of error in the
  [table by code](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/README.md#the-classes-by-code)
  of the error catalog, instead of reading either whole.
- Treat the Rust compiler and Clippy checkouts under `../external/` as read-only ground truth; cite
  them, never edit them, and never depend on them.
- Read the `cgp` source to understand CGP behavior; never modify it.

## Sibling projects

The tool reads `cgp` and the skill describes the tool, so each dependency runs one way:

- Keep the code dependency one-way: `cargo-cgp` uses `cgp` and `cgp-crates`, never the reverse.
- Check whether the skill still describes the tool correctly when a command, flag, or reshaped class
  changes.

## Toolchain

The driver and the crates under `crates/rustc/` and `crates/emitter/` link the compiler, so they
build only on the nightly the repository pins:

- Build with the pinned nightly in [rust-toolchain.toml](rust-toolchain.toml), which carries
  `rustc-dev` and `llvm-tools`.
- Gate each crate that links the compiler, and its test target, with `#![feature(rustc_private)]`.
- Run the tool against a project using the same pinned nightly, through `RUSTUP_TOOLCHAIN` when needed.
- Bump the pin deliberately, and fix the crates that link the compiler against its new API.

## Code organization

Small modules, pure functions, and thin binaries keep most of the code testable without the compiler:

- Keep each module small and focused on one concept.
- Give a sub-directory a `mod.rs` that only re-exports its children.
- Keep the names of CGP's crates, items, and macros in `cargo-cgp-item-names`, the tool's
  own names that more than one of its programs uses in `cargo-cgp-handshake`, and the other
  well-known strings of the front-end and of the driver in the `config` of each. Pass them into the
  functions that use them.
- Match a phrasing of rustc's in a function that takes the `text` and whose name ends in `_text`.
  Put it in the crate of the class that needs it, or in `cargo-cgp-signals` when several do.
- Do not put logic in a `bin` target; implement it as a library function and wrap it thinly.
- Split a function past about 80 lines, but keep a long `match` with one arm per variant whole.
- Keep the crates of the walk and of the anchors, and what they use, free of the emitter, the
  stages, and the edits of a diagnostic.
- Prefer pure functions that take their inputs as parameters and return data.
- Use a newtype, a small enum, or a question that the context answers rather than dragging a
  compiler type into code that does not need it.
- Keep the front-end free of compiler linkage; only the driver and the crates under `crates/rustc/`
  and `crates/emitter/` link the compiler internals.
- Keep the `cargo-cgp` crate to the binary, its context, and the context's wiring, and put the rest
  of the front-end in `cargo-cgp-front-end`.
- Have the front-end reach the operating system, the network, and the user's terminal only through
  the components of its `effect` module, whose providers the context chooses.
- Raise the front-end's errors through its context, with `#[handle_error]`, so that only the
  provider that words them and the context's wiring name `anyhow`.
- Keep the two binaries in the same directory, since the front-end locates the driver as its sibling.
- Put a new reader of the compiler in a crate under `crates/rustc/`, which imports nothing of the
  driver, and a decision over what it reads in a rustc-free crate.
- Keep logic out of the `rustc_private` linkage, in a rustc-free crate: one of the small crates
  under `crates/text/`, `crates/model/`, or `crates/domain/`, or `cargo-cgp-expand`.
- Give a new crate one subject, private modules, and a `lib.rs` that lists each name it publishes.
  Add its row to the knowledge base's [list of
  crates](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/implementation/crates.md).
- Add no environment variable, Cargo feature, `cfg`, or flag that exists only for a test.
- Keep tests out of `src/`; every test lives in the crate's `tests/` directory.
- Add a one-line `///` to every public item, and keep inline docs current.

## Tests

A UI fixture pins the output before the tool changes it, so every change to the output is a
reviewed snapshot diff:

- Add a UI fixture before changing the tool's output.

## Improving error messages against real-world CGP code

Follow the knowledge base's
[improving-errors.md](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/implementation/improving-errors.md)
when the user asks to improve the tool's output for a project; it holds the loop and its rules. A
local mistake is [no work for the tool](#what-the-tool-is-for), so tell the user so instead.

## Nix

The tool's local build runs where the host has Nix:

- Run the local build through Nix from the target project's directory when the host has Nix.
- Prefer the local flake over the published one; the knowledge base's installation and usage documents
  hold the full setup.

## Checks before committing

Every commit passes the checks CI runs:

- Run the build, format, clippy, docs, and test commands from [README.md](README.md#development)
  before committing.
