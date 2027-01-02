//! The questions on the parameters of an entry, answered by the compiler's context.
//!
//! The harness compiles each source, so every parameter here is bound. The tests ask about the
//! parameters of impls that the compiler accepts.

use cargo_cgp_entry_generics::{
    CanDescribeNamespaceByOwnName as _, CanListImplParams as _, CanListNamedParams as _,
    CanListParamBounds as _, CanListParamImpls as _, CanReadEntryTrait as _,
    CanReadStatementType as _, CanReplaceParam as _, EntryTrait, ParamKind,
};
use cargo_cgp_facts::{CanListWiringEntries as _, CanPrintTyByOwnName as _, CanReadDelegate as _};
use cargo_cgp_rustc_handle::byte_range;
use rustc_middle::ty::Ty;
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::rustc_entry_generics::support::{ReaderCx, trait_named, with_subject};

/// A component with a parameter, a generic provider, and a context with a generic entry.
const SHOP: &str = "use core::marker::PhantomData;\n\
                    #[cgp_component(Shower)]\n\
                    pub trait CanShow<Item> { fn show(&self, item: Item); }\n\
                    pub struct Wrap<T>(pub T);\n\
                    pub struct Pad<const N: usize>;\n\
                    pub struct Any<T>(pub PhantomData<T>);\n\
                    pub struct App;\n";

/// The impl behind the one entry of `table`.
fn only_entry<'tcx>(cx: ReaderCx<'tcx>, table: Ty<'tcx>) -> DefId {
    let entries = cx.wiring_entries(table);
    let [entry] = &entries[..] else {
        panic!("`{table}` has one entry");
    };
    entry.impl_did
}

/// The place of the parameter `name` of the impl `impl_did`.
fn place_of(cx: ReaderCx<'_>, impl_did: DefId, name: &str) -> Span {
    let mut params = cx.tcx.generics_of(impl_did).own_params.iter();
    let param = params.find(|param| param.name.as_str() == name);
    cx.tcx.def_span(param.expect("the parameter").def_id)
}

// Property: at the place of an entry's parameter are the impls that the entry gives, each with its
//   trait, its types, the parameters of its header, and the parameter itself.
#[test]
fn a_parameter_of_an_entry_gives_each_of_its_impls() {
    let items =
        format!("{SHOP}delegate_components! {{ App {{ <T> Wrap<T>: Any<T>, String: Any<u8> }} }}");
    with_subject(&items, "Subject = App", |cx, app, _| {
        let entries = cx.wiring_entries(app);
        let generic = entries.iter().find(|entry| {
            let generics = cx.tcx.generics_of(entry.impl_did);
            !generics.own_params.is_empty()
        });
        let entry = generic.expect("the generic entry").impl_did;
        let place = place_of(cx, entry, "T");
        let impls = cx.impls_with_param_at(place);
        let mut traits: Vec<_> = impls
            .iter()
            .map(|found| cx.entry_trait(found.trait_did))
            .collect();
        traits.sort_by_key(|found| *found == Some(EntryTrait::Marker));
        assert_eq!(traits, [Some(EntryTrait::Table), Some(EntryTrait::Marker)]);
        for found in &impls {
            assert_eq!(found.self_ty, app);
            let key = found.first_arg.expect("the key");
            assert_eq!(cx.print_ty_by_own_name(key), "Wrap<T>");
            assert_eq!(found.param.name, "T");
            assert_eq!(found.param.kind, ParamKind::Type);
            assert_eq!(found.param.range, byte_range(place));
            assert_eq!(cx.params_named_in(key), [found.param.index]);
            assert!(found.header_params.contains(&found.param.index));
        }
        assert_eq!(cx.impls_with_param_at(cx.tcx.def_span(entry)), []);
    });
}

// Property: the parameters of an impl come in the order of their declaration, each with its kind. A
//   type names the parameters in it at any depth, each once: a type, a constant, and a lifetime,
//   also one of a reference. A lifetime that a function pointer binds, and `'static`, are none.
#[test]
fn an_impl_lists_its_parameters_with_their_kinds() {
    let items = format!(
        "{SHOP}pub struct Key<'a, T, const N: usize>(pub PhantomData<(&'a (), T)>);\n\
         delegate_components! {{ App {{ <'a, T, const N: usize> Key<'a, Vec<T>, N>:\n\
         Any<for<'x> fn(&'x u8, &'a u8, &'static u8, &'a u8)> }} }}"
    );
    with_subject(&items, "Subject = App", |cx, app, _| {
        let entry = only_entry(cx, app);
        let params = cx.impl_params(entry);
        let kinds: Vec<_> = params
            .iter()
            .map(|param| (param.name.as_str(), param.kind))
            .collect();
        assert_eq!(
            kinds,
            [
                ("'a", ParamKind::Lifetime),
                ("T", ParamKind::Type),
                ("N", ParamKind::Const),
            ]
        );
        let key = cx.wiring_entries(app)[0].key;
        assert_eq!(
            cx.params_named_in(key),
            [params[0].index, params[1].index, params[2].index]
        );
        let delegate = cx.delegate_of(entry).expect("the value");
        assert_eq!(cx.params_named_in(delegate), [params[0].index]);
    });
}

// Property: a loop's entry has the bound of its table on its variable, and a binding that settles
//   its provider variable from it.
#[test]
fn a_loop_binds_its_provider_by_its_variable() {
    let items = format!(
        "{SHOP}cgp_namespace! {{ new ShopNs {{ String: Any<u8> }} }}\n\
         delegate_components! {{ App {{ for <T, Provider> in ShopNs {{ Wrap<T>: Provider }} }} }}"
    );
    with_subject(&items, "Subject = App", |cx, app, _| {
        let entry = only_entry(cx, app);
        let params = cx.impl_params(entry);
        let index_of = |name: &str| {
            let found = params.iter().find(|param| param.name == name);
            found.expect("a variable of the loop").index
        };
        let namespace = trait_named(cx.tcx, "ShopNs");
        let bounds = cx.param_bounds(entry);
        let of_table: Vec<_> = bounds
            .iter()
            .filter(|bound| bound.trait_did == namespace)
            .map(|bound| (bound.name.as_str(), bound.param))
            .collect();
        assert_eq!(of_table, [("T", index_of("T"))]);
        let bindings = cx.param_bindings(entry);
        let [binding] = &bindings[..] else {
            panic!("the loop has one bound on an associated type");
        };
        assert_eq!(binding.inputs, [index_of("T")]);
        assert_eq!(binding.outputs, [index_of("Provider")]);
    });
}

// Property: of the impls that several calls of one macro write, those of the call that the place
//   comes from stand first, and every impl is listed for each call.
#[test]
fn the_impls_of_the_same_macro_call_stand_first() {
    let items = format!(
        "{SHOP}pub struct Shop;\n\
         macro_rules! wire {{ ($table:ident) => {{\n\
             delegate_components! {{ $table {{ <T> Wrap<T>: Any<T> }} }}\n\
         }} }}\n\
         wire!(App);\n\
         wire!(Shop);"
    );
    for table in ["App", "Shop"] {
        with_subject(&items, &format!("Subject = {table}"), |cx, table, _| {
            let impls = cx.impls_with_param_at(place_of(cx, only_entry(cx, table), "T"));
            let of_table: Vec<_> = impls.iter().map(|found| found.self_ty == table).collect();
            assert_eq!(of_table, [true, true, false, false], "`{table}`");
        });
    }
}

// Property: a bound on an associated type is listed exactly when it is not on the impl's own trait
//   reference: one for the same key and another table counts, and so does one for another key of
//   the same table.
#[test]
fn a_bound_on_the_impl_itself_binds_nothing() {
    for (bound, counts) in [
        ("Shop<T>: DelegateComponent<Wrap<T>, Delegate = T>", false),
        ("Self: DelegateComponent<Wrap<T>, Delegate = T>", false),
        ("Shop<T>: DelegateComponent<Wrap<u8>, Delegate = T>", true),
        ("Shop<u8>: DelegateComponent<Wrap<T>, Delegate = T>", true),
    ] {
        let items = format!(
            "use cgp::core::component::DelegateComponent;\n\
             {SHOP}pub struct Shop<T>(pub T);\n\
             impl<T> DelegateComponent<Wrap<T>> for Shop<T> where {bound} {{ type Delegate = T; }}"
        );
        with_subject(&items, "Subject = Shop<u16>", |cx, shop, _| {
            let bindings = cx.param_bindings(only_entry(cx, shop));
            assert_eq!(bindings.len(), usize::from(counts), "{bound}");
        });
    }
}

// Property: a bound on another type than a parameter is left out.
#[test]
fn a_bound_on_a_type_that_holds_a_parameter_is_left_out() {
    let items = format!(
        "{SHOP}impl<T> DelegateComponent<Wrap<T>> for App where Vec<T>: Clone, T: Copy {{\n\
         type Delegate = Any<T>;\n\
         }}"
    );
    let items = format!("use cgp::core::component::DelegateComponent;\n{items}");
    with_subject(&items, "Subject = App", |cx, app, _| {
        let bounds = cx.param_bounds(only_entry(cx, app));
        let names: Vec<_> = bounds
            .iter()
            .map(|bound| cx.tcx.item_name(bound.trait_did).to_string())
            .collect();
        assert!(names.contains(&"Copy".to_owned()), "{names:?}");
        assert!(!names.contains(&"Clone".to_owned()), "{names:?}");
    });
}

// Property: a type takes the place of the one parameter, at any depth, and the others stay.
#[test]
fn a_type_takes_the_place_of_one_parameter() {
    let items = format!(
        "{SHOP}delegate_components! {{ App {{\n\
         <T, U> Any<(T, U)>: Any<(Vec<T>, U)>,\n\
         }} }}"
    );
    with_subject(&items, "Subject = App", |cx, app, _| {
        let entry = only_entry(cx, app);
        let delegate = cx.delegate_of(entry).expect("the value");
        let index = cx.impl_params(entry)[0].index;
        let replaced = cx.replace_param(delegate, entry, index, app);
        assert_eq!(cx.print_ty_by_own_name(replaced), "Any<(Vec<App>, U)>");
    });
}

// Property: only CGP's own traits are those of an entry, and not a trait of the program with the
//   name of one.
#[test]
fn a_trait_of_the_name_alone_is_no_entry_trait() {
    let items = "pub mod own { pub trait DelegateComponent {} pub trait IsProviderFor {} }\n\
                 #[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }";
    with_subject(items, "Subject = u8", |cx, _, _| {
        for (name, expected) in [
            ("DelegateComponent", EntryTrait::Table),
            ("IsProviderFor", EntryTrait::Marker),
        ] {
            let traits = cx.tcx.all_traits_including_private();
            let named: Vec<_> = traits
                .filter(|&did| cx.tcx.item_name(did).as_str() == name)
                .collect();
            assert_eq!(named.len(), 2, "CGP's `{name}` and the program's");
            for did in named {
                let found = cx.entry_trait(did);
                assert_eq!(found, (!did.is_local()).then_some(expected), "`{name}`");
            }
        }
        assert_eq!(cx.entry_trait(trait_named(cx.tcx, "Greeter")), None);
    });
}

// Property: a namespace reads by its trait and the arguments before the table, with each type by
//   its own name, although this compilation shortens no path.
#[test]
fn a_namespace_reads_by_the_own_names_of_its_types() {
    let items = format!(
        "use cgp::core::component::DefaultImpls1;\n\
         {SHOP}cgp_namespace! {{ new ShopNs {{ String: Any<u8> }} }}\n\
         #[cgp_impl(new ShowText)]\n\
         #[default_impl(String in DefaultImpls1<ShowerComponent>)]\n\
         impl Shower<String> {{ fn show(&self, _item: String) {{}} }}"
    );
    with_subject(&items, "Subject = App", |cx, _, _| {
        for (name, expected) in [
            ("ShopNs", "ShopNs"),
            ("DefaultImpls1", "DefaultImpls1<ShowerComponent>"),
        ] {
            let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, name));
            let own = impls.find(|did| did.is_local()).expect("the entry");
            assert_eq!(cx.describe_namespace_by_own_name(own), expected);
        }
    });
}

// Property: the entries of one loop share the place of its variables, and their impls stand there
//   in the order of the entries.
// Concern: a decision reports the first of them that has the mistake.
// Handled: the impls are listed as the crate's items are.
#[test]
fn the_entries_of_a_loop_stand_in_written_order() {
    for keys in [["Wrap<T>", "Any<T>"], ["Any<T>", "Wrap<T>"]] {
        let [first, second] = keys;
        let items = format!(
            "{SHOP}cgp_namespace! {{ new ShopNs {{ String: Any<u8> }} }}\n\
             delegate_components! {{ App {{\n\
                 for <T, Provider> in ShopNs {{ {first}: Provider, {second}: Provider }}\n\
             }} }}"
        );
        with_subject(&items, "Subject = App", |cx, app, _| {
            let entry = cx.wiring_entries(app)[0].impl_did;
            let impls = cx.impls_with_param_at(place_of(cx, entry, "T"));
            let of_table = impls
                .iter()
                .filter(|found| cx.entry_trait(found.trait_did) == Some(EntryTrait::Table));
            let found: Vec<_> = of_table
                .map(|found| cx.print_ty_by_own_name(found.first_arg.expect("the key")))
                .collect();
            assert_eq!(found, keys);
        });
    }
}

// Property: a `type` statement gives the type that it binds, with the parameters of its table. An
//   entry with `UseType` or with another provider gives none.
#[test]
fn a_statement_gives_the_type_that_it_binds() {
    let types = "#[cgp_type] pub trait HasUnitType { type Unit; }
        pub struct Shop<T>(pub T);";
    for (entry, expected) in [
        ("type unit_type_provider::Unit = Vec<T>;", Some("Vec<T>")),
        (
            "type unit_type_provider::Unit = UseType<u8>;",
            Some("UseType<u8>"),
        ),
        ("UnitTypeProviderComponent: UseType<Vec<T>>", None),
        ("UnitTypeProviderComponent: App", None),
    ] {
        let wiring = format!("delegate_components! {{ <T> Shop<T> {{ {entry} }} }}");
        let items = format!("{SHOP}{types}{wiring}");
        with_subject(&items, "Subject = Shop<u8>", |cx, shop, _| {
            let bound = cx.statement_type(only_entry(cx, shop));
            let bound = bound.map(|ty| cx.print_ty_by_own_name(ty));
            assert_eq!(bound.as_deref(), expected, "`{entry}`");
        });
    }
}
