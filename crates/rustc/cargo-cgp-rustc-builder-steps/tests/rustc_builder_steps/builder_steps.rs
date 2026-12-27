//! The questions on a builder step, answered by the compiler's context, and the search for the
//! steps that set a field.

use cargo_cgp_facts::{BuilderStepMarker, CanNameBuilderStepMethod as _, CanReadBuilderStep as _};
use cargo_cgp_rustc_builder_steps::builder_steps_setting;
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_builder_steps::support::{ReaderCx, trait_named, with_subject};

/// A context with a step for one field, one for the fields of a record, one that starts the build,
/// and a chain of two, and the program's own trait that builds a field.
const SHOP: &str = "use cgp::core::field::traits::BuildField;\n\
                    #[derive(CgpData)]\n\
                    pub struct App { pub config: String, pub width: u8, pub height: u8 }\n\
                    #[derive(CgpData)]\n\
                    pub struct Size { pub width: u8, pub height: u8 }\n\
                    #[cgp_fn]\n\
                    #[builder(config => build_config)]\n\
                    pub fn load_config() -> String { String::new() }\n\
                    #[cgp_fn]\n\
                    #[builder(width => build_width)]\n\
                    pub fn default_width(&self) -> u8 { 1 }\n\
                    #[cgp_fn]\n\
                    #[builder(.. => build_size)]\n\
                    pub fn default_size(&self) -> Size { Size { width: 1, height: 2 } }\n\
                    #[cgp_fn]\n\
                    #[builder(height => build_height)]\n\
                    pub fn default_height(&self) -> u8 { 2 }\n\
                    #[cgp_builder]\n\
                    #[use_builder(BuildWidth => WithWidth, BuildHeight => Built)]\n\
                    pub fn build_sides(self) -> Built { self.build_width().build_height() }\n\
                    pub trait SetWidth: BuildField<Symbol!(\"width\")> { fn set_width(self); }";

/// What the step named `trait_name` builds, as the test compares it, and the step's method.
fn step(cx: ReaderCx<'_>, trait_name: &str) -> (Option<String>, Option<String>) {
    let trait_did = trait_named(cx.tcx, trait_name);
    let marker = cx
        .builder_step_marker(trait_did)
        .map(|marker| match marker {
            BuilderStepMarker::<ReaderCx<'_>>::Field(tag) => {
                format!("field {}", cx.tcx.erase_and_anonymize_regions(tag))
            }
            BuilderStepMarker::<ReaderCx<'_>>::Record(record) => {
                with_forced_trimmed_paths!(format!("record {record}"))
            }
            BuilderStepMarker::<ReaderCx<'_>>::Composite => "composite".to_owned(),
        });
    (marker, cx.builder_step_method(trait_did))
}

// Property: a step has the marker of what it builds, and the method that `#[builder]` or
//   `#[cgp_builder]` names. A step that starts the build is one too.
#[test]
fn a_step_has_its_marker_and_its_method() {
    with_subject(SHOP, "Subject = Symbol!(\"config\")", |cx, config, _| {
        let some = |marker: &str, method: &str| (Some(marker.to_owned()), Some(method.to_owned()));
        let field = format!("field {config}");
        assert_eq!(step(cx, "BuildConfig"), some(&field, "build_config"));
        assert_eq!(step(cx, "BuildSize"), some("record Size", "build_size"));
        assert_eq!(step(cx, "BuildSides"), some("composite", "build_sides"));
    });
}

// Property: a trait that neither macro wrote is no step, one that builds a field included, and
//   neither is the trait of the function that a step runs.
#[test]
fn another_trait_is_no_step() {
    with_subject(SHOP, "Subject = u8", |cx, _, _| {
        for name in ["SetWidth", "DefaultWidth", "BuildField", "Clone"] {
            assert_eq!(step(cx, name), (None, None), "`{name}`");
        }
    });
}

/// Check the steps that set the field `field` of `target`, over the program `items`.
fn check_setting(items: &str, target: &str, field: &str, expected: &[&str]) {
    with_subject(items, &format!("Subject = {target}"), |cx, ty, _| {
        let found = builder_steps_setting(cx.tcx, ty, field);
        assert_eq!(found, expected, "`{field}` of `{target}`");
    });
}

// Property: the steps that set a field are those for the field and those for a record that holds
//   it, in the order of their definitions. A step that starts the build, a chain, and the
//   program's own trait set none.
#[test]
fn a_field_is_set_by_its_steps() {
    check_setting(SHOP, "App", "width", &["build_width", "build_size"]);
    check_setting(SHOP, "App", "height", &["build_size", "build_height"]);
    check_setting(SHOP, "App", "config", &[]);
}

// Property: a tuple's field is set by the steps for its position, and by those for a record that is
//   a tuple with it.
#[test]
fn a_field_of_a_tuple_is_set_by_its_position() {
    let items = "#[derive(CgpData)]\n\
                 pub struct Server(pub u16, pub String);\n\
                 #[derive(CgpData)]\n\
                 pub struct Port(pub u16);\n\
                 #[cgp_fn]\n\
                 #[builder(0 => build_port)]\n\
                 pub fn default_port(&self) -> u16 { 1 }\n\
                 #[cgp_fn]\n\
                 #[builder(1 => build_name)]\n\
                 pub fn default_name(&self) -> String { String::new() }\n\
                 #[cgp_fn]\n\
                 #[builder(.. => build_record)]\n\
                 pub fn default_record(&self) -> Port { Port(1) }";
    check_setting(items, "Server", "0", &["build_port", "build_record"]);
    check_setting(items, "Server", "1", &["build_name"]);
    check_setting(items, "Server", "2", &[]);
}

// Property: a field that the type does not declare has no steps, and neither has a type without
//   fields.
#[test]
fn a_field_that_is_not_declared_has_no_steps() {
    check_setting(SHOP, "Size", "config", &[]);
    check_setting(SHOP, "u8", "width", &[]);
}

/// Steps for the field `size` that give a `u8`, a `String`, and a type that each call chooses, and
/// one for the fields of a record whose `size` is a `String`.
const TYPED: &str = "#[derive(CgpData)]\n\
                     pub struct App { pub size: u8 }\n\
                     #[derive(CgpData)]\n\
                     pub struct Label { pub size: String }\n\
                     #[cgp_fn]\n\
                     #[builder(size => build_byte)]\n\
                     pub fn byte(&self) -> u8 { 1 }\n\
                     #[cgp_fn]\n\
                     #[builder(size => build_text)]\n\
                     pub fn text(&self) -> String { String::new() }\n\
                     #[cgp_fn]\n\
                     #[builder(size => build_unit)]\n\
                     pub fn default_unit<T: Default>(&self) -> T { T::default() }\n\
                     #[cgp_fn]\n\
                     #[builder(.. => build_label)]\n\
                     pub fn text_label(&self) -> Label { Label { size: String::new() } }";

// Property: a step that gives another type than the field has does not set it, and one that gives a
//   type which each call chooses does.
#[test]
fn a_step_sets_a_field_of_its_type() {
    check_setting(TYPED, "App", "size", &["build_byte", "build_unit"]);
    check_setting(
        TYPED,
        "Label",
        "size",
        &["build_text", "build_unit", "build_label"],
    );
}

// Concern: a step can give a type that holds a constant or a lifetime of its own.
// Handled: each call chooses the constant, so such a step counts where one gives the field's type.
//   A lifetime changes nothing else about a type, so a step over one counts only where the two
//   types are the same without it. A step of another plain type does not count.
#[test]
fn a_step_over_a_constant_sets_the_field_and_one_over_a_lifetime_by_its_type() {
    let items = "#[derive(CgpData)]\n\
                 pub struct App { pub row: [u8; 2], pub text: String, pub label: &'static str }\n\
                 #[cgp_fn]\n\
                 #[builder(row => build_row)]\n\
                 pub fn row<const N: usize>(&self) -> [u8; N] { [0; N] }\n\
                 #[cgp_fn]\n\
                 #[builder(row => build_three)]\n\
                 pub fn three(&self) -> [u8; 3] { [0; 3] }\n\
                 #[cgp_fn]\n\
                 #[builder(text => build_text)]\n\
                 pub fn text<'a>(&self) -> &'a str { \"\" }\n\
                 #[cgp_fn]\n\
                 #[builder(label => build_label)]\n\
                 pub fn label<'a>(&self) -> &'a str { \"\" }\n\
                 #[derive(CgpData)]\n\
                 pub struct Sheet<'a> { pub text: &'a str, pub label: &'a str }\n\
                 #[cgp_fn]\n\
                 #[builder(.. => build_sheet)]\n\
                 pub fn blank_sheet<'a>(&self) -> Sheet<'a> { Sheet { text: \"\", label: \"\" } }";
    check_setting(items, "App", "row", &["build_row"]);
    check_setting(items, "App", "text", &[]);
    check_setting(items, "App", "label", &["build_label", "build_sheet"]);
}

// Property: an associated type counts as the type that it stands for, on the step, in the field,
//   and inside another type. One of a type that borrows is no exception. An associated type of the
//   context counts as chosen by each call.
#[test]
fn an_associated_type_is_compared_by_what_it_stands_for() {
    let items = "pub trait Encoding { type Text; }\n\
                 pub struct Ascii;\n\
                 impl Encoding for Ascii { type Text = String; }\n\
                 impl<'a> Encoding for &'a str { type Text = String; }\n\
                 #[cgp_type]\n\
                 pub trait HasTextType { type Text; }\n\
                 #[derive(CgpData)]\n\
                 pub struct App {\n\
                 pub title: String, pub body: <Ascii as Encoding>::Text,\n\
                 pub notes: Vec<<Ascii as Encoding>::Text>, pub size: u8,\n\
                 }\n\
                 #[cgp_fn]\n\
                 #[builder(title => build_title)]\n\
                 pub fn title(&self) -> <Ascii as Encoding>::Text { String::new() }\n\
                 #[cgp_fn]\n\
                 #[builder(title => build_borrowed)]\n\
                 pub fn borrowed<'a>(&self) -> <&'a str as Encoding>::Text { String::new() }\n\
                 #[cgp_fn]\n\
                 #[extend(HasTextType)]\n\
                 #[builder(title => build_abstract)]\n\
                 pub fn abstract_title(&self) -> <Self as HasTextType>::Text { todo!() }\n\
                 #[cgp_fn]\n\
                 #[builder(body => build_body)]\n\
                 pub fn body(&self) -> String { String::new() }\n\
                 #[cgp_fn]\n\
                 #[builder(notes => build_notes)]\n\
                 pub fn notes(&self) -> Vec<String> { Vec::new() }\n\
                 #[cgp_fn]\n\
                 #[builder(size => build_size)]\n\
                 pub fn size(&self) -> <Ascii as Encoding>::Text { String::new() }";
    let titles = ["build_title", "build_borrowed", "build_abstract"];
    check_setting(items, "App", "title", &titles);
    check_setting(items, "App", "body", &["build_body"]);
    check_setting(items, "App", "notes", &["build_notes"]);
    check_setting(items, "App", "size", &[]);
}

// Property: a step whose value holds parameters sets a field when some choice of them gives the
//   field's type, for a step of one field and for one of a record. One parameter is one type in all
//   of its places. A parameter of the context's own type is not chosen by the step.
// Relies on: the test of `has_instance`.
#[test]
fn a_step_over_a_parameter_sets_the_fields_that_it_can_give() {
    let items = "#[derive(CgpData)]\n\
                 pub struct App<A> {\n\
                 pub name: String, pub body: Vec<u8>, pub row: [u8; 3], pub own: Vec<A>,\n\
                 pub equal: (u8, u8), pub mixed: (u8, u16),\n\
                 }\n\
                 #[derive(CgpData)]\n\
                 pub struct Lists<T> { pub name: Vec<T>, pub body: Vec<T>, pub own: Vec<T> }\n\
                 #[cgp_fn]\n\
                 #[builder(.. => build_lists)]\n\
                 pub fn empty_lists<T>(&self) -> Lists<T> { todo!() }\n\
                 #[cgp_fn]\n\
                 #[builder(name => build_name)]\n\
                 pub fn name<T>(&self) -> Vec<T> { Vec::new() }\n\
                 #[cgp_fn]\n\
                 #[builder(body => build_body)]\n\
                 pub fn body<T>(&self) -> Vec<T> { Vec::new() }\n\
                 #[cgp_fn]\n\
                 #[builder(row => build_row)]\n\
                 pub fn row<T, const N: usize>(&self) -> [T; N] { todo!() }\n\
                 #[cgp_fn]\n\
                 #[builder(own => build_words)]\n\
                 pub fn words(&self) -> Vec<String> { Vec::new() }\n\
                 #[cgp_fn]\n\
                 #[builder(equal => build_equal)]\n\
                 pub fn equal<T>(&self) -> (T, T) { todo!() }\n\
                 #[cgp_fn]\n\
                 #[builder(mixed => build_mixed)]\n\
                 pub fn mixed<T>(&self) -> (T, T) { todo!() }";
    for (field, expected) in [
        ("name", &[][..]),
        ("body", &["build_lists", "build_body"]),
        ("row", &["build_row"]),
        ("own", &["build_lists"]),
        ("equal", &["build_equal"]),
        ("mixed", &[]),
    ] {
        with_subject(items, "Subject<A> = App<A>", |cx, ty, _| {
            let found = builder_steps_setting(cx.tcx, ty, field);
            assert_eq!(found, expected, "`{field}`");
        });
    }
}
