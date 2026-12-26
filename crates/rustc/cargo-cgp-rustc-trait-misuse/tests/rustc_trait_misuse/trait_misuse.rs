//! The questions on a misused trait, answered by the compiler's context.
//!
//! The harness stops after name resolution here, since the compiler rejects the impls that the
//! decisions are about.

use cargo_cgp_facts::{
    CanNameItem as _, CanReadComponentKey as _, CanReadSourceText as _,
    CanRecognizeMisusedDependency as _,
};
use cargo_cgp_rustc_testing::{definition_of, last_place_of};
use cargo_cgp_trait_misuse::{
    ArgumentKind, BoundedType, CanCountTypeParams as _, CanListContextImpls as _,
    CanListTypeImpls as _, CanRecognizeMissingMarker as _, ContextImpl, ImplForType, SelfType,
    WrittenTrait,
};
use rustc_span::Span;

use crate::rustc_trait_misuse::support::{ReaderCx, trait_named, with_names};

/// The names that a program takes from the module of [`with_names`].
const IMPORTS: &str = "use cgp::prelude::*;
    use shop::{CanGreet, CanRead, Greeter, GreeterComponent, Reader, ReaderComponent};\n";

/// The text of the program at `span`.
fn text(cx: ReaderCx<'_>, span: Span) -> String {
    cx.source_text(span).expect("the place has a source")
}

/// The impls with a context parameter that the program writes the trait of, by their providers.
fn written_for<'tcx>(cx: ReaderCx<'tcx>, provider: &str) -> Vec<ContextImpl<ReaderCx<'tcx>>> {
    let mut impls = cx.context_impls();
    impls.retain(|found| found.is_header_written && self_name(cx, &found.self_type) == provider);
    impls
}

/// The name of a provider, or what else the type of an impl is.
fn self_name<'tcx>(cx: ReaderCx<'tcx>, self_type: &SelfType<ReaderCx<'tcx>>) -> String {
    match self_type {
        SelfType::<ReaderCx<'_>>::Provider(provider) => cx.item_name(*provider),
        SelfType::<ReaderCx<'_>>::NoDefinition => "no definition".to_owned(),
        SelfType::<ReaderCx<'_>>::Other => "other".to_owned(),
    }
}

/// The name of a trait as the source has it, with the kind and the text of each argument. A
/// context has no text, since its place is the macro's.
fn read_trait<'tcx>(
    cx: ReaderCx<'tcx>,
    written: &WrittenTrait<ReaderCx<'tcx>>,
) -> (String, Vec<(ArgumentKind, String)>) {
    let arguments = written.arguments.iter().map(|argument| {
        let text = match argument.kind {
            ArgumentKind::Context => String::new(),
            _ => text(cx, argument.span),
        };
        (argument.kind, text)
    });
    (text(cx, written.name), arguments.collect())
}

// Property: an impl of `#[cgp_impl]` has the trait of its header and each of its bounds, with the
//   arguments in the written order, the context after the lifetimes, and the associated items last.
//   A bound is told by what it is on, and one whose trait does not resolve is left out. The bounds
//   beside the parameters come before those of the `where` clause.
#[test]
fn an_impl_is_read_as_its_source_writes_it() {
    let items = format!(
        "{IMPORTS}
        pub trait Sized2<T, const N: usize> {{}}
        #[cgp_impl(new ReadThrough<Inner>)]
        #[uses(Reader<'static, u8>, Unknown<u8>, Iterator<Item = u8>, Sized2<_, 3>)]
        #[use_provider(Inner: CanRead<'a, T>)]
        impl<'a, Inner: Clone, T> Reader<'a, T>
        where
            Vec<T>: Clone,
        {{
            fn read(&self, from: &'a T) {{}}
        }}"
    );
    with_names(&items, |cx, source| {
        let impls = written_for(cx, "ReadThrough");
        let [found] = &impls[..] else {
            panic!("the program writes one impl");
        };
        let header = found.header.as_ref().expect("the trait resolves");
        let own = |kind, text: &str| (kind, text.to_owned());
        let context = || own(ArgumentKind::Context, "");
        assert_eq!(
            read_trait(cx, header),
            (
                "Reader".to_owned(),
                vec![
                    own(ArgumentKind::Lifetime, "'a"),
                    context(),
                    own(ArgumentKind::Type, "T"),
                ]
            )
        );
        assert_eq!(header.trait_did, definition_of(cx.tcx, "shop::Reader"));
        let bounds: Vec<_> = found
            .bounds
            .iter()
            .map(|bound| {
                let (name, arguments) = read_trait(cx, &bound.bound);
                (bound.bounded, name, arguments)
            })
            .collect();
        let expected = [
            (BoundedType::Param, "Clone", vec![]),
            (BoundedType::Other, "Clone", vec![]),
            (
                BoundedType::Context,
                "Reader",
                vec![
                    own(ArgumentKind::Lifetime, "'static"),
                    own(ArgumentKind::Type, "u8"),
                ],
            ),
            (
                BoundedType::Context,
                "Iterator",
                vec![own(ArgumentKind::AssociatedItem, "Item = u8")],
            ),
            (
                BoundedType::Context,
                "Sized2",
                vec![own(ArgumentKind::Other, "_"), own(ArgumentKind::Other, "3")],
            ),
            (
                BoundedType::Param,
                "CanRead",
                vec![
                    own(ArgumentKind::Lifetime, "'a"),
                    context(),
                    own(ArgumentKind::Type, "T"),
                ],
            ),
        ]
        .map(|(bounded, name, arguments)| (bounded, name.to_owned(), arguments));
        assert_eq!(bounds, expected);
        let block = text(cx, found.span);
        assert!(block.starts_with("impl<'a, Inner: Clone, T>") && block.ends_with('}'));
        let call = last_place_of(cx.tcx, source, "#[cgp_impl(new ReadThrough<Inner>)]");
        assert!(call.contains(found.context_param.source_callsite()));
    });
}

// Property: the `Self` of a function's bound is the context, as `__Context__` is. The function's
//   trait stands on the function's name, so the program wrote it.
#[test]
fn a_functions_dependency_is_a_bound_on_the_context() {
    let items = format!(
        "{IMPORTS}
        #[cgp_fn]
        #[uses(Greeter)]
        pub fn wave(&self) {{}}"
    );
    with_names(&items, |cx, _| {
        let greeter = trait_named(cx.tcx, "Greeter");
        let own = trait_named(cx.tcx, "Wave");
        let impls = cx.context_impls();
        let of_wave = |found: &&ContextImpl<ReaderCx<'_>>| {
            let header = found.header.as_ref();
            header.is_some_and(|header| header.trait_did == own)
        };
        let found = impls.iter().find(of_wave).expect("the function's impl");
        assert!(found.is_header_written, "on the function's name");
        assert_eq!(self_name(cx, &found.self_type), "other");
        let bounds = found.bounds.iter();
        let on_greeter: Vec<_> = bounds
            .filter(|bound| bound.bound.trait_did == greeter)
            .map(|bound| (bound.bounded, bound.bound.arguments.len()))
            .collect();
        assert_eq!(on_greeter, [(BoundedType::Context, 0)]);
    });
}

// Property: an impl is listed for a type of any kind, and says which it is, as the component's own
//   blanket impl for a type parameter does. An impl whose header names its context has no context
//   parameter, so it is not listed, and neither is one by hand.
#[test]
fn an_impl_says_what_its_type_is() {
    let items = format!(
        "{IMPORTS}
        pub enum GreetEnum {{}}
        pub struct GreetOwn;
        pub type GreetAlias = GreetOwn;
        #[cgp_impl(GreetEnum)]
        impl CanGreet {{ fn greet(&self) {{}} }}
        #[cgp_impl(GreetAlias)]
        impl CanGreet {{ fn greet(&self) {{}} }}
        #[cgp_impl(Missing)]
        impl CanGreet {{ fn greet(&self) {{}} }}
        #[cgp_impl(GreetOwn)]
        impl<Named> CanGreet for Named {{ fn greet(&self) {{}} }}
        impl CanGreet for (GreetOwn, u8) {{ fn greet(&self) {{}} }}"
    );
    with_names(&items, |cx, _| {
        let greet = trait_named(cx.tcx, "CanGreet");
        let impls = cx.context_impls();
        let found: Vec<_> = impls
            .iter()
            .filter(|found| found.is_header_written)
            .filter(|found| {
                let header = found.header.as_ref();
                header.is_some_and(|header| header.trait_did == greet)
            })
            .map(|found| self_name(cx, &found.self_type))
            .collect();
        assert_eq!(found, ["other", "GreetEnum", "other", "no definition"]);
    });
}

// Property: a header counts as written only when the program names its trait outside a macro. The
//   `IsProviderFor` impl of a provider is the macro's, and so is the header that a macro of the
//   program writes. A trait that does not resolve is no trait.
#[test]
fn a_header_from_a_macro_is_not_written() {
    let items = format!(
        "{IMPORTS}
        pub struct GreetOwn;
        pub struct GreetLost;
        macro_rules! greet_by_macro {{
            ($provider:ident) => {{
                #[cgp_impl(new $provider)]
                impl CanGreet {{ fn greet(&self) {{}} }}
            }};
        }}
        greet_by_macro!(GreetMade);
        #[cgp_impl(GreetOwn)]
        impl Greeter {{ fn greet(&self) {{}} }}
        #[cgp_impl(GreetLost)]
        impl Unknown {{ fn greet(&self) {{}} }}"
    );
    with_names(&items, |cx, _| {
        let headers = |provider: &str| {
            let impls = cx.context_impls();
            let mut found: Vec<_> = impls
                .iter()
                .filter(|found| self_name(cx, &found.self_type) == provider)
                .map(|found| {
                    let header = found.header.as_ref();
                    let name = header.map(|header| cx.item_name(header.trait_did));
                    (found.is_header_written, name)
                })
                .collect();
            found.sort();
            found
        };
        let named = |written, name: &str| (written, Some(name.to_owned()));
        assert_eq!(
            headers("GreetOwn"),
            [named(false, "IsProviderFor"), named(true, "Greeter")]
        );
        assert_eq!(
            headers("GreetMade"),
            [named(false, "CanGreet"), named(false, "IsProviderFor")]
        );
        assert_eq!(
            headers("GreetLost"),
            [named(false, "IsProviderFor"), (true, None)]
        );
    });
}

// Property: the impls at a place are those whose type covers exactly its bytes, with the kind of
//   the type, the trait, and whether a macro wrote the trait.
#[test]
fn an_impl_is_found_by_the_place_of_its_type() {
    let items = format!(
        "{IMPORTS}
        pub struct ByHand;
        pub type Alias = ByHand;
        impl<Context> Greeter<Context> for ByHand {{ fn greet(_context: &Context) {{}} }}
        impl<Context> Greeter<Context> for Alias {{ fn greet(_context: &Context) {{}} }}
        impl<Context> Greeter<Context> for u64 {{ fn greet(_context: &Context) {{}} }}
        impl<Context> Greeter<Context> for (u8, u8) {{ fn greet(_context: &Context) {{}} }}
        impl<Context> Unknown<Context> for Vec<u8> {{}}
        pub struct Made;
        #[cgp_impl(Made)]
        impl Greeter {{ fn greet(&self) {{}} }}"
    );
    with_names(&items, |cx, source| {
        let at = |text: &str| {
            let found = cx.impls_for_type_at(last_place_of(cx.tcx, source, text));
            let read = |found: &ImplForType<ReaderCx<'_>>| {
                let name = found.trait_did.map(|trait_did| cx.item_name(trait_did));
                let self_type = self_name(cx, &found.self_type);
                (self_type, name, found.is_header_from_macro)
            };
            found.iter().map(read).collect::<Vec<_>>()
        };
        let greeter = || Some("Greeter".to_owned());
        for (text, self_type) in [
            ("Alias", "other"),
            ("u64", "no definition"),
            ("(u8, u8)", "other"),
        ] {
            assert_eq!(at(text), [(self_type.to_owned(), greeter(), false)]);
        }
        assert_eq!(at("Vec<u8>"), [("Vec".to_owned(), None, false)]);
        // The two impls of the macro share the provider's place, and the macro wrote both paths.
        let marker = Some("IsProviderFor".to_owned());
        let made = |name| ("Made".to_owned(), name, true);
        let by_macro = cx.impls_for_type_at(
            last_place_of(cx.tcx, source, "Made)]")
                .with_hi(last_place_of(cx.tcx, source, ")]\n        impl Greeter").lo()),
        );
        assert_eq!(by_macro.len(), 2);
        let names: Vec<_> = by_macro
            .iter()
            .map(|found| {
                let name = found.trait_did.map(|trait_did| cx.item_name(trait_did));
                (
                    self_name(cx, &found.self_type),
                    name,
                    found.is_header_from_macro,
                )
            })
            .collect();
        assert!(names.contains(&made(greeter())) && names.contains(&made(marker)));
        assert_eq!(at("for ByHand"), [], "more than the type");
        assert_eq!(at("Unknown"), [], "the name of the trait");
    });
}

// Property: an impl at a place has the names of its own parameters of every kind, in the written
//   order.
#[test]
fn an_impl_lists_the_names_of_its_parameters() {
    let items = format!(
        "{IMPORTS}
        pub struct ByHand<'a, T, const N: usize>(pub &'a T);
        impl<'a, Context, T, const N: usize> Greeter<Context> for ByHand<'a, T, N> {{
            fn greet(_context: &Context) {{}}
        }}
        impl Greeter<u8> for u64 {{ fn greet(_context: &u8) {{}} }}"
    );
    with_names(&items, |cx, source| {
        let params = |text: &str| {
            let mut found = cx.impls_for_type_at(last_place_of(cx.tcx, source, text));
            assert_eq!(found.len(), 1, "`{text}`");
            found.remove(0).params
        };
        assert_eq!(params("ByHand<'a, T, N>"), ["'a", "Context", "T", "N"]);
        assert_eq!(params("u64"), [""; 0]);
    });
}

// Property: the type parameters of a trait are counted without its `Self`, its lifetimes, and its
//   constants. A provider trait's include the context.
#[test]
fn the_type_parameters_of_a_trait_are_counted() {
    let items = "pub trait Plain {}\npub trait Mixed<'a, A, const N: usize, B> {}";
    with_names(items, |cx, _| {
        for (name, expected) in [
            ("Plain", 0),
            ("Mixed", 2),
            ("shop::Greeter", 1),
            ("shop::Reader", 2),
            ("shop::CanRead", 1),
        ] {
            let count = cx.type_param_count(definition_of(cx.tcx, name));
            assert_eq!(count, expected, "`{name}`");
        }
    });
}

// Property: a provider lacks its marker exactly when no `IsProviderFor` impl is for it and the
//   component, whatever arguments or contexts such an impl is for. One for every type counts for
//   none.
#[test]
fn a_marker_is_looked_for_by_provider_and_component() {
    let items = format!(
        "{IMPORTS}
        use cgp::core::component::IsProviderFor;
        pub struct ByHand;
        impl<Context> Greeter<Context> for ByHand {{ fn greet(_context: &Context) {{}} }}
        pub struct ForOther;
        impl<'a, T, Context> IsProviderFor<ReaderComponent<'a, T>, Context, ()> for ForOther {{}}
        pub struct ForOne<T>(pub T);
        impl IsProviderFor<GreeterComponent, u8, ()> for ForOne<u8> {{}}
        pub struct AnyKey;
        impl<Provider> IsProviderFor<AnyKey, u8, ()> for Provider {{}}"
    );
    with_names(&items, |cx, _| {
        let key_of = |name: &str| {
            let key = cx.component_key_of(definition_of(cx.tcx, name));
            key.expect("a provider trait has a key")
        };
        let (greeter, reader) = (key_of("shop::Greeter"), key_of("shop::Reader"));
        // Its one impl is for every type.
        let any_key = cx
            .tcx
            .type_of(definition_of(cx.tcx, "AnyKey"))
            .skip_binder();
        for (provider, key, expected) in [
            ("shop::GreetHello", greeter, false),
            ("shop::GreetHello", reader, true),
            ("ByHand", greeter, true),
            ("ForOther", greeter, true),
            ("ForOther", reader, false),
            ("ForOne", greeter, false),
            ("ByHand", any_key, true),
            ("ByHand", cx.tcx.types.u8, false),
        ] {
            let provider_did = definition_of(cx.tcx, provider);
            let lacks = cx.lacks_marker(provider_did, key);
            assert_eq!(lacks, expected, "`{provider}` for `{key}`");
        }
    });
}

// Property: an impl misuses a dependency exactly when a bound on its context names the provider
//   trait without the type that is its context. Each other bound on the trait is another mistake or
//   none, and so is one by another provider trait.
#[test]
fn a_misused_dependency_is_told_from_another_bound() {
    let items = format!(
        "{IMPORTS}
        #[cgp_fn]
        #[uses(Greeter)]
        pub fn greet_bare(&self) {{}}
        #[cgp_fn]
        #[uses(Reader<'static, u8>)]
        pub fn read_short(&self) {{}}
        #[cgp_fn]
        #[uses(Reader<'static>)]
        pub fn read_bare(&self) {{}}
        #[cgp_fn]
        #[uses(Reader<'static, Self, u8>)]
        pub fn read_full(&self) {{}}
        #[cgp_fn]
        #[uses(CanGreet)]
        pub fn greet_right(&self) {{}}
        #[cgp_fn]
        #[impl_generics(Inner: Greeter)]
        pub fn greet_inner(&self, #[implicit] inner: &Inner) {{}}"
    );
    with_names(&items, |cx, _| {
        for (own, provider_trait, expected) in [
            ("GreetBare", "shop::Greeter", true),
            ("GreetBare", "shop::Reader", false),
            ("ReadShort", "shop::Reader", true),
            ("ReadBare", "shop::Reader", true),
            ("ReadFull", "shop::Reader", false),
            ("GreetRight", "shop::Greeter", false),
            ("GreetInner", "shop::Greeter", false),
        ] {
            let mut impls = cx.tcx.all_impls(definition_of(cx.tcx, own));
            let impl_did = impls.next().expect("the function has an impl");
            let provider_did = definition_of(cx.tcx, provider_trait);
            let found = cx.names_provider_trait_in_uses(impl_did, provider_did);
            assert_eq!(found, expected, "`{own}` by `{provider_trait}`");
        }
        let foreign = cx.tcx.all_impls(trait_named(cx.tcx, "Clone")).next();
        let foreign = foreign.expect("an impl of `Clone`");
        assert!(!cx.names_provider_trait_in_uses(foreign, definition_of(cx.tcx, "shop::Greeter")));
    });
}
