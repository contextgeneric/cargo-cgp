# cargo-cgp-stage-testing

**The diagnostic over which the tests of [`cargo-cgp`](https://crates.io/crates/cargo-cgp) run its
stages.**

`cargo-cgp` is the error toolchain of Context-Generic Programming (CGP). A stage recognizes one kind
of mistake in an error of the compiler, and it reads the error through its context. So a test can
give it an error that is plain data, and no compiler has to run.

`TestDiag` is that data, and `ReadTestDiag` reads it for every question that a stage can ask about
an error. The test wires both into a context of its own, with the type that it uses for a place in
the source, and names only the parts that its stage reads:

```rust
use cargo_cgp_facts::SpanTypeProviderComponent;
use cargo_cgp_stage::{
    CanReadDiagnostic, CanReadSpans, DiagnosticReaderComponent, DiagnosticTypeProviderComponent,
    SpanReaderComponent,
};
use cargo_cgp_stage_testing::{ReadTestDiag, TestDiag};
use cgp::prelude::*;

struct TestEmitter;

delegate_components! {
    TestEmitter {
        DiagnosticTypeProviderComponent: UseType<TestDiag<&'static str>>,
        SpanTypeProviderComponent: UseType<&'static str>,
        [DiagnosticReaderComponent, SpanReaderComponent]: ReadTestDiag,
    }
}

let conflict = TestDiag {
    code: Some(119),
    caret: Some("the later entry"),
    label_places: vec!["the first entry"],
    ..TestDiag::default()
};
assert_eq!(TestEmitter::code(&conflict), Some(119));
assert_eq!(TestEmitter::main_message(&conflict), None);
assert_eq!(TestEmitter::secondary_span(&conflict), Some("the first entry"));
```

The test still writes its own context, because Rust lets a crate wire only its own types. The facts
about a program, which a stage asks a second context for, are the test's own as well.

The crate links no compiler internals, so the tests that use it run on any toolchain. It serves this
repository's tests alone and is not published.
