//! Tests for the decision on an undeclared trait, over a program given as lists.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{TraitParam, WrittenType};
use cargo_cgp_undeclared_traits::{
    ClassifyUndeclaredTrait as _, DeclaredAs, DeclaredReceiver as _, ReceiverType, UndeclaredTrait,
};

use crate::undeclared_traits::call_cx::{
    CARET, Change, FN_IMPL, Fixed, Kind, PROVIDER_IMPL, ProgramCx, at, call_in, declared, shop,
    types,
};

/// The program [`shop`] where the function of [`FN_IMPL`] calls `greet` on its context.
fn greeting() -> ProgramCx {
    let mut program = shop();
    program.calls = vec![call_in(FN_IMPL, 1, "greet", None)];
    program.receivers = vec![(1, ReceiverType::<ProgramCx>::Parameter("?Self"))];
    program.fixed = vec![fixes(1, "shop::CanGreet", "?Self", &[])];
    program
}

/// What the call `call` of a method of `path` on `context` fixes, in the form `context.method(…)`.
fn fixes(
    call: usize,
    path: &'static str,
    context: &'static str,
    arguments: &[Option<&'static str>],
) -> Fixed {
    Fixed {
        call,
        function: path,
        leading: vec![context],
        skip_receiver: true,
        arguments: arguments.to_vec(),
    }
}

/// The claim on the call at the caret, where the diagnostic names `spans` and says that the call is
/// on the context of [`FN_IMPL`].
fn classify(program: &ProgramCx, spans: &[ByteRange]) -> Option<Claim<UndeclaredTrait>> {
    program.classify_undeclared_trait(CARET, "Self", spans)
}

/// The name of the trait that is reported, or `None` for any other answer.
fn reported(program: &ProgramCx, spans: &[ByteRange]) -> Option<String> {
    match classify(program, spans) {
        Some(Claim::Take(undeclared)) => Some(undeclared.trait_name),
        _ => None,
    }
}

// Property: a trait is reported only for a call at the caret, in the impl of a definition of CGP
//   that is over a type parameter.
// Concern: an impl by hand takes no `#[uses]`, and one for a type of the program fails for a reason
//   of that type.
// Handled: each of these impls leaves the error.
#[test]
fn a_trait_is_reported_only_in_the_impl_of_a_definition() {
    let taken = Claim::Take(UndeclaredTrait {
        trait_name: "CanGreet".to_owned(),
        bound: Some("CanGreet".to_owned()),
        unresolved: Vec::new(),
        is_advisable: false,
    });
    assert_eq!(classify(&greeting(), &[]), Some(taken));
    let left: [(&str, Change); 5] = [
        ("no call at the caret", |program| {
            program.calls[0].0 = at(0, 5);
        }),
        ("a call in no impl", |program| {
            program.calls[0].1.impl_did = None;
        }),
        ("an impl by hand", |program| {
            program.definition_impls.clear()
        }),
        ("an impl over types of the program", |program| {
            program.headers[0].1.self_type = "App";
            program.headers[0].1.first_argument = Some("Text");
        }),
        (
            "an impl for a type, of a trait without arguments",
            |program| {
                program.headers[0].1.self_type = "App";
                program.headers[0].1.first_argument = None;
            },
        ),
    ];
    for (why, change) in left {
        let mut program = greeting();
        change(&mut program);
        assert_eq!(classify(&program, &[]), None, "{why}");
    }
}

// Property: a trait is reported exactly when the type that the compiler gives the receiver is the
//   context of the impl around the call, whatever the program declares the receiver as.
// Concern: `#[uses]` cannot bound another type, also one that holds the context, so a call on one
//   needs another fix.
// Handled: the whole type is compared with the name of the context's parameter.
#[test]
fn the_receivers_type_decides_whether_a_call_is_on_the_context() {
    type Receiver = ReceiverType<ProgramCx>;
    for (impl_did, context, name) in [
        (FN_IMPL, "?Self", "Self"),
        (PROVIDER_IMPL, "?Context", "Context"),
    ] {
        for declared in [
            Receiver::Parameter(context),
            Receiver::Parameter("Text"),
            Receiver::Annotated(WrittenType::<ProgramCx>::Other),
            Receiver::Unread,
        ] {
            let mut program = shop();
            program.calls = vec![call_in(impl_did, 1, "greet", None)];
            program.receivers = vec![(1, declared)];
            program.fixed = vec![fixes(1, "shop::CanGreet", context, &[])];
            let on = |receiver: &str| {
                program
                    .classify_undeclared_trait(CARET, receiver, &[])
                    .is_some()
            };
            assert!(on(name), "`{impl_did}`, {declared:?}");
            for other in [
                "T",
                "Text",
                &format!("Option<{name}>"),
                &format!("a::{name}"),
                "",
            ] {
                assert!(!on(other), "`{impl_did}`, {declared:?}, on `{other}`");
            }
        }
    }
}

// Property: a call declares its receiver as the context when its qualifier or the annotation of the
//   receiver has the name of the context's parameter, or is the `Self` of an impl for the context,
//   or when the receiver is a parameter of that type. Any other declaration is of another type, and
//   a receiver without one is unread.
#[test]
fn a_receiver_is_declared_as_the_context_by_its_name_or_its_type() {
    type Written = WrittenType<ProgramCx>;
    type Receiver = ReceiverType<ProgramCx>;
    for (impl_did, context, param, shadow) in [
        (FN_IMPL, "?Self", "wave::Self", "nested::Self"),
        (
            PROVIDER_IMPL,
            "?Context",
            "greet::Context",
            "nested::Context",
        ),
    ] {
        let blanket_impl = (impl_did == FN_IMPL).then_some(impl_did);
        let of_self = match blanket_impl {
            Some(_) => DeclaredAs::Context,
            None => DeclaredAs::Another,
        };
        let written = [
            (Written::Param(param), DeclaredAs::Context),
            (Written::Param(shadow), DeclaredAs::Context),
            (Written::Param("nested::Other"), DeclaredAs::Another),
            (Written::ImplSelf(impl_did), of_self),
            (Written::ImplSelf("another impl"), DeclaredAs::Another),
            (Written::Definition, DeclaredAs::Another),
            (Written::Other, DeclaredAs::Another),
        ];
        let receivers = [
            (Receiver::Parameter(context), DeclaredAs::Context),
            (Receiver::Parameter("?T"), DeclaredAs::Another),
            (Receiver::Parameter("Text"), DeclaredAs::Another),
            (Receiver::Unread, DeclaredAs::Unread),
        ];
        let annotated = written.map(|(written, expected)| (Receiver::Annotated(written), expected));
        let by_receiver = receivers.into_iter().chain(annotated);
        let cases = by_receiver
            .map(|(receiver, expected)| (None, receiver, expected))
            .chain(written.map(|(written, expected)| (Some(written), Receiver::Unread, expected)));
        for (qualifier, receiver, expected) in cases {
            let mut program = shop();
            let (_, call) = call_in(impl_did, 1, "greet", qualifier);
            program.receivers = vec![(1, receiver)];
            assert_eq!(
                program.declared_receiver(&call, context, blanket_impl),
                expected,
                "`{impl_did}`, {qualifier:?}, {receiver:?}"
            );
        }
    }
}

// Property: of two calls at the caret, the one whose receiver is declared as the context is taken
//   before one without a declaration, and that one before a call on another type. Of two that are
//   alike, the last one is taken.
// Concern: a macro writes a call on the context beside one on another type, and rustc reports each
//   at the same place. The help writes the arguments of the call that is taken.
// Handled: the calls are ranked by what their receivers are declared as.
#[test]
fn the_call_that_is_declared_on_the_context_is_taken() {
    type Receiver = ReceiverType<ProgramCx>;
    // From the least to the most likely.
    let kinds = [
        Receiver::Parameter("Text"),
        Receiver::Unread,
        Receiver::Parameter("?Self"),
    ];
    for (first, of_first) in kinds.into_iter().enumerate() {
        for (second, of_second) in kinds.into_iter().enumerate() {
            let mut program = greeting();
            program.traits[1].params = types(&["A"]);
            program.calls.push(call_in(FN_IMPL, 2, "greet", None));
            program.receivers = vec![(1, of_first), (2, of_second)];
            program.fixed = vec![
                fixes(1, "shop::CanGreet", "?Self", &[Some("u8")]),
                fixes(2, "shop::CanGreet", "?Self", &[Some("bool")]),
            ];
            let expected = if first > second {
                "CanGreet<u8>"
            } else {
                "CanGreet<bool>"
            };
            match classify(&program, &[]) {
                Some(Claim::Take(found)) => {
                    assert_eq!(
                        found.bound.as_deref(),
                        Some(expected),
                        "{of_first:?}, {of_second:?}"
                    );
                }
                other => panic!("{other:?}"),
            }
        }
    }
}

// Property: a call in an impl that takes no `#[uses]`, or whose context has another name, never
//   stands for one that the message can be about.
#[test]
fn a_call_in_another_impl_at_the_caret_is_passed() {
    let mut program = greeting();
    program.calls.push(call_in(PROVIDER_IMPL, 2, "greet", None));
    program
        .calls
        .push(call_in("impl by hand", 3, "greet", None));
    program
        .receivers
        .push((2, ReceiverType::<ProgramCx>::Parameter("?Context")));
    assert_eq!(reported(&program, &[]).as_deref(), Some("CanGreet"));
}

/// A program where two consumer traits, two blanket traits, a provider trait, and a plain trait
/// have a function `greet`. The blanket traits come first in the compiler's order. `is_method` says
/// whether the functions have a receiver.
fn crowded(qualifier: Option<WrittenType<ProgramCx>>, is_method: bool) -> ProgramCx {
    let mut program = greeting();
    program.calls = vec![call_in(FN_IMPL, 1, "greet", qualifier)];
    program.traits = vec![
        declared("shop::Plain", Kind::Plain, 100, "greet"),
        declared("shop::Greeter", Kind::Provider, 110, "greet"),
        declared("fns::Greet", Kind::Blanket, 120, "greet"),
        declared("fns::GreetAgain", Kind::Blanket, 130, "greet"),
        declared(
            "shop::CanGreet",
            Kind::Consumer("shop::Greeter"),
            140,
            "greet",
        ),
        declared(
            "mall::CanGreetAll",
            Kind::Consumer("mall::AllGreeter"),
            150,
            "greet",
        ),
    ];
    program.fixed.clear();
    for found in &mut program.traits {
        found.functions[0].1 = is_method;
        let mut fixed = fixes(1, found.path, "?Self", &[]);
        fixed.skip_receiver = is_method && qualifier.is_none();
        program.fixed.push(fixed);
    }
    program
}

// Property: the candidates of a call are the consumer traits and then the blanket traits, each in
//   the compiler's order, and the first that the impl does not declare is reported. A bound by the
//   trait declares it when it is on the context. With a trait that the diagnostic points at, only
//   such traits count.
// Concern: traits of different modules share a method's name, and a provider trait has the function
//   of its consumer trait.
// Handled: a place in the diagnostic on a trait's definition decides, and provider traits and plain
//   ones are no candidates.
// Concern: a bound on another type, as in `where Friend: CanGreet`, looks like the declaration.
// Handled: the trait is still reported beside such a bound.
#[test]
fn the_first_undeclared_candidate_is_reported() {
    let in_order = ["CanGreet", "CanGreetAll", "Greet", "GreetAgain"];
    let of_self = Some(WrittenType::<ProgramCx>::ImplSelf(FN_IMPL));
    for (qualifier, is_method) in [(None, true), (of_self, true), (of_self, false)] {
        let mut program = crowded(qualifier, is_method);
        for expected in in_order {
            let found = reported(&program, &[]);
            assert_eq!(found.as_deref(), Some(expected), "{qualifier:?}");
            let declared = program.traits.iter();
            let mut path =
                declared.filter(|declared| declared.path.ends_with(&format!("::{expected}")));
            let path = path.next().expect("the trait is declared").path;
            program.bounds.push((FN_IMPL, path, "?T"));
            let found = reported(&program, &[]);
            assert_eq!(found.as_deref(), Some(expected), "bounded on another type");
            program.bounds.push((FN_IMPL, path, "?Self"));
        }
        assert_eq!(classify(&program, &[]), None, "each one is declared");

        let mut program = crowded(qualifier, is_method);
        let on = |name: &str| {
            let mut traits = program.traits.iter();
            let found = traits.find(|declared| declared.path.ends_with(name));
            found.expect("the trait is declared").at
        };
        let (blanket, consumer) = (on("::GreetAgain"), on("::CanGreetAll"));
        let (plain, provider) = (on("::Plain"), on("::Greeter"));
        for (spans, expected) in [
            (vec![at(0, 5), blanket], "GreetAgain"),
            (vec![blanket, consumer], "CanGreetAll"),
            (vec![plain, provider], "CanGreet"),
            (vec![at(blanket.hi, blanket.hi)], "CanGreet"),
        ] {
            let found = reported(&program, &spans);
            assert_eq!(found.as_deref(), Some(expected), "{qualifier:?}, {spans:?}");
        }
        program.bounds.push((FN_IMPL, "fns::GreetAgain", "?Self"));
        assert_eq!(
            classify(&program, &[blanket]),
            None,
            "the noted one is declared"
        );
    }
}

// Property: with a trait in scope at the call, only such candidates count, in their order, and a
//   place in the diagnostic chooses among them alone. A trait in scope that is no candidate
//   changes nothing.
// Concern: for `Self::greet(self)`, rustc points at no trait, and the first consumer trait can be
//   one that the module does not import.
// Handled: the traits in scope at the call are read, whatever the diagnostic points at.
#[test]
fn a_candidate_in_scope_is_reported_before_the_others() {
    let of_self = Some(WrittenType::<ProgramCx>::ImplSelf(FN_IMPL));
    for (qualifier, is_method) in [(None, true), (of_self, true), (of_self, false)] {
        for (in_scope, noted, expected) in [
            (&[(1, "fns::Greet")][..], None, Some("Greet")),
            (
                &[(1, "fns::GreetAgain"), (1, "mall::CanGreetAll")],
                None,
                Some("CanGreetAll"),
            ),
            (
                &[(1, "fns::GreetAgain"), (1, "mall::CanGreetAll")],
                Some("fns::GreetAgain"),
                Some("GreetAgain"),
            ),
            (&[(1, "fns::Greet")], Some("shop::CanGreet"), Some("Greet")),
            (&[(1, "shop::Plain")], None, Some("CanGreet")),
            (&[(1, "shop::Greeter")], None, Some("CanGreet")),
            (&[(2, "fns::Greet")], None, Some("CanGreet")),
        ] {
            let mut program = crowded(qualifier, is_method);
            program.in_scope = in_scope.to_vec();
            let at_noted = program.traits.iter();
            let at_noted = at_noted.filter(|declared| Some(declared.path) == noted);
            let spans: Vec<_> = at_noted.map(|declared| declared.at).collect();
            let found = reported(&program, &spans);
            assert_eq!(
                found.as_deref(),
                expected,
                "{qualifier:?}, {in_scope:?}, {noted:?}"
            );
        }
        let mut program = crowded(qualifier, is_method);
        program.in_scope = vec![(1, "fns::Greet")];
        program.bounds = vec![(FN_IMPL, "fns::Greet", "?Self")];
        assert_eq!(
            classify(&program, &[]),
            None,
            "the one in scope is declared"
        );
    }
}

// Property: a trait that is declared under its provider trait drops the error, also when it is
//   declared by itself as well. A candidate before it that is not declared is reported, and one
//   that is declared is passed.
#[test]
fn a_trait_declared_under_its_provider_trait_drops_the_error() {
    let mut program = crowded(None, true);
    program.misused = vec![(FN_IMPL, "mall::AllGreeter")];
    assert_eq!(reported(&program, &[]).as_deref(), Some("CanGreet"));
    program.bounds = vec![(FN_IMPL, "shop::CanGreet", "?Self")];
    assert_eq!(classify(&program, &[]), Some(Claim::Drop));
    program.bounds.push((FN_IMPL, "mall::CanGreetAll", "?Self"));
    assert_eq!(classify(&program, &[]), Some(Claim::Drop));
    program.misused = vec![(PROVIDER_IMPL, "mall::AllGreeter")];
    assert_eq!(
        reported(&program, &[]).as_deref(),
        Some("Greet"),
        "another impl's"
    );
}

// Property: the message and the bound have the name that the module around the impl has for the
//   trait, and that of its declaration where the module has none.
// Concern: `use GetCount as Counted` leaves the module without the name `GetCount`.
// Handled: the name is looked up among those of the module around the impl.
#[test]
fn a_trait_has_the_name_that_the_module_gives_it() {
    let named = |module_names: &[_]| {
        let mut program = greeting();
        program.traits[1].params = types(&["A"]);
        program.fixed = vec![fixes(1, "shop::CanGreet", "?Self", &[Some("u8")])];
        program.module_names = module_names.to_vec();
        match classify(&program, &[]) {
            Some(Claim::Take(found)) => (found.trait_name, found.bound.expect("a bound")),
            other => panic!("{other:?}"),
        }
    };
    let own = ("CanGreet".to_owned(), "CanGreet<u8>".to_owned());
    let renamed = ("Greets".to_owned(), "Greets<u8>".to_owned());
    assert_eq!(named(&[]), own);
    assert_eq!(named(&[(FN_IMPL, "shop::CanGreet", "Greets")]), renamed);
    assert_eq!(named(&[(PROVIDER_IMPL, "shop::CanGreet", "Greets")]), own);
    assert_eq!(named(&[(FN_IMPL, "shop::Greeter", "Greets")]), own);
}

// Property: the trait is in scope exactly when the module has a name for it, or a block around the
//   definition has the name of the bound, which leaves out the arguments. Another name in a block
//   does not count, and neither does one around another impl.
#[test]
fn a_trait_is_in_scope_by_the_name_of_its_bound() {
    type Names = Vec<(&'static str, &'static str, &'static str)>;
    let trait_as = |of, name| vec![(of, "shop::CanGreet", name)];
    let cases: [(Names, Names, bool); 6] = [
        (vec![], vec![], false),
        (trait_as(FN_IMPL, "CanGreet"), vec![], true),
        (trait_as(FN_IMPL, "Greets"), vec![], true),
        (vec![], trait_as(FN_IMPL, "CanGreet"), true),
        (vec![], trait_as(FN_IMPL, "Greets"), false),
        (vec![], trait_as(PROVIDER_IMPL, "CanGreet"), false),
    ];
    for (module_names, block_names, expected) in cases {
        let mut program = greeting();
        program.traits[1].params = types(&["A"]);
        program.fixed = vec![fixes(1, "shop::CanGreet", "?Self", &[Some("u8")])];
        program.module_names.clone_from(&module_names);
        program.block_names.clone_from(&block_names);
        match classify(&program, &[]) {
            Some(Claim::Take(found)) => assert_eq!(
                found.is_advisable, expected,
                "{module_names:?}, {block_names:?}"
            ),
            other => panic!("{other:?}"),
        }
    }
}

// Property: a trait in scope is not advised exactly when the impl around the call is of the trait's
//   provider trait, for each type that the call fixes. The message still names the trait, with the
//   arguments that it would have in the bound.
// Concern: with the bound, a context that wires the provider leads back to it, so the advice moves
//   the error to the check of that context.
// Handled: the header of the impl is compared with the call.
// Concern: a provider for a list can need the component for another type, or for one that the call
//   leaves open.
// Handled: every argument has to be fixed and equal.
#[test]
fn what_the_impl_provides_is_not_advised() {
    let advised = |change: Change| {
        let mut program = shop();
        program.calls = vec![call_in(PROVIDER_IMPL, 1, "greet", None)];
        program.receivers = vec![(1, ReceiverType::<ProgramCx>::Parameter("?Context"))];
        program.traits[1].params = types(&["A", "B"]);
        program.module_names = vec![(PROVIDER_IMPL, "shop::CanGreet", "CanGreet")];
        program.header_arguments = vec![(PROVIDER_IMPL, vec!["u8", "Vec<?T>"])];
        let given = [Some("u8"), Some("Vec<?T>")];
        program.fixed = vec![fixes(1, "shop::CanGreet", "?Context", &given)];
        change(&mut program);
        match program.classify_undeclared_trait(CARET, "Context", &[]) {
            Some(Claim::Take(found)) => (found.is_advisable, found.bound.expect("a bound")),
            other => panic!("{other:?}"),
        }
    };
    let own = "CanGreet<u8, B>".to_owned();
    assert_eq!(advised(|_| ()), (false, own.clone()));
    let without: Change = |program| {
        program.traits[1].params.clear();
        program.header_arguments.clear();
        program.fixed[0].arguments.clear();
    };
    assert_eq!(advised(without), (false, "CanGreet".to_owned()));
    let others: [(&str, &str, Change); 4] = [
        ("another type", "CanGreet<bool, B>", |program| {
            program.fixed[0].arguments[0] = Some("bool");
        }),
        (
            "another type with the parameter",
            "CanGreet<u8, B>",
            |program| program.fixed[0].arguments[1] = Some("?T"),
        ),
        ("an open argument", "CanGreet<A, B>", |program| {
            program.fixed[0].arguments[0] = None;
        }),
        ("another component", "CanGreet<u8, B>", |program| {
            program.headers[1].1.trait_did = "shop::Shower";
        }),
    ];
    for (why, bound, change) in others {
        assert_eq!(advised(change), (true, bound.to_owned()), "{why}");
    }
}

// Property: the arguments of a call are compared with the function's inputs after the receiver
//   exactly when the call is a method call, since only a call by a path writes the receiver.
#[test]
fn a_call_by_a_path_writes_its_receiver() {
    let of_self = Some(WrittenType::<ProgramCx>::ImplSelf(FN_IMPL));
    for (qualifier, has_receiver, skip_receiver) in [
        (None, true, true),
        (of_self, true, false),
        (of_self, false, false),
    ] {
        let mut program = greeting();
        program.calls = vec![call_in(FN_IMPL, 1, "greet", qualifier)];
        program.traits[1].params = types(&["A"]);
        program.traits[1].functions[0].1 = has_receiver;
        let mut wrong = fixes(1, "shop::CanGreet", "?Self", &[None]);
        wrong.skip_receiver = !skip_receiver;
        let mut right = fixes(1, "shop::CanGreet", "?Self", &[Some("u8")]);
        right.skip_receiver = skip_receiver;
        program.fixed = vec![wrong, right];
        match classify(&program, &[]) {
            Some(Claim::Take(found)) => assert_eq!(
                found.bound.as_deref(),
                Some("CanGreet<u8>"),
                "{qualifier:?}, with a receiver: {has_receiver}"
            ),
            other => panic!("{other:?}"),
        }
    }
}

// Property: the bound has each argument that the call fixes, and a parameter stands by its name,
//   and is listed, when the call leaves it open or fixes it to a type with a generic parameter. A
//   trait with a lifetime or a constant has no bound.
// Concern: `#[uses]` cannot name a parameter of the function.
// Handled: an argument that holds one counts as open.
#[test]
fn a_bound_has_the_arguments_that_an_attribute_can_name() {
    let arguments = |given: &[Option<&'static str>]| {
        let mut program = greeting();
        program.traits[1].params = types(&["A", "B"]);
        program.fixed = vec![fixes(1, "shop::CanGreet", "?Self", given)];
        match classify(&program, &[]) {
            Some(Claim::Take(undeclared)) => (undeclared.bound, undeclared.unresolved),
            other => panic!("{other:?}"),
        }
    };
    for (given, bound, unresolved) in [
        ([Some("u8"), Some("Text")], "CanGreet<u8, Text>", &[][..]),
        ([None, Some("Text")], "CanGreet<A, Text>", &["A"]),
        ([Some("u8"), Some("Vec<?T>")], "CanGreet<u8, B>", &["B"]),
        ([Some("?T"), None], "CanGreet<A, B>", &["A", "B"]),
    ] {
        let expected = unresolved.iter().map(|&name: &&str| name.to_owned());
        let expected = (Some(bound.to_owned()), expected.collect());
        assert_eq!(arguments(&given), expected, "{given:?}");
    }
    let mut program = greeting();
    program.traits[1].params = types(&["A"]);
    program.traits[1].params.push(TraitParam {
        name: "N".to_owned(),
        is_type: false,
    });
    program.fixed.clear();
    let without = UndeclaredTrait {
        trait_name: "CanGreet".to_owned(),
        bound: None,
        unresolved: Vec::new(),
        is_advisable: false,
    };
    assert_eq!(classify(&program, &[]), Some(Claim::Take(without)));
}
