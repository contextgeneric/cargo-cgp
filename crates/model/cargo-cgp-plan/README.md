[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-plan.svg)](https://crates.io/crates/cargo-cgp-plan)
[![Docs.rs](https://docs.rs/cargo-cgp-plan/badge.svg)](https://docs.rs/cargo-cgp-plan)

# cargo-cgp-plan

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, writes in place of
a compiler error.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
replaces the compiler errors that a mistake in wiring them gives. It sorts such errors into classes,
one for each kind of mistake. This crate gives a class its plan: the header and the notes of the new
message, and which of the places that the compiler marked stay marked. The helps, which name the
fix, are a separate question, so that a change to them cannot change what the message says of the
mistake. A provider answers each question for a class, and a context picks the providers:

```rust
use cargo_cgp_plan::{
    CanHelpClass, CanPlanClass, ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner,
    ClassPlannerComponent, SpanPolicy,
};
use cgp::prelude::*;

/// One key wired twice.
struct DuplicateKey {
    key: String,
}

#[cgp_impl(new PlanDuplicateKey)]
impl ClassPlanner<DuplicateKey> {
    fn plan_class(&self, class: &DuplicateKey) -> ClassPlan {
        ClassPlan {
            header: format!("`{}` is wired twice", class.key),
            notes: Vec::new(),
        }
    }

    // The compiler already marks both entries.
    fn span_policy(&self, _class: &DuplicateKey) -> SpanPolicy {
        SpanPolicy::Keep
    }
}

#[cgp_impl(new HelpDuplicateKey)]
impl ClassHelper<DuplicateKey> {
    fn class_helps(&self, _class: &DuplicateKey) -> Vec<String> {
        vec!["remove one of the entries".to_owned()]
    }
}

struct App;

delegate_components! {
    App {
        ClassPlannerComponent: PlanDuplicateKey,
        ClassHelperComponent: HelpDuplicateKey,
    }
}

let mistake = DuplicateKey { key: "GreeterComponent".to_owned() };
assert_eq!(App.plan_class(&mistake).header, "`GreeterComponent` is wired twice");
assert_eq!(App.span_policy(&mistake), SpanPolicy::Keep);
assert_eq!(App.class_helps(&mistake), ["remove one of the entries"]);
```

A class without a fix to name takes the provider `NoClassHelp`.

The crate also has smaller parts of a report. `internal_error_note` writes the note on an error that
`cargo-cgp` shows as the compiler wrote it, because of a bug in the tool. `COALESCED_SITE_LABEL`
marks the other places that one mistake breaks, and `DiagKind` says which kind of compiler error a
report replaces.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
