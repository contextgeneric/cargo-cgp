//! A builder step whose source calls a provider that reads a field the partial record lacks.
//!
//! `LabelFromName` reads the context's `name` field. The step runs before `name` is built, so the
//! provider does not serve the partial record. The step's method therefore does not apply. The
//! `E0599` names the unmet `IsProviderFor` of `LabelFromName` but not the field `name`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: hidden
//@codes: none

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
