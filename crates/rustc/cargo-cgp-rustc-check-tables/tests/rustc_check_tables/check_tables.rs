//! The questions on a check table, answered by the compiler's context.
//!
//! The harness compiles each source, so no check fails here. A check at the unit parameters passes
//! in these programs, since a provider serves `()` beside other parameters.

use cargo_cgp_check_tables::{
    CanFindCheckImpls as _, CanListPassingParams as _, CanReadCheckImpl as _,
    CanRecognizeParameterizedComponent as _, CanRecognizeRepeatedWiring as _,
    CanRecognizeUnitParams as _, CanRecognizeWiredCheck as _, CheckForm, CheckImpl,
};
use cargo_cgp_facts::{CanPrintTyByOwnName as _, CanReadSourceText as _};
use cargo_cgp_rustc_check_impls::impl_self_ty_span;
use cargo_cgp_rustc_check_tables::check_macro_at;
use cargo_cgp_rustc_testing::with_resolved_tcx;
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::rustc_check_tables::support::{ReaderCx, trait_named, with_subject};

/// A component with a type parameter, and a provider that serves `()` alone so far.
const SHOWER: &str = "#[cgp_component(Shower)]\n\
                      pub trait CanShow<T> { fn show(&self, value: &T); }\n\
                      pub struct ShowSome;\n\
                      #[cgp_impl(ShowSome)]\n\
                      impl Shower<()> { fn show(&self, _value: &()) {} }\n";

/// The place of the first impl of the trait `check_trait`, and the impl.
fn place_of(cx: ReaderCx<'_>, check_trait: &str) -> (Span, DefId) {
    let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, check_trait));
    let impl_did = impls.next().expect("the check has an impl");
    let span = impl_self_ty_span(cx.tcx, impl_did).expect("the impl is local");
    (span, impl_did)
}

/// The first of the checks at the place `span`.
fn first_check_at<'tcx>(cx: ReaderCx<'tcx>, span: Span) -> Option<CheckImpl<ReaderCx<'tcx>>> {
    cx.check_impls_at(span).into_iter().next()
}

/// The check that the one entry of the trait `check_trait` stands for.
fn check_of<'tcx>(cx: ReaderCx<'tcx>, check_trait: &str) -> CheckImpl<ReaderCx<'tcx>> {
    let (span, _) = place_of(cx, check_trait);
    first_check_at(cx, span).expect("a check is at the entry")
}

// Property: at the place of an entry is its check, with the context, the key, and the parameters
//   that the entry names, and the macro of its table. An entry that lists several gives a check
//   at each one's place.
#[test]
fn a_check_is_found_at_its_entry() {
    let wired = format!(
        "{SHOWER}\
         #[cgp_impl(ShowSome)]\n\
         impl Shower<u8> {{ fn show(&self, _value: &u8) {{}} }}\n\
         #[cgp_impl(ShowSome)]\n\
         impl Shower<String> {{ fn show(&self, _value: &String) {{}} }}\n\
         pub struct App;\n\
         pub struct Mall;\n\
         delegate_components! {{ App {{ ShowerComponent: ShowSome }} }}\n"
    );
    for (table, check_trait, entry, context, params, form) in [
        (
            "check_components! { App { ShowerComponent } }",
            "__CheckApp",
            "ShowerComponent",
            "App",
            None,
            Some(CheckForm::CheckComponents),
        ),
        (
            "check_components! { App { ShowerComponent: u8 } }",
            "__CheckApp",
            "ShowerComponent",
            "App",
            Some("u8"),
            Some(CheckForm::CheckComponents),
        ),
        (
            "check_components! { App { ShowerComponent: [u8, String] } }",
            "__CheckApp",
            "u8",
            "App",
            Some("u8"),
            Some(CheckForm::CheckComponents),
        ),
        (
            "delegate_and_check_components! { Mall { ShowerComponent: ShowSome } }",
            "__CanUseMall",
            "ShowerComponent",
            "Mall",
            None,
            Some(CheckForm::DelegateAndCheckComponents),
        ),
        (
            "pub trait Own: cgp::core::component::CanUseComponent<ShowerComponent, u8> {}\n\
             impl Own for App {}",
            "Own",
            "App",
            "App",
            Some("u8"),
            None,
        ),
    ] {
        with_subject(&format!("{wired}{table}"), "Subject = App", |cx, _, _| {
            let (span, impl_did) = place_of(cx, check_trait);
            assert_eq!(cx.source_text(span).as_deref(), Some(entry), "`{table}`");
            let check = first_check_at(cx, span).expect("the check is at its entry");
            assert_eq!(check.impl_did, impl_did, "`{table}`");
            assert_eq!(check.check_trait, trait_named(cx.tcx, check_trait));
            assert_eq!(cx.print_ty_by_own_name(check.context), context, "`{table}`");
            assert_eq!(cx.print_ty_by_own_name(check.component), "ShowerComponent");
            let named = check.params.map(|params| cx.print_ty_by_own_name(params));
            assert_eq!(named.as_deref(), params, "`{table}`");
            assert_eq!(check.form, form, "`{table}`");
        });
    }
}

// Property: the place has to be the entry's exactly. The span of the impl itself, which covers the
//   entry too, holds no check, and neither does the entry of a table that checks providers.
#[test]
fn no_check_is_found_elsewhere() {
    let items = format!(
        "{SHOWER}\
         pub struct App;\n\
         delegate_components! {{ App {{ ShowerComponent: ShowSome }} }}\n\
         check_components! {{ App {{ ShowerComponent }} }}\n\
         check_components! {{\n\
             #[check_trait(CheckSome)]\n\
             #[check_providers(ShowSome)]\n\
             App {{ ShowerComponent }}\n\
         }}"
    );
    with_subject(&items, "Subject = App", |cx, _, _| {
        let (span, impl_did) = place_of(cx, "__CheckApp");
        assert!(first_check_at(cx, span).is_some());
        let whole = cx.tcx.def_span(impl_did);
        assert!(whole.contains(span) && whole != span);
        assert_eq!(first_check_at(cx, whole), None, "the span of the impl");
        let (of_provider, _) = place_of(cx, "CheckSome");
        assert_eq!(first_check_at(cx, of_provider), None, "a provider's check");
    });
}

// Property: a component takes parameters when its trait has one of any kind, also where its key has
//   it too, and a type that is no key takes none.
#[test]
fn a_component_takes_the_parameters_of_its_trait() {
    let items = "#[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }\n\
                 #[cgp_component(Shower)]\n\
                 pub trait CanShow<T> { fn show(&self, value: &T); }\n\
                 #[cgp_component(Reader)]\n\
                 pub trait CanRead<'a> { fn read(&self, text: &'a str); }\n\
                 #[cgp_component { name: KeyedComponent<I>, provider: Keyed }]\n\
                 pub trait CanKey<I> { fn key(&self, value: &I); }\n\
                 pub struct Coin<T>(pub T);";
    for (key, expected) in [
        ("GreeterComponent", false),
        ("ShowerComponent", true),
        ("ReaderComponent", true),
        ("KeyedComponent<u8>", true),
        ("Coin<u8>", false),
        ("u8", false),
    ] {
        with_subject(items, &format!("Subject = {key}"), |cx, ty, _| {
            assert_eq!(cx.takes_params(ty), expected, "`{key}`");
        });
    }
}

// Property: `()` can be the parameters of a component without any, and of one with a single type
//   parameter, whatever its bounds. It cannot be two parameters, a lifetime, a lifetime beside a
//   type, or a parameter that the key fixes to another type. A type that is no key accepts it.
// Concern: the key of a component can hold its parameter, which a check over a generic context
//   leaves open.
// Handled: an open parameter stands for a type of its own, and not for `()`.
#[test]
fn a_component_accepts_unit_parameters_by_their_form() {
    let items = "#[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }\n\
                 #[cgp_component(Shower)]\n\
                 pub trait CanShow<T: Clone> { fn show(&self, value: &T); }\n\
                 #[cgp_component(Joiner)]\n\
                 pub trait CanJoin<A, B> { fn join(&self, a: &A, b: &B); }\n\
                 #[cgp_component(Reader)]\n\
                 pub trait CanRead<'a> { fn read(&self, text: &'a str); }\n\
                 #[cgp_component(Parser)]\n\
                 pub trait CanParse<'a, T> { fn parse(&self, text: &'a str) -> T; }\n\
                 #[cgp_component { name: KeyedComponent<I>, provider: Keyed }]\n\
                 pub trait CanKey<I> { fn key(&self, value: &I); }\n\
                 #[cgp_type]\n\
                 pub trait HasPairType<A, B> { type Pair; }";
    for (key, expected) in [
        ("GreeterComponent", true),
        ("ShowerComponent", true),
        ("JoinerComponent", false),
        ("PairTypeProviderComponent", false),
        ("ReaderComponent", false),
        ("ParserComponent", false),
        ("KeyedComponent<()>", true),
        ("KeyedComponent<u8>", false),
        ("u8", true),
    ] {
        with_subject(items, &format!("Subject = {key}"), |cx, ty, _| {
            assert_eq!(cx.accepts_unit_params(ty), expected, "`{key}`");
        });
    }
    with_subject(items, "Subject<T> = KeyedComponent<T>", |cx, ty, _| {
        assert!(!cx.accepts_unit_params(ty), "an open parameter of the key");
    });
}

// Property: a check is wired when its context has an entry for the component: a plain one, one
//   under a bound that the check declares, the redirect of an `open` statement, or that of a joined
//   namespace. An entry of another context or for another component is none, and neither is an impl
//   of the consumer trait.
// Reaches: `with_resolved_tcx` runs the check on programs whose checks fail.
#[test]
fn a_check_is_wired_by_an_entry_of_its_context() {
    let program = format!(
        "use cgp::prelude::*;\n{SHOWER}\
         #[cgp_component(Greeter)]\n\
         #[prefix(@app in DefaultNamespace)]\n\
         pub trait CanGreet {{ fn greet(&self); }}\n\
         pub struct App;\n\
         pub struct Mall;\n\
         pub struct Shop<T>(pub T);\n"
    );
    for (wiring, context, component, expected) in [
        ("App { ShowerComponent: ShowSome }", "App", "Shower", true),
        ("App { open ShowerComponent; }", "App", "Shower", true),
        (
            "App { namespace DefaultNamespace; }",
            "App",
            "Greeter",
            true,
        ),
        (
            "App { namespace DefaultNamespace; }",
            "App",
            "Shower",
            false,
        ),
        (
            "<T: Clone> Shop<T> { ShowerComponent: ShowSome }",
            "<T: Clone> Shop<T>",
            "Shower",
            true,
        ),
        (
            "<T: Clone> Shop<T> { ShowerComponent: ShowSome }",
            "<T> Shop<T>",
            "Shower",
            false,
        ),
        ("Mall { ShowerComponent: ShowSome }", "App", "Shower", false),
        ("App { GreeterComponent: ShowSome }", "App", "Shower", false),
    ] {
        let source = format!(
            "{program}delegate_components! {{ {wiring} }}\n\
             check_components! {{ #[check_trait(CheckIt)] {context} {{ {component}Component }} }}"
        );
        with_resolved_tcx(&source, |tcx| {
            let cx = ReaderCx { tcx };
            let check = check_of(cx, "CheckIt");
            assert_eq!(cx.is_wired(&check), expected, "`{wiring}` for `{context}`");
        });
    }
    let by_hand = format!(
        "{program}impl CanShow<u8> for App {{ fn show(&self, _value: &u8) {{}} }}\n\
         check_components! {{ App {{ ShowerComponent }} }}"
    );
    with_resolved_tcx(&by_hand, |tcx| {
        let cx = ReaderCx { tcx };
        assert!(!cx.is_wired(&check_of(cx, "__CheckApp")), "an impl by hand");
    });
}

/// Check the parameters at which the one check of a program with `items` and `table` would pass.
fn check_passing(items: &str, table: &str, check_trait: &str, expected: &[&str]) {
    let source = format!("{SHOWER}{items}\n{table}");
    with_subject(&source, "Subject = ShowSome", |cx, _, _| {
        let check = check_of(cx, check_trait);
        let mut passing: Vec<String> = cx
            .passing_params(&check)
            .into_iter()
            .map(|params| cx.print_ty_by_own_name(params))
            .collect();
        passing.sort();
        assert_eq!(passing, expected, "`{items}`");
    });
}

// Property: the parameters are those of a provider's impl that the context passes the check at. The
//   unit parameters, those of a provider that the context does not wire, and those that an impl
//   leaves open are left out.
#[test]
fn a_check_would_pass_at_what_its_provider_serves() {
    let table = "pub struct App;\n\
                 delegate_components! { App { ShowerComponent: ShowSome } }\n\
                 check_components! { App { ShowerComponent } }";
    let serve = |params: &str| {
        format!(
            "#[cgp_impl(ShowSome)]\n\
             impl Shower<{params}> {{ fn show(&self, _value: &{params}) {{}} }}\n"
        )
    };
    check_passing("", table, "__CheckApp", &[]);
    let two = format!("{}{}", serve("u8"), serve("String"));
    check_passing(&two, table, "__CheckApp", &["String", "u8"]);
    let unwired = "#[cgp_impl(new ShowBool)]\n\
                   impl Shower<bool> { fn show(&self, _value: &bool) {} }";
    check_passing(unwired, table, "__CheckApp", &[]);
    let open = "#[cgp_impl(ShowSome)]\n\
                impl<T> Shower<Vec<T>> { fn show(&self, _value: &Vec<T>) {} }";
    check_passing(open, table, "__CheckApp", &[]);
    let any_lifetime = "#[cgp_impl(ShowSome)]\n\
                        impl<'a> Shower<&'a u8> { fn show(&self, _value: &&'a u8) {} }";
    check_passing(any_lifetime, table, "__CheckApp", &[]);
    let one_lifetime = serve("&'static u8");
    check_passing(&one_lifetime, table, "__CheckApp", &["&u8"]);
}

// Property: only the impls of the check's own component and context count, each on its own.
// Concern: the check would pass at every type here, since a provider serves each. A parameter of an
//   unrelated impl would then hold too, and be offered.
// Handled: the impl has to match the component and the context first.
#[test]
fn an_impl_for_another_check_gives_no_parameter() {
    let table = "pub struct App;\n\
                 pub struct Mall;\n\
                 #[cgp_impl(new ShowAny)]\n\
                 impl<T> Shower<T> { fn show(&self, _value: &T) {} }\n\
                 delegate_components! { App { ShowerComponent: ShowAny } }\n\
                 check_components! { App { ShowerComponent } }";
    let another_component = "#[cgp_component(Pricer)]\n\
                             pub trait CanPrice<T> { fn price(&self, value: &T); }\n\
                             #[cgp_impl(new PriceBool)]\n\
                             impl Pricer<bool> { fn price(&self, _value: &bool) {} }";
    check_passing(another_component, table, "__CheckApp", &[]);
    let another_context = "#[cgp_impl(new ShowBool)]\n\
                           impl Shower<bool> for Mall { fn show(&self, _value: &bool) {} }";
    check_passing(another_context, table, "__CheckApp", &[]);
    let own_context = another_context.replace("Mall", "App");
    check_passing(&own_context, table, "__CheckApp", &["bool"]);
    let twice = format!(
        "{own_context}\n{}",
        own_context.replace("ShowBool", "ShowFlag")
    );
    check_passing(&twice, table, "__CheckApp", &["bool", "bool"]);
}

// Property: a provider for every parameter gives the one that the key of the entry holds.
// Concern: the component's macro writes two more such providers, `UseContext` and `RedirectLookup`,
//   so one parameter comes back three times.
// Handled: the decision offers each parameter once.
#[test]
fn a_key_settles_the_parameters_that_it_holds() {
    // The impl for `()` lets the check pass here. A program that writes none gets the error.
    let items = "#[cgp_component { name: KeyedComponent<I>, provider: Keyed }]\n\
                 pub trait CanKey<I> { fn key(&self, value: &I); }\n\
                 #[cgp_impl(new KeyAny: KeyedComponent<I>)]\n\
                 impl<I> Keyed<I> { fn key(&self, _value: &I) {} }\n\
                 impl<Context> cgp::core::component::IsProviderFor<KeyedComponent<u8>, Context, ()>\n\
                 for KeyAny {}\n\
                 pub struct App;\n\
                 delegate_components! { App { <I> KeyedComponent<I>: KeyAny } }";
    let table = "check_components! { App { KeyedComponent<u8> } }";
    check_passing(items, table, "__CheckApp", &["u8"; 3]);
}

// Property: the bounds that the check declares count.
#[test]
fn a_check_relies_on_the_bounds_that_it_declares() {
    let items = "pub struct App<T>(pub T);\n\
                 #[cgp_impl(ShowSome)]\n\
                 impl<T: Clone> Shower<u8> for App<T> { fn show(&self, _value: &u8) {} }\n\
                 delegate_components! { <T> App<T> { ShowerComponent: ShowSome } }";
    for (bounds, expected) in [("T: Clone", &["u8"][..]), ("T", &[])] {
        let table = format!("check_components! {{ <{bounds}> App<T> {{ ShowerComponent }} }}");
        check_passing(items, &table, "__CheckApp", expected);
    }
}

// Property: a definition is a check macro's when the macro spans it on its own code, also when the
//   program calls the macro by its path. The struct of a nested table is on the name that the
//   program writes, so it is the program's. The macro is known by the name in its call, so an
//   import under another name hides it, and a macro of the program with the name counts.
#[test]
fn a_check_macro_is_known_by_its_own_code() {
    let items = format!(
        "{SHOWER}\
         pub struct App;\n\
         pub struct Mall;\n\
         pub struct Shop;\n\
         delegate_components! {{ Shop {{ ShowerComponent: ShowSome }} }}\n\
         delegate_components! {{ Mall {{ ShowerComponent: ShowSome }} }}\n\
         delegate_and_check_components! {{ App {{ ShowerComponent: ShowSome }} }}\n\
         cgp::prelude::check_components! {{ Shop {{ ShowerComponent }} }}\n\
         use cgp::prelude::check_components as confirm;\n\
         confirm! {{ Mall {{ ShowerComponent }} }}\n\
         pub mod own {{\n\
             macro_rules! check_components {{ () => {{ pub trait ByOwnMacro {{}} }} }}\n\
             check_components! {{}}\n\
         }}"
    );
    with_subject(&items, "Subject = App", |cx, app, _| {
        let macro_of = |did| check_macro_at(cx.tcx.def_span(did));
        for (name, expected) in [
            ("__CanUseApp", Some(CheckForm::DelegateAndCheckComponents)),
            ("__CheckShop", Some(CheckForm::CheckComponents)),
            ("__CheckMall", None),
            ("ByOwnMacro", Some(CheckForm::CheckComponents)),
            ("CanShow", None),
            ("Shower", None),
        ] {
            assert_eq!(macro_of(trait_named(cx.tcx, name)), expected, "`{name}`");
        }
        let app_did = app.ty_adt_def().expect("`App` is a struct").did();
        assert_eq!(macro_of(app_did), None, "`App`");
    });
}

/// The first impl of the trait `trait_name` in the program.
fn impl_of(cx: ReaderCx<'_>, trait_name: &str) -> DefId {
    let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, trait_name));
    let local = impls.find(|impl_did| impl_did.is_local());
    local.expect("the program has an impl of the trait")
}

// Property: the check of an impl is the one that is found at its entry. In a table that checks
//   providers, it names the provider beside the context. An impl of a trait that is no check trait
//   by its own supertraits stands for none, and neither does an ordinary impl of a provider.
// Concern: a trait whose supertrait is a check trait makes the same demand of the context.
// Handled: only the supertraits that the trait's declaration lists count.
#[test]
fn a_check_is_read_off_its_impl() {
    let items = format!(
        "use cgp::core::component::CanUseComponent;\n\
         {SHOWER}\
         #[cgp_impl(ShowSome)]\n\
         impl Shower<u8> {{ fn show(&self, _value: &u8) {{}} }}\n\
         #[cgp_component(Greeter)]\n\
         pub trait CanGreet {{ fn greet(&self); }}\n\
         #[cgp_impl(new GreetHello)]\n\
         impl Greeter {{ fn greet(&self) {{}} }}\n\
         pub struct App;\n\
         delegate_components! {{ App {{ ShowerComponent: ShowSome, GreeterComponent: GreetHello }} }}\n\
         check_components! {{ App {{ ShowerComponent: u8 }} }}\n\
         check_components! {{\n\
             #[check_trait(CheckSome)]\n\
             #[check_providers(ShowSome)]\n\
             App {{ ShowerComponent: u8 }}\n\
         }}\n\
         pub trait Bare: CanUseComponent<GreeterComponent> {{}}\n\
         impl Bare for App {{}}\n\
         pub trait Both: CanUseComponent<ShowerComponent, u8> + CanUseComponent<GreeterComponent> {{}}\n\
         impl Both for App {{}}\n\
         pub trait Above: Bare {{}}\n\
         impl Above for App {{}}"
    );
    with_subject(&items, "Subject = App", |cx, _, _| {
        let entry = impl_of(cx, "__CheckApp");
        let (span, _) = place_of(cx, "__CheckApp");
        let check = cx.check_impl_of(entry);
        assert_eq!(check, first_check_at(cx, span));
        assert_eq!(check.expect("a check").impl_did, entry);
        for (name, component, params) in [
            ("Bare", "GreeterComponent", None),
            ("Both", "ShowerComponent", Some("u8")),
        ] {
            let check = cx.check_impl_of(impl_of(cx, name)).expect("a check");
            assert_eq!(cx.print_ty_by_own_name(check.context), "App", "`{name}`");
            assert_eq!(cx.print_ty_by_own_name(check.component), component);
            let named = check.params.map(|params| cx.print_ty_by_own_name(params));
            assert_eq!(named.as_deref(), params, "`{name}`");
            assert_eq!(check.form, None, "`{name}`");
        }
        let of_provider = cx.check_impl_of(impl_of(cx, "CheckSome")).expect("a check");
        let provider = of_provider.provider.expect("the table checks a provider");
        assert_eq!(cx.print_ty_by_own_name(provider), "ShowSome");
        assert_eq!(cx.print_ty_by_own_name(of_provider.context), "App");
        assert_eq!(
            cx.print_ty_by_own_name(of_provider.component),
            "ShowerComponent"
        );
        let params = of_provider
            .params
            .map(|params| cx.print_ty_by_own_name(params));
        assert_eq!(params.as_deref(), Some("u8"));
        assert_eq!(of_provider.form, Some(CheckForm::CheckComponents));
        assert_eq!(of_provider.times, 1);
        for name in ["Shower", "Above", "DelegateComponent"] {
            assert_eq!(cx.check_impl_of(impl_of(cx, name)), None, "`{name}`");
        }
    });
}

// Property: an impl is a table's check exactly when a check macro of CGP's wrote it, whatever name
//   the program calls the macro by, and also through a macro of its own. The form is that macro's.
// Concern: a program can write a check trait and its impl, implement the check trait of a table, or
//   name a macro of its own `check_components!`.
// Handled: the macro is known by its definition.
#[test]
fn a_check_of_a_table_is_known_by_its_macro() {
    let items = format!(
        "use cgp::prelude::{{\n\
             check_components as confirm, delegate_and_check_components as wire_and_confirm,\n\
         }};\n\
         {SHOWER}\
         pub struct App;\n\
         pub struct Mall;\n\
         pub struct Shop;\n\
         pub struct Stall;\n\
         pub struct Kiosk;\n\
         delegate_and_check_components! {{ App {{ ShowerComponent: ShowSome }} }}\n\
         check_components! {{ App {{ ShowerComponent }} }}\n\
         wire_and_confirm! {{ Mall {{ ShowerComponent: ShowSome }} }}\n\
         confirm! {{ Mall {{ ShowerComponent }} }}\n\
         macro_rules! check_all {{ ($($context:ident)*) => {{ $(\n\
             delegate_components! {{ $context {{ ShowerComponent: ShowSome }} }}\n\
             check_components! {{ $context {{ ShowerComponent }} }}\n\
         )* }} }}\n\
         check_all! {{ Shop }}\n\
         delegate_components! {{ Stall {{ ShowerComponent: ShowSome }} }}\n\
         delegate_components! {{ Kiosk {{ ShowerComponent: ShowSome }} }}\n\
         pub trait ByHand: cgp::core::component::CanUseComponent<ShowerComponent> {{}}\n\
         impl ByHand for Stall {{}}\n\
         impl __CheckApp<ShowerComponent, ()> for Stall {{}}\n\
         pub mod own {{\n\
             pub trait ByOwnMacro: cgp::core::component::CanUseComponent<super::ShowerComponent> {{}}\n\
             macro_rules! check_components {{ ($context:ty) => {{ impl ByOwnMacro for $context {{}} }} }}\n\
             check_components! {{ super::Kiosk }}\n\
         }}"
    );
    with_subject(&items, "Subject = App", |cx, _, _| {
        let checked = Some(CheckForm::CheckComponents);
        let wired = Some(CheckForm::DelegateAndCheckComponents);
        for (check_trait, context, expected) in [
            ("__CanUseApp", "App", wired.clone()),
            ("__CheckApp", "App", checked.clone()),
            ("__CanUseMall", "Mall", wired),
            ("__CheckMall", "Mall", checked.clone()),
            ("__CheckShop", "Shop", checked),
            ("__CheckApp", "Stall", None),
            ("ByHand", "Stall", None),
            ("ByOwnMacro", "Kiosk", None),
        ] {
            let mut checks = cx
                .tcx
                .all_impls(trait_named(cx.tcx, check_trait))
                .filter_map(|impl_did| cx.check_impl_of(impl_did));
            let check = checks
                .find(|check| cx.print_ty_by_own_name(check.context) == context)
                .expect("the trait has a check of the context");
            assert_eq!(check.form, expected, "`{check_trait}` for `{context}`");
        }
    });
}

/// The context and the component of each check that is found at the place of the first impl of the
/// trait `check_trait` whose check has `params`.
fn found_beside(
    cx: ReaderCx<'_>,
    check_trait: &str,
    params: Option<&str>,
) -> Vec<(String, String)> {
    let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, check_trait));
    let beside = impls.find(|&impl_did| {
        let check = cx.check_impl_of(impl_did).expect("a check");
        let named = check.params.map(|params| cx.print_ty_by_own_name(params));
        named.as_deref() == params
    });
    let span = impl_self_ty_span(cx.tcx, beside.expect("the check")).expect("the impl is local");
    let found = cx.check_impls_at(span).into_iter();
    found
        .map(|check| {
            let context = cx.print_ty_by_own_name(check.context);
            (context, cx.print_ty_by_own_name(check.component))
        })
        .collect()
}

// Property: every check at one place is found, in the order that the source writes them, whether
//   they are of one check trait or of several.
// Concern: a decision can read the first check alone, so another order would name another entry.
// Handled: the traits and their impls are searched in the order of the source.
#[test]
fn the_checks_at_a_place_are_found_in_the_order_of_the_source() {
    let serve = "#[cgp_component(Reader)]\n\
                 pub trait CanRead<T> { fn read(&self, value: &T); }\n\
                 #[cgp_impl(new ServeAll)]\n\
                 impl<T> Shower<T> { fn show(&self, _value: &T) {} }\n\
                 #[cgp_impl(ServeAll)]\n\
                 impl<T> Reader<T> { fn read(&self, _value: &T) {} }\n\
                 pub struct Shop;\n\
                 pub struct Mall;\n";
    // A list with more parameters than keys puts the checks on the parameters, and another one puts
    // them on the keys.
    for [first, second] in [
        ["ShowerComponent", "ReaderComponent"],
        ["ReaderComponent", "ShowerComponent"],
    ] {
        for (params, expected) in [
            ("u8, String", [first, first]),
            ("u8, String, bool", [first, second]),
        ] {
            let items = format!(
                "{SHOWER}{serve}\
                 delegate_components! {{ Shop {{ [{first}, {second}]: ServeAll }} }}\n\
                 check_components! {{ Shop {{ [{first}, {second}]: [{params}] }} }}"
            );
            with_subject(&items, "Subject = Shop", |cx, _, _| {
                for param in ["u8", "String"] {
                    let found = found_beside(cx, "__CheckShop", Some(param));
                    let components: Vec<&str> = found.iter().map(|(_, key)| &**key).collect();
                    assert_eq!(components, expected, "`[{first}, {second}]: [{params}]`");
                }
            });
        }
    }
    for order in ["Shop Mall", "Mall Shop"] {
        let items = format!(
            "{SHOWER}{serve}macro_rules! wire_and_check {{ ($($context:ident)*) => {{ $(\n\
                 delegate_components! {{ $context {{ ShowerComponent: ShowSome }} }}\n\
                 check_components! {{ $context {{ ShowerComponent }} }}\n\
             )* }} }}\n\
             wire_and_check! {{ {order} }}"
        );
        with_subject(&items, "Subject = Shop", |cx, _, _| {
            for check_trait in ["__CheckShop", "__CheckMall"] {
                let found = found_beside(cx, check_trait, None);
                let contexts: Vec<&str> = found.iter().map(|(context, _)| &**context).collect();
                assert_eq!(contexts.join(" "), order, "`{order}`: `{check_trait}`");
            }
        });
    }
}

// Property: the count of a check is that of the entries for its types that check macros of CGP's
//   wrote, for a context with a type parameter or a lifetime too.
// Concern: an entry can conflict with an impl that is no repeat of it, such as one for overlapping
//   types, or one of the check trait that the program writes by hand.
// Handled: only an equal impl counts, and only one of a check macro.
#[test]
fn a_check_counts_the_entries_for_its_types() {
    let by_hand = "check_components! {\n\
                       #[check_trait(CheckApp)]\n\
                       App { ShowerComponent: u8, ShowerComponent: u8 }\n\
                   }\n\
                   impl CheckApp<ShowerComponent, u8> for App {}";
    for (table, check_trait, params, expected) in [
        (
            "check_components! { App { ShowerComponent } }",
            "__CheckApp",
            None,
            1,
        ),
        (
            "check_components! { App { ShowerComponent, ShowerComponent } }",
            "__CheckApp",
            None,
            2,
        ),
        (
            "check_components! { App { ShowerComponent: [u8, u16, u8], ShowerComponent: u8 } }",
            "__CheckApp",
            Some("u8"),
            3,
        ),
        (
            "check_components! { App { ShowerComponent: [u8, u16, u8], ShowerComponent: u8 } }",
            "__CheckApp",
            Some("u16"),
            1,
        ),
        (
            "check_components! { <T> Shop<T> { ShowerComponent: T, ShowerComponent: u8 } }",
            "__CheckShop",
            Some("u8"),
            1,
        ),
        (
            "check_components! { <T> Shop<T> { ShowerComponent: T, ShowerComponent: T } }",
            "__CheckShop",
            Some("T"),
            2,
        ),
        (
            "check_components! { <'a> View<'a> { ShowerComponent, ShowerComponent } }",
            "__CheckView",
            None,
            2,
        ),
        (by_hand, "CheckApp", Some("u8"), 2),
    ] {
        let source = format!(
            "use cgp::prelude::*;\n\
             {SHOWER}\
             pub struct App;\n\
             pub struct Shop<T>(pub T);\n\
             pub struct View<'a>(pub &'a str);\n\
             {table}"
        );
        // Two impls for the same types do not type-check, so the program is read before that.
        with_resolved_tcx(&source, |tcx| {
            let cx = ReaderCx { tcx };
            let mut counts = Vec::new();
            for impl_did in tcx.all_impls(trait_named(tcx, check_trait)) {
                let check = cx.check_impl_of(impl_did).expect("a check");
                let named = check.params.map(|params| cx.print_ty_by_own_name(params));
                if named.as_deref() == params {
                    counts.push(check.times);
                }
            }
            assert!(!counts.is_empty(), "`{table}` has no check at {params:?}");
            assert!(
                counts.iter().all(|&count| count == expected),
                "`{table}`: {counts:?}"
            );
        });
    }
}

// Property: an entry is wired twice when another entry has a key and a context that some types make
//   equal to its own, in whatever table, and also where the check names the narrower one. An entry
//   for every key does not count, and neither does one for another key or another context.
// Reaches: `with_resolved_tcx` runs the check on programs whose wiring the compiler rejects.
#[test]
fn an_entry_is_wired_twice_by_entries_that_overlap() {
    let program = format!(
        "use cgp::prelude::*;\n{SHOWER}\
         #[cgp_component {{ name: KeyedComponent<I>, provider: Keyed }}]\n\
         pub trait CanKey<I> {{ fn key(&self, value: &I); }}\n\
         #[cgp_impl(new KeyAny: KeyedComponent<I>)]\n\
         impl<I> Keyed<I> {{ fn key(&self, _value: &I) {{}} }}\n\
         pub type Alias = ShowerComponent;\n\
         pub struct App;\n\
         pub struct Shop<T>(pub T);\n"
    );
    for (tables, check_trait, expected) in [
        (
            "delegate_and_check_components! { App { ShowerComponent: ShowSome } }",
            "__CanUseApp",
            false,
        ),
        (
            "delegate_and_check_components! { App { #[check_params((), ())] ShowerComponent: ShowSome } }",
            "__CanUseApp",
            false,
        ),
        (
            "delegate_and_check_components! { App { ShowerComponent: ShowSome, ShowerComponent: ShowSome } }",
            "__CanUseApp",
            true,
        ),
        (
            "delegate_and_check_components! { App { ShowerComponent: ShowSome } }\n\
             delegate_components! { App { Alias: ShowSome } }",
            "__CanUseApp",
            true,
        ),
        (
            "delegate_and_check_components! { App { #[check_params(u8)] KeyedComponent<u8>: KeyAny } }\n\
             delegate_components! { App { <I> KeyedComponent<I>: KeyAny } }",
            "__CanUseApp",
            true,
        ),
        (
            "delegate_and_check_components! { App { #[check_params(I)] <I> KeyedComponent<I>: KeyAny } }\n\
             delegate_components! { App { KeyedComponent<u8>: KeyAny } }",
            "__CanUseApp",
            true,
        ),
        (
            "delegate_and_check_components! { App { #[check_params(u8)] KeyedComponent<u8>: KeyAny } }\n\
             delegate_components! { App { KeyedComponent<u16>: KeyAny } }",
            "__CanUseApp",
            false,
        ),
        (
            "delegate_and_check_components! { <T> Shop<T> { ShowerComponent: ShowSome } }\n\
             delegate_components! { Shop<u8> { ShowerComponent: ShowSome } }",
            "__CanUseShop",
            true,
        ),
        (
            "delegate_and_check_components! { Shop<u8> { ShowerComponent: ShowSome } }\n\
             delegate_components! { Shop<u16> { ShowerComponent: ShowSome } }\n\
             delegate_components! { App { ShowerComponent: ShowSome } }",
            "__CanUseShop",
            false,
        ),
        (
            "delegate_and_check_components! { App { ShowerComponent: ShowSome } }\n\
             impl<Key: Copy> cgp::core::component::DelegateComponent<Key> for App {\n\
                 type Delegate = ShowSome;\n\
             }",
            "__CanUseApp",
            false,
        ),
    ] {
        with_resolved_tcx(&format!("{program}{tables}"), |tcx| {
            let cx = ReaderCx { tcx };
            let check = impl_of(cx, check_trait);
            assert_eq!(cx.is_wired_twice(check), expected, "`{tables}`");
        });
    }
}
