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

## Task guides

Each kind of task has a guide that holds its rules. Read the guide before the task:

- **Adding a question to the compiler, a root cause, a class of mistake, or a stage:**
  [docs/extending.md](docs/extending.md).
- **Adding or changing a UI fixture:** [tests/README.md](tests/README.md#rules-for-the-fixtures).
- **Improving an error message against real-world CGP code:** the knowledge base's
  [improving-errors.md](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/implementation/improving-errors.md),
  as [Improving error messages](#improving-error-messages-against-real-world-cgp-code) says.
- **Writing a `cargo-cgp` document in the knowledge base:**
  [cargo-cgp/writing-guide.md](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/writing-guide.md).
- **Writing an error class or code entry:**
  [cgp/errors/writing-guide.md](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/writing-guide.md).

## Orient before any task

Read how the tool works and what CGP's errors are before changing either:

- Invoke the `/cgp` skill when a task touches CGP constructs or their diagnostics.
- Read the [error catalog](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/README.md)
  for CGP's error classes, and the tool's
  [error codes](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/error-code.md)
  for the codes that it adds to them.
- Read [usage](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/reference/usage.md)
  for what the tool does, and
  [troubleshooting](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/reference/troubleshooting.md)
  when a run of it fails.
- Read the [architecture](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/implementation/architecture.md),
  then the documents that
  [the table of tasks](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/implementation/README.md#which-documents-a-task-needs)
  names for the task.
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
when the user asks to improve the tool's output for a project; it holds the loop and its rules.

## Nix

The tool's local build runs where the host has Nix:

- Run the local build through Nix from the target project's directory when the host has Nix.
- Prefer the local flake over the published one; the knowledge base's installation and usage documents
  hold the full setup.

## Checks before committing

Every commit passes the checks CI runs:

- Run the build, format, clippy, docs, and test commands from [README.md](README.md#development)
  before committing.
