//! A builder step whose source calls a provider that reads a field the partial record lacks.
//!
//! `LabelFromName` reads the context's `name` field. The step runs before `name` is built, so the
//! provider does not serve the partial record. The call-site anchor types `Page::builder()` as the
//! partial record and walks the step on it. The tree reaches `LabelFromName` through the partial
//! record's forwarding to `Page`, and names the builder in words at each hop. The block leads with
//! ``[CGP-E051] field `name` of `Page` is not set ``. None of the program's steps sets `name`, so
//! the block lacks a step help.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E051 CGP-E101 CGP-E102 CGP-E104 CGP-E119

use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[cgp_component(Labeler)]
pub trait CanLabel {
    fn label(&self) -> String;
}

#[cgp_impl(new LabelFromName)]
impl Labeler {
    fn label(&self, #[implicit] name: &str) -> String {
        format!("[{name}]")
    }
}

#[derive(CgpData)]
pub struct Page {
    pub name: String,
    pub title: String,
}

delegate_components! {
    Page {
        LabelerComponent: LabelFromName,
    }
}

#[cgp_fn]
#[uses(CanLabel)]
#[builder(title => build_title)]
pub fn make_title(&self) -> String {
    self.label()
}

fn main() {
    let _: Page = Page::builder()
        .build_title()
        .build_field(PhantomData::<Symbol!("name")>, "home".to_owned())
        .finalize_build();
}
