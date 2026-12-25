[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-leaf-case.svg)](https://crates.io/crates/cargo-cgp-leaf-case)
[![Docs.rs](https://docs.rs/cargo-cgp-leaf-case/badge.svg)](https://docs.rs/cargo-cgp-leaf-case)

# cargo-cgp-leaf-case

**The step by which [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, tells
what kind of cause an unmet requirement is.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations. When a mistake
in wiring them breaks a program, `cargo-cgp` follows the requirement that fails down to the ones
that explain it. Each of those can be a cause of several kinds. A type lacks a field, a table lacks
an entry, or a type does not implement an ordinary trait. This crate defines one such kind as a
case, which looks at a requirement and answers in one of three ways:

- `None` leaves the requirement to the next case.
- `Claim::Take` holds the cause.
- `Claim::Drop` says that the requirement explains nothing, so no other case is asked.

A case is a CGP component, so each one can be written and tested without a compiler. `FirstTake`,
from `cargo-cgp-claim`, asks a list of cases in order. Here the requirements, the types, and the
causes are text:

```rust
use cargo_cgp_cause::{HasLeafType, LeafTypeProviderComponent};
use cargo_cgp_claim::{Claim, FirstTake};
use cargo_cgp_facts::{
    DefIdTypeProviderComponent, HasProjectionMismatchType, HasTraitRefType, HasTyType,
    TraitRefTypeProviderComponent, TyTypeProviderComponent,
};
use cargo_cgp_leaf_case::{CanClassifyLeafCase, LeafCaseClassifier, LeafCaseClassifierComponent};
use cgp::prelude::*;

/// Takes a requirement on a field.
#[cgp_impl(new ClassifyMissingField)]
#[use_type(
    HasLeafType.{Leaf = String},
    HasTyType.Ty,
    HasTraitRefType.{TraitRef = &'static str},
    HasProjectionMismatchType.ProjectionMismatch,
)]
impl LeafCaseClassifier {
    fn classify_leaf_case(
        &self,
        bound: TraitRef,
        _context: Ty,
        _parent: Option<TraitRef>,
        _mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        let (owner, name) = bound.split_once(" has the field ")?;
        Some(Claim::Take(format!("missing field `{name}` on `{owner}`")))
    }
}

/// Takes any requirement as it stands.
#[cgp_impl(new ClassifyAnyBound)]
#[use_type(
    HasLeafType.{Leaf = String},
    HasTyType.Ty,
    HasTraitRefType.{TraitRef = &'static str},
    HasProjectionMismatchType.ProjectionMismatch,
)]
impl LeafCaseClassifier {
    fn classify_leaf_case(
        &self,
        bound: TraitRef,
        _context: Ty,
        _parent: Option<TraitRef>,
        _mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        Some(Claim::Take(format!("unmet: {bound}")))
    }
}

struct TestCx;

delegate_components! {
    TestCx {
        LeafTypeProviderComponent: UseType<String>,
        DefIdTypeProviderComponent: UseType<&'static str>,
        TyTypeProviderComponent: UseType<&'static str>,
        TraitRefTypeProviderComponent: UseType<&'static str>,
        LeafCaseClassifierComponent: FirstTake<Product![ClassifyMissingField, ClassifyAnyBound]>,
    }
}

let cause = |bound| TestCx.classify_leaf_case(bound, "Person", None, None);

let field = "missing field `name` on `Person`".to_owned();
assert_eq!(cause("Person has the field name"), Some(Claim::Take(field)));
assert_eq!(cause("f64: Eq"), Some(Claim::Take("unmet: f64: Eq".to_owned())));
```

In `cargo-cgp` itself, the crate of each kind of cause has the cases for it, and the context that
holds the compiler's handle lists them all.

Two causes show in what an impl lacks, and not in what the requirement asks for. `CanFindOwnCause`
asks for the cause that a requirement states itself although an impl is there for it, such as the
read of a field by value whose type is not `Copy`. `CanExplainFailedCheck` asks for the cause where
only the checks fail that CGP's macros write, as they do for an entry that is wired by hand.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
