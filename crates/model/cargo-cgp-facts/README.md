[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-facts.svg)](https://crates.io/crates/cargo-cgp-facts)
[![Docs.rs](https://docs.rs/cargo-cgp-facts/badge.svg)](https://docs.rs/cargo-cgp-facts)

# cargo-cgp-facts

**The questions that [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks
the compiler about a program.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. To find the mistake, it reads the
program's types and impls from the compiler. Each such answer is a fact. This crate lets the code
that decides what went wrong ask for a fact through a trait, so that a test can answer it without
running a compiler.

One such trait is `CanDecodeSymbol`. CGP writes a name, such as a field's, as a type, and the trait
asks which name a type spells. Here a test's context answers from a list, with a number in place of
each compiler type:

```rust
use cargo_cgp_facts::{
    CanDecodeSymbol, HasTyType, SymbolDecoder, SymbolDecoderComponent, TyTypeProviderComponent,
};
use cgp::prelude::*;

/// Words a missing field, when `tag` is the name of one.
#[cgp_fn]
#[uses(CanDecodeSymbol)]
#[use_type(HasTyType.Ty)]
fn missing_field(&self, tag: Ty) -> Option<String> {
    let name = self.decode_symbol(tag)?;
    Some(format!("missing field `{name}`"))
}

/// Decodes the type `n` to the name at place `n` of the context's list.
#[cgp_impl(new DecodeFromList)]
#[use_type(HasTyType.{Ty = usize})]
impl SymbolDecoder {
    fn decode_symbol(&self, #[implicit] names: &Vec<String>, ty: Ty) -> Option<String> {
        names.get(ty).cloned()
    }
}

#[derive(HasField)]
struct TestCx {
    names: Vec<String>,
}

delegate_components! {
    TestCx {
        TyTypeProviderComponent: UseType<usize>,
        SymbolDecoderComponent: DecodeFromList,
    }
}

let cx = TestCx { names: vec!["height".to_owned()] };
assert_eq!(cx.missing_field(0).as_deref(), Some("missing field `height`"));
assert_eq!(cx.missing_field(1), None);
```

`HasTyType` keeps the compiler's own type out of the decision's signature. The crate has five more
traits of this form, for a definition, a place in the source, a call, a trait with its arguments,
and a requirement that such a trait holds.

More questions have a trait each:

- **Definitions and places:** `CanNameItem` asks for the name of a definition, and `CanNameTrait`
  for that of a trait as a message writes it, with its module where another item has the name.
  `CanListTraitParams` asks for the generic parameters of a trait, each as a `TraitParam`.
  `CanLocateDefinition` asks where a definition stands. `CanReadByteRange` asks for the bytes that a
  place in the source covers. `CanReadSourceText` asks for the text there, and `CanListBodyCalls`
  which calls stand there, each as a `BodyCall`. `CanFindImportPath` asks by which path a program
  can import a definition, and `CanNameInScope` by which name a module has one already.
  `CanCheckNameInScope` asks whether a given name stands for it at some place.
- **Types:** `CanDecodeSymbol` asks which name a type spells, as above, and `CanNameMember` which
  field or variant a tag names, by a name or by a position. `CanRecognizeLocalType` asks whether the
  program defines a type itself. `CanResolveProjection` asks which type an associated type stands
  for. `CanReadBorrowShape` asks how a field of a type is borrowed. `CanRenderTy` asks how a message
  names a type, with a list of types as its macro, and `CanPrintTy` how the compiler prints it.
  `CanPrintTyWithLifetimes` keeps the lifetimes that `CanPrintTy` erases, and `CanPrintTyByOwnName`
  prints each type by its name alone. `CanNameType` asks for the name of its declaration alone.
  `CanRecognizeNil` asks whether a type is the empty list, and `CanRecognizeParam` whether it is or
  holds a generic parameter, and `CanNameTypeParam` what the parameter is called.
  `CanCheckOmittedLifetime` asks whether the text of a type leaves out a lifetime. A
  `ProjectionMismatch` is a requirement on an associated type that does not hold, with the
  associated type, its owner, and the type that is required.
- **Fields:** `CanReadFieldBound` asks which type a requirement on a field is on, and which field it
  names. `CanFindSimilarField` asks which field of a struct a program meant by a name that no field
  has.
- **Components:** `CanFindProviderTrait` and `CanFindConsumerTrait` ask which of a component's two
  traits belongs to the other. `CanReadComponentKey` asks which key wires a provider trait, and
  `CanFindKeyedTrait` which provider trait a key wires. `CanReadComponentParams` asks for the names
  of a component's type parameters. `CanReadAbstractType` asks which key chooses the type that a
  trait leaves abstract. `CanFindBoundType` asks the reverse, which abstract type a key binds. The
  answer, a `BoundType`, also has the short name by which a `type` statement writes the key, and
  `CanFindShortNames` finds an abstract type by that name.
- **Wiring:** `CanListWiringEntries` asks which entries a program's wiring holds. Each comes back as
  a `WiringEntry`, with the impl behind it, its table, and its key. `CanDescribeKeyByOwnName` asks
  how the program wrote a key, and `CanSplitPath` for the first segment of a key that is a path.
  `CanRecognizeNamespace` asks whether a trait is a namespace. `CanReadDelegate` asks what an entry
  maps its key to, and `CanReadJoinedDelegate` what an entry for every key, such as the join of a
  namespace, maps one key to. `CanRecognizeRedirect` asks whether that is a redirect in place of a
  provider, and `CanReadRedirect` which path it redirects the key to. `CanDescribeKey` words a key
  as well, with each type by its shortest path. `CanRecognizeTableLookup` asks whether a trait is
  the one by which a type looks a key up in its wiring.
- **Impls:** `CanFindOwnerImpl` asks whether a type implements a trait by an impl of its own.
  `CanListLocalImpls` asks which impls of the program stand at a place, each as a `LocalImpl`.
  `CanReadImplHeader` asks which trait an impl is of, and for which types, as an `ImplHeader`, in
  which `GeneratedContext` finds the context. `CanListBoundedTypes` asks which types an impl bounds
  by a trait. `CanCheckHolds` asks whether the impls satisfy a requirement, and
  `CanCheckHoldsUnder` whether they do together with the bounds that a definition declares.
  `CanReadTraitRef` asks which trait a requirement is about, `CanReadBoundParts` which type it is
  on, and `CanReadProviderContext` which context a provider has to serve. `CanBuildObligation`
  makes such a trait a requirement again, and `CanReadImplObligations` what the impl behind it
  requires in turn. `CanRecognizeMacroImpl` asks whether one of CGP's macros wrote an impl, and
  `CanFindContextParam` where that macro was called. `CanRecognizeMisusedDependency` asks whether
  an impl declares a component by its provider trait. `CanFindCallTraits` asks which traits a
  method call can resolve through.
- **Extensible data:** `CanReadBuilderStep` asks what a builder step builds, and
  `CanNameBuilderStepMethod` which method runs the step. `CanReadDispatchWalk` asks which method a
  hidden trait runs on the variants of an enum, and `CanReadDispatchStep` which variant is next.
  `CanRecognizeDataTrait` asks whether a trait belongs to CGP's extensible data, and
  `CanNameDataDerive` which derive implements it. `CanCheckDerive` asks whether the program can add
  such a derive to a type.

In `cargo-cgp` itself, the context holds the compiler's handle, and a provider reads the answer from
there.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
