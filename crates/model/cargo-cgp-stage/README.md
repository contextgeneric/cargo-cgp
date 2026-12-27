[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-stage.svg)](https://crates.io/crates/cargo-cgp-stage)
[![Docs.rs](https://docs.rs/cargo-cgp-stage/badge.svg)](https://docs.rs/cargo-cgp-stage)

# cargo-cgp-stage

**The step by which [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain,
recognizes one kind of mistake and rewrites the compiler's error for it.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. It passes each error through a
list of steps, called stages. A stage reads the error's code and message, and answers whether the
error is its own. If it is, the stage returns the text to show instead, or says that the error only
repeats another one. This crate defines a stage as a CGP component, so that each one can be written
and tested without a compiler. Here the errors are pairs of a code and a message:

```rust
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasSpanType, SpanTypeProviderComponent};
use cargo_cgp_plan::{ClassPlan, SpanPolicy};
use cargo_cgp_stage::{
    CanReadDiagnostic, CanRunStage, DiagnosticReader, DiagnosticReaderComponent,
    DiagnosticTypeProviderComponent, HasDiagnosticType, HasReshapeType, Stage, StageComponent,
};
use cgp::prelude::*;

/// Rewords the error on a field that does not exist.
#[cgp_impl(new ReportMissingField)]
#[uses(CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn run_stage(&mut self, _handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag)? != 609 {
            return None;
        }
        let plan = ClassPlan {
            header: "the struct lacks this field".to_owned(),
            notes: Vec::new(),
            helps: Vec::new(),
        };
        Some(Claim::Take(Self::new_reshape(plan, Vec::new(), SpanPolicy::Keep)))
    }
}

/// Reads an error that is a code and a message, without a place in the source.
#[cgp_impl(new ReadPair)]
#[use_type(HasDiagnosticType.{Diagnostic = (u32, String)}, HasSpanType.{Span = ()})]
impl DiagnosticReader {
    fn code(diag: &Diagnostic) -> Option<u32> {
        Some(diag.0)
    }

    fn main_message(diag: &Diagnostic) -> Option<&str> {
        Some(&diag.1)
    }

    fn primary_span(_diag: &Diagnostic) -> Option<Span> {
        None
    }
}

struct TestCx;

delegate_components! {
    TestCx {
        DiagnosticTypeProviderComponent: UseType<(u32, String)>,
        SpanTypeProviderComponent: UseType<()>,
        DiagnosticReaderComponent: ReadPair,
        StageComponent: ReportMissingField,
    }
}

// No compiler runs here, so the handle that a stage could ask it through is `None`.
let mut run = |code, message: &str| TestCx.run_stage(None::<()>, &(code, message.to_owned()));

let Some(Claim::Take(reshape)) = run(609, "no field `height` on type `Rectangle`") else {
    panic!("the stage claims an `E0609`");
};
assert_eq!(reshape.plan.header, "the struct lacks this field");
assert_eq!(run(308, "mismatched types"), None);
```

`FirstTake`, from `cargo-cgp-claim`, runs a list of stages in order, and the first one that claims an
error decides it. The crate also has the traits through which a stage reads more of an error, and
through which it edits the errors that wait to be shown. In `cargo-cgp` itself, a context answers
them over the compiler's own error type.

The text of an error is often not enough to tell which mistake caused it. A stage can then ask about
the program, through a second context that `HasFactCx` builds from the handle. A test can build one
that answers without a compiler.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
