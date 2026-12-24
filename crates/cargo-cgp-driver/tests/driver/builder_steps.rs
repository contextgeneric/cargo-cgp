//! The questions on a builder step, answered by the compiler's context.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_facts::{BuilderStepMarker, CanNameBuilderStepMethod as _, CanReadBuilderStep as _};
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::driver::subject::{trait_named, with_subject};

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
fn step(cx: RustcCx<'_, '_>, trait_name: &str) -> (Option<String>, Option<String>) {
    let trait_did = trait_named(cx.tcx, trait_name);
    let marker = cx
        .builder_step_marker(trait_did)
        .map(|marker| match marker {
            BuilderStepMarker::<RustcCx<'_, '_>>::Field(tag) => {
                format!("field {}", cx.tcx.erase_and_anonymize_regions(tag))
            }
            BuilderStepMarker::<RustcCx<'_, '_>>::Record(record) => {
                with_forced_trimmed_paths!(format!("record {record}"))
            }
            BuilderStepMarker::<RustcCx<'_, '_>>::Composite => "composite".to_owned(),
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
