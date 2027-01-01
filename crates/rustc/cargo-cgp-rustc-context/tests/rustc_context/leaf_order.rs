//! The order of the leaf classifier's cases: the obligations that two of them would each take, over
//! programs that the compiler collected. The tests of each cause hold the other neighbours.

use cargo_cgp_leaf::Leaf;

use crate::rustc_context::causes::{Unmet, cause_of};

/// `ShowText` has an impl of its own for two values on `App`, and `Table` an entry and no impl.
/// `Shape` is an enum that is dispatched for `HasUnit`, and so is its payload `Inner`. `Failure` is
/// an error, and `Raise` a raiser.
const SHOP: &str = "use cgp::core::base::types::IsUnimplemented;\n\
                    use cgp::core::component::DelegateComponent;\n\
                    use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent};\n\
                    use cgp::core::base::traits::ErrorImplKind;\n\
                    #[cgp_component(Shower)]\n\
                    pub trait CanShow<A, B> { fn show(&self, a: A, b: B); }\n\
                    pub struct App;\n\
                    #[cgp_impl(new ShowText)]\n\
                    impl Shower<String, String> for App { fn show(&self, _a: String, _b: String) {} }\n\
                    delegate_components! { new Table { ShowerComponent: ShowText } }\n\
                    cgp_namespace! { new ShopNs { ShowerComponent => @app.show } }\n\
                    #[cgp_auto_dispatch]\n\
                    pub trait HasUnit { type Unit; fn unit(&self) -> Self::Unit; }\n\
                    pub struct Dot;\n\
                    impl HasUnit for Dot { type Unit = u32; fn unit(&self) -> u32 { 1 } }\n\
                    #[derive(CgpData)]\n\
                    pub enum Inner { Only(Dot) }\n\
                    #[derive(CgpData)]\n\
                    pub enum Shape { Inner(Inner) }\n\
                    #[derive(Debug)]\n\
                    pub struct Failure;\n\
                    impl core::fmt::Display for Failure {\n\
                        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { f.write_str(\"\") }\n\
                    }\n\
                    impl core::error::Error for Failure {}\n\
                    #[cgp_impl(new Raise)]\n\
                    #[use_type(HasErrorType.{Error = String})]\n\
                    impl<Source: ErrorImplKind<Kind = IsUnimplemented>> ErrorRaiser<Source> {\n\
                        fn raise_error(_source: Source) -> String { String::new() }\n\
                    }";

/// Check that the obligation `unmet` has a cause that `other` takes, and that its associated type
/// `assoc` is the cause instead where that one alone is another than `required`.
fn check_mismatch(unmet: Unmet<'_>, assoc: &str, required: &str, other: fn(&Leaf) -> bool) {
    let found = cause_of(SHOP, unmet);
    let is_other = found.as_ref().is_some_and(other);
    assert!(is_other, "{:?} is unmet: {found:?}", unmet.bound);
    let found = cause_of(SHOP, unmet.giving(assoc, required));
    let is_assoc = matches!(&found, Some(Leaf::AssocTypeMismatch(cause)) if cause.assoc == assoc);
    assert!(is_assoc, "{:?} is met: {found:?}", unmet.bound);
}

// Concern: the trait of a lookup in a wiring table has the form of a namespace, so a lookup that is
//   no cause could be reported as an entry that the provider lacks.
// Handled: a dead-end ends the search for a cause. Two arguments of the provider's trait are others
//   than its impl takes, so neither explains the failure.
#[test]
fn a_lookup_that_is_a_dead_end_has_no_cause() {
    let lookup = Unmet::bound("DelegateComponent", "ShowText, ShowerComponent");
    let unmet = lookup.below("Shower", "ShowText, App, u8, u8");
    assert_eq!(cause_of(SHOP, unmet), None);
}

// Property: a lookup on a provider with an impl of its own is about that impl exactly when it is
//   for the component of the obligation above it, whatever arguments the component's key and the
//   provider take. A lookup for any other key is an entry that the provider's own table lacks.
#[test]
fn only_a_look_up_of_the_component_is_about_the_impl() {
    let shop = "#[cgp_component { name: BookReaderComponent<Value>, provider: BookReader }]\n\
                pub trait CanReadBook<Value> { fn read(&self, value: Value); }\n\
                pub struct SpareComponent;\n\
                pub struct App;\n\
                pub struct ReadFrom<'a>(pub &'a str);\n\
                #[cgp_impl(ReadFrom<'a>: BookReaderComponent<String>)]\n\
                impl<'a> BookReader<String> for App { fn read(&self, _value: String) {} }";
    let cause = |key: &str| {
        let types = format!("ReadFrom<'static>, {key}");
        let lookup = Unmet::bound("DelegateComponent", &types);
        cause_of(
            shop,
            lookup.below("BookReader", "ReadFrom<'static>, App, u8"),
        )
    };
    let of_component = cause("BookReaderComponent<u8>");
    let is_about_the_impl = matches!(of_component, Some(Leaf::ProviderForOtherArguments(_)));
    assert!(is_about_the_impl, "{of_component:?}");
    for key in ["SpareComponent", "Path!(@app.SpareComponent)", "u8"] {
        let found = cause(key);
        let is_missing = matches!(
            &found,
            Some(Leaf::MissingDispatchEntry(cause)) if cause.table == "ReadFrom<'_>"
        );
        assert!(is_missing, "`{key}`: {found:?}");
    }
}

// Property: an entry that is there with another provider than required is a mismatch, and no
//   missing entry.
#[test]
fn an_entry_of_another_provider_is_no_missing_entry() {
    let entry = Unmet {
        context: "Table",
        ..Unmet::bound("DelegateComponent", "Table, ShowerComponent")
    };
    let is_missing = |leaf: &Leaf| matches!(leaf, Leaf::MissingWiring(_));
    check_mismatch(entry, "Delegate", "u8", is_missing);
}

// Property: an entry in the table of a provider with an impl of its own is a mismatch too, though a
//   lookup of it that failed would be a dead-end.
#[test]
fn an_entry_in_the_table_of_a_provider_is_a_mismatch() {
    let entry = Unmet::bound("DelegateComponent", "ShowText, ShowerComponent")
        .below("Shower", "ShowText, App, String, String");
    let found = cause_of(SHOP, entry.giving("Delegate", "u8"));
    let is_mismatch =
        matches!(&found, Some(Leaf::AssocTypeMismatch(cause)) if cause.assoc == "Delegate");
    assert!(is_mismatch, "{found:?}");
}

// Property: a key that a namespace gives another provider than required is a mismatch, and no
//   missing entry.
#[test]
fn a_key_of_a_namespace_with_another_provider_is_a_mismatch() {
    let of_table = Unmet::bound("ShopNs", "ShowerComponent, Table");
    let key = of_table.below("DelegateComponent", "Table, ShowerComponent");
    let is_missing = |leaf: &Leaf| matches!(leaf, Leaf::MissingDispatchEntry(_));
    check_mismatch(key, "Delegate", "u8", is_missing);
}

// Property: a type that a loop does not take in is an entry that the table of the loop lacks, for
//   the key of the table's lookup. The same bound below a provider's trait is the program's own.
#[test]
fn only_a_type_below_the_lookup_of_a_table_is_a_missing_entry() {
    let shop = format!("{SHOP}\npub use cgp::core::component::DefaultImpls1;");
    let of_type = Unmet::bound("DefaultImpls1", "u8, ShowerComponent, Table");
    let key = "Path!(@ShowerComponent.u8)";
    let looped = cause_of(
        &shop,
        of_type.below("DelegateComponent", &format!("Table, {key}")),
    );
    let is_missing = matches!(
        &looped,
        Some(Leaf::MissingDispatchEntry(cause)) if cause.table == "Table"
    );
    assert!(is_missing, "{looped:?}");
    let written = cause_of(&shop, of_type.below("Shower", "Table, App, u8, u8"));
    assert!(matches!(written, Some(Leaf::Bound(_))), "{written:?}");
}

// Concern: a payload that is a dispatched enum itself has no impl of its own, since the macro
//   writes one for every enum. A mismatch on it could be reported as a payload without the trait.
// Handled: the mismatch comes first, so the payload counts as one that has the trait.
#[test]
fn a_mismatch_on_a_payload_is_no_missing_trait() {
    let step = "Enum! { Inner(Inner) }, Dot, u32";
    let bound = Unmet {
        context: "Shape",
        ..Unmet::bound("HasUnit", "Inner").below("__CgpDispatchWalk__HasUnit__unit", step)
    };
    let is_payload = |leaf: &Leaf| matches!(leaf, Leaf::PayloadWithoutTrait(_));
    check_mismatch(bound, "Unit", "u8", is_payload);
}

// Property: a source error of another kind than its raiser takes is a mismatch, and no source
//   without a kind.
#[test]
fn a_source_of_another_kind_is_a_mismatch() {
    let kind = Unmet::bound("ErrorImplKind", "Failure").below("ErrorRaiser", "Raise, App, Failure");
    let is_source = |leaf: &Leaf| matches!(leaf, Leaf::SourceWithoutErrorKind(_));
    check_mismatch(kind, "Kind", "IsUnimplemented", is_source);
}

// Property: a field of another type than required is a mismatch of a field where its tag names one,
//   and else one of the `Value` of `HasField`, whose tag the cause names. A field that is not there
//   at all is a missing field under the first tag, and an ordinary bound under the second.
#[test]
fn a_field_of_another_type_is_a_mismatch_under_any_tag() {
    let shop = "use cgp::core::field::traits::HasField;\n\
                pub struct Volume;\n\
                pub struct Weight;\n\
                #[derive(HasField)]\n\
                pub struct App { pub size: u8 }\n\
                impl HasField<Volume> for App {\n\
                    type Value = u32;\n\
                    fn get_field(&self, _tag: PhantomData<Volume>) -> &u32 { &1 }\n\
                }";
    let cause = |tag: &str, required: Option<&str>| {
        let types = format!("App, {tag}");
        let read = Unmet::bound("HasField", &types);
        let read = required.map_or(read, |required| read.giving("Value", required));
        cause_of(shop, read)
    };
    let own = cause("Volume", Some("u64"));
    let is_value = matches!(
        &own,
        Some(Leaf::AssocTypeMismatch(cause))
            if (&cause.trait_name[..], &cause.actual[..], &cause.expected[..])
                == ("HasField<Volume>", "u32", "u64")
    );
    assert!(is_value, "{own:?}");
    let named = cause("Symbol!(\"size\")", Some("u64"));
    assert!(
        matches!(named, Some(Leaf::FieldTypeMismatch(_))),
        "{named:?}"
    );
    let own = cause("Weight", None);
    assert!(matches!(own, Some(Leaf::Bound(_))), "{own:?}");
    let named = cause("Symbol!(\"name\")", None);
    assert!(matches!(named, Some(Leaf::Field(_))), "{named:?}");
}

// Property: a bound on the type that a context binds an abstract type to is taken as that, and not
//   as the ordinary bound that the last case would take. The same bound below another provider, and
//   one on a part of the type, are ordinary ones.
#[test]
fn a_bound_of_an_abstract_type_comes_before_an_ordinary_one() {
    let shop = "#[cgp_type]\n\
                pub trait HasScalarType { type Scalar: Copy; }\n\
                pub struct Give;\n\
                pub struct App;";
    let cause = |ty: &str, provider: &str| {
        let parent = format!("{provider}, App");
        cause_of(
            shop,
            Unmet::bound("Copy", ty).below("ScalarTypeProvider", &parent),
        )
    };
    let bound = cause("String", "UseType<String>");
    let is_abstract = matches!(
        &bound,
        Some(Leaf::AbstractTypeBound(cause)) if (&cause.name[..], &cause.ty[..]) == ("Scalar", "String")
    );
    assert!(is_abstract, "{bound:?}");
    for (ty, provider) in [("String", "Give"), ("String", "UseType<Option<String>>")] {
        let bound = cause(ty, provider);
        assert!(
            matches!(bound, Some(Leaf::Bound(_))),
            "`{provider}`: {bound:?}"
        );
    }
}

// Concern: an abstract type can require an error kind, and a type without one is a cause too. That
//   one would not say that the context binds the type.
// Handled: the abstract type comes first. The same bound below another provider is a source error.
#[test]
fn an_error_kind_of_an_abstract_type_names_the_abstract_type() {
    let shop = "use cgp::core::base::traits::ErrorImplKind;\n\
                #[cgp_type]\n\
                pub trait HasFailureType { type Failure: ErrorImplKind; }\n\
                pub struct Mute;\n\
                pub struct Give;\n\
                pub struct App;";
    let cause = |provider: &str| {
        let parent = format!("{provider}, App");
        let kind = Unmet::bound("ErrorImplKind", "Mute");
        cause_of(shop, kind.below("FailureTypeProvider", &parent))
    };
    let bound = cause("UseType<Mute>");
    assert!(
        matches!(bound, Some(Leaf::AbstractTypeBound(_))),
        "{bound:?}"
    );
    let given = cause("Give");
    assert!(
        matches!(given, Some(Leaf::SourceWithoutErrorKind(_))),
        "{given:?}"
    );
}
