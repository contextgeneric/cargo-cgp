[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-walk.svg)](https://crates.io/crates/cargo-cgp-walk)
[![Docs.rs](https://docs.rs/cargo-cgp-walk/badge.svg)](https://docs.rs/cargo-cgp-walk)

# cargo-cgp-walk

**The search by which [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain,
follows an unmet requirement down to its causes.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations. When a mistake
in wiring them breaks a program, the compiler often reports only the outermost requirement that
fails. `cargo-cgp` walks down from there: it looks at the impl that should meet the requirement,
goes on to the requirements of that impl that fail, and stops at the one that explains the rest.

This crate is that walk. On the way it asks about the program, one question at a time, and never
looks at a compiler itself. It has a trait for each question that the walk alone asks.
`cargo-cgp-facts` has those that other parts of the tool ask too, and `cargo-cgp-leaf-case` those of
which cause a requirement is. A test can answer such a trait from a list. Here the traits of a
program are names, and a part of the walk leaves out the requirements that only repeat another one:

```rust
use cargo_cgp_facts::{DefIdTypeProviderComponent, HasDefIdType};
use cargo_cgp_walk::{
    CanRecognizeProviderCheck, ProviderCheckRecognizer, ProviderCheckRecognizerComponent,
};
use cgp::prelude::*;

/// The traits of `required` that are worth following.
#[cgp_fn]
#[uses(CanRecognizeProviderCheck)]
#[use_type(HasDefIdType.DefId)]
fn traits_to_follow(&self, required: &[DefId]) -> Vec<DefId> {
    let mut required = required.to_vec();
    required.retain(|&trait_did| !self.is_provider_check(trait_did));
    required
}

/// Knows the checks by their names.
#[cgp_impl(new RecognizeByName)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ProviderCheckRecognizer {
    fn is_provider_check(&self, trait_did: DefId) -> bool {
        ["CanUseComponent", "IsProviderFor"].contains(&trait_did)
    }
}

struct TestCx;

delegate_components! {
    TestCx {
        DefIdTypeProviderComponent: UseType<&'static str>,
        ProviderCheckRecognizerComponent: RecognizeByName,
    }
}

assert_eq!(TestCx.traits_to_follow(&["Greeter", "IsProviderFor"]), ["Greeter"]);
```

The walk itself is `CanWalk`, whose `resolve_node` gives the causes below a requirement, each with
the steps that lead to it. `CanSelectChildren` chooses which requirements of an impl to follow,
`CanJudgeObligation` tells what a requirement is to the walk, and `CanEndPath` turns the last one
into a cause. `CanFindMissingWiring` finds the entry that a context's wiring lacks, and
`CanNameDispatchStep` names the variant of an enum below which a requirement fails. A context gets
each of them once it answers the questions that the trait needs.

Wiring can lead back to itself, or on to ever larger types, so the walk has guards. It stops at a
requirement that it is already below, at the depth that `HasDepthCap` sets, and at a requirement
that is too large to write out. `CanFollowGrowth` stops it long before that depth at a requirement
that holds its own earlier steps whole, once the compiler gives up on it or a few steps have made it
much larger. A lookup that uses up a list does not hold them, so it is followed however much else
grows. Where it is so long that the walk reaches a limit, it is given up, and nothing is said of it.
`WalkEnd` tells the ends apart. From the end, `overflow_reason` says why the compiler reports an
overflow on the requirement. A walk without a cause that ended at a type which does not resolve
shows that the overflow only follows from the error on that type.

A lookup that goes on in two branches would double the walk at each step, so once a guard has
stopped in one, the walk goes through that loop no third time (`KnownLoops`). `CanNameCut` then
names the provider that a program could change. `CanKeepNode` keeps what the walk found below a
requirement, so that it follows a shared one once, and `ResolveCache` is the store for it. A result
that a guard cut short is never kept, since another way to the same requirement could go further.

These are the questions:

- **CGP's own traits:** `CanRecognizeProviderCheck` asks whether a trait only checks that a provider
  can be used, and `CanRecognizeFieldAccess` whether it reads a field. `CanFindFieldRead` asks for
  the read of a field behind a change of it, by which a missing field is the cause for a provider
  that changes it too.
- **Contexts:** `CanRecognizeContext` asks whether a type can have wiring of its own, so that a
  requirement on it is followed there.
- **Requirements on other types:** `CanRecognizeImplSubject` asks whether the impl behind a
  requirement is written for types of one form, such as `Json<T>`. Such an impl says what the type
  needs, where one for every type may match by chance. `CanRecognizeFieldHolder` asks whether a type
  can have a field that a getter reads.
- **Nodes that it has met:** `CanEraseLifetimes` leaves the lifetimes out of a requirement, so the
  walk notices that it meets one again also when a lifetime differs. `CanBuildNodeKey` gives the key
  by which the walk keeps what it found below a requirement for one context. `CanFingerprint` gives a
  short stand-in for a requirement, by which the walk tells whether a result that it kept went
  through a requirement that it is now below.
- **Requirements that grow:** `CanReadTypeHead` asks which definition a type is an instance of, by
  which the walk notices that it is at the same provider again with a larger type.
  `CanCompareObligations` asks whether a requirement holds an earlier one whole,
  `CanMeasureObligation` how large it is, and `CanCheckOverflow` whether the compiler leaves it
  without an answer, as it does when it gives up. The walk also asks the last one about an entry
  that seems to be missing, since a key that does not resolve can stand for that entry's key.
- **Types that nothing settles:** `CanRecognizeOpenType` asks whether a requirement is on a type
  that a call leaves open, and `CanRecognizeTypeError` whether it is on one that another error
  spoiled.
- **Entries that are missing:** `CanTrimOpenLookup` asks by which key a program would write the
  entry that a look-up misses, when a call leaves the end of the key open.
- **Associated types:** `CanFindProjectionMismatch` asks which associated type keeps an impl from
  applying, by being another type than the impl requires.
- **Providers written for the wrong trait:** `CanReadMisdirectedImpl` asks what a provider needs
  whose impl names the consumer trait in place of the provider trait.
- **Steps to the cause:** `CanLabelObligation` asks what a requirement reads as in the chain that
  `cargo-cgp` prints, which leaves out the steps of CGP's machinery. `CanRenderTrait` asks how a
  trait with its arguments reads there.

In `cargo-cgp` itself, the context holds the compiler's handle, and a provider reads the answer from
there.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
