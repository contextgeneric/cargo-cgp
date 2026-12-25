[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-front-end.svg)](https://crates.io/crates/cargo-cgp-front-end)
[![Docs.rs](https://docs.rs/cargo-cgp-front-end/badge.svg)](https://docs.rs/cargo-cgp-front-end)

# cargo-cgp-front-end

**The subcommands of [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. The explanations come from a
driver, a program that takes the place of `rustc`. Before the driver can run, the tool has to find
it, check that it fits the installed compiler, and start cargo so that your own crates go through
it. This crate does that work. It holds the four subcommands: `check` and `expand` launch cargo with
the driver, `setup` installs the driver and its compiler, and `update` moves the whole tool to a
newer release.

Each subcommand is a function over a context, which is a type that you choose. When the function has
to run a program, read a variable, or print a message, it asks the context to do it. The
`cargo-cgp` binary has a context that passes these requests to the operating system. A context can
also answer by itself, which lets a function run without a compiler. The context chooses the
type of the errors as well. This one stands in for `rustc`, and its errors are `anyhow`'s:

```rust
use std::io;
use std::path::Path;

use cargo_cgp_front_end::{
    CanFindSysroot, CanRunProcess, OutputMode, ProcessOutput, ProcessRequest,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

struct FakeCompiler;

delegate_components! {
    FakeCompiler {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
    }
}

impl CanRunProcess for FakeCompiler {
    fn run_process(&self, request: &ProcessRequest, _: OutputMode) -> io::Result<ProcessOutput> {
        assert_eq!(request.args, ["--print", "sysroot"]);
        Ok(ProcessOutput {
            success: true,
            code: 0,
            status: "exit status: 0".into(),
            stdout: b"/toolchains/nightly\n".to_vec(),
            stderr: Vec::new(),
        })
    }
}

let sysroot = FakeCompiler.sysroot("rustc", None).unwrap();
assert_eq!(sysroot, Path::new("/toolchains/nightly"));
```

The crate links no compiler internals, so it builds on stable Rust 1.96 or newer. The driver needs
one exact nightly compiler, whose date is built into this crate and which `setup` installs.

It is published so that `cargo-cgp` can depend on it. Its API serves that binary alone, so it may
change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
