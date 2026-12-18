//! A dyn type of a `#[derive_dyn]` component with an associated type that the dyn type leaves out.
//!
//! The dyn-compatible trait `DynTemplateRenderer<Context>` keeps the component's `Output`, and a
//! dyn type must name each associated type of its trait. The field's
//! `Box<dyn DynTemplateRenderer<App>>` omits `Output`, so it fails with `E0191`; writing
//! `dyn DynTemplateRenderer<App, Output = String>` names it.
//!
//! CGP error class: none; plain Rust the tool passes through.

use cgp::core::component::UseDyn;
use cgp::prelude::*;

#[cgp_component(TemplateRenderer)]
#[derive_dyn]
pub trait CanRenderTemplate {
    type Output;

    fn render(&self, template: &str) -> Self::Output;
}

#[derive(HasField)]
pub struct App {
    pub renderer: Box<dyn DynTemplateRenderer<App>>,
}

delegate_components! {
    App {
        TemplateRendererComponent: UseDyn<Symbol!("renderer")>,
    }
}

fn main() {}
