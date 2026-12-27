[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-wiring-conflicts.svg)](https://crates.io/crates/cargo-cgp-wiring-conflicts)
[![Docs.rs](https://docs.rs/cargo-cgp-wiring-conflicts/badge.svg)](https://docs.rs/cargo-cgp-wiring-conflicts)

# cargo-cgp-wiring-conflicts

**The mistakes in CGP wiring whose entries collide, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, reports them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and a type
chooses its implementations in a table called its wiring. The compiler rejects two entries that
claim one key as conflicting trait impls. `cargo-cgp` says instead which key collided, and how. This
crate holds those mistakes with their codes and messages: a key wired or redirected twice, keys that
overlap, two namespaces on one type, and a key wired directly that the wiring also redirects. It
also holds the registration of a foreign key in a foreign namespace, which the orphan rule rejects:

```rust
use cargo_cgp_plan::{CanHelpClass, CanPlanClass, ClassHelperComponent, ClassPlannerComponent};
use cargo_cgp_wiring_conflicts::{HelpRedirectCollision, PlanRedirectCollision, RedirectCollision};
use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

/// A context that words this one class of mistake.
struct App;

delegate_components! {
    App {
        ClassPlannerComponent: PlanRedirectCollision,
        ClassHelperComponent: HelpRedirectCollision,
    }
}

let mistake = RedirectCollision {
    context: "Person".to_owned(),
    key: WiringKey::Component("GreeterComponent".to_owned()),
    path: "@GreeterComponent".to_owned(),
    provider: Some("GreetHello".to_owned()),
    params: Vec::new(),
};
let plan = App.plan_class(&mistake);

assert_eq!(
    plan.header,
    "[CGP-E013] conflicting wiring: `Person` wires component `GreeterComponent` directly, but it is \
     redirected to `@GreeterComponent`",
);
assert_eq!(
    App.class_helps(&mistake),
    ["wire the provider `GreetHello` with the key `@GreeterComponent`"],
);
```

Of the entries that collide, only a redirected key has a help, and only when the program names its
provider. The compiler already marks both entries of each collision. Each class of mistake is a plain
struct, and a context chooses the provider that words it.

The crate also decides which of these mistakes a compiler error is about. `WiringConflictStage`
takes the errors on conflicting impls, and `OrphanConflictStage` those of the orphan rule. Each
reads the code and the message of an error, and then asks its context about the program: which
entries or registrations are at the places that the error marks, and what each entry maps its key
to. A test can answer that from lists, since neither the questions nor the answers name a compiler
type.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
