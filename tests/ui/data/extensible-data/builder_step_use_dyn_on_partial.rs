//! A builder step that calls a component wired to `UseDyn` on a partial record.
//!
//! The `greeter` field holds `dyn DynGreeter<Service>`, while `UseDyn` on the partial record needs
//! a trait object over the partial record, so the step fails even once `greeter` is built. The
//! `E0599` names the trait object's unmet `DynGreeter` bound over the partial record, and
//! `cargo-cgp` passes it through as rustc wrote it.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: usability
//@codes: none

use std::sync::Arc;

use cgp::core::component::{AsDyn, UseDyn};
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[cgp_component(Greeter)]
#[derive_dyn]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

#[derive(CgpData)]
pub struct Service {
    pub greeter: Arc<dyn DynGreeter<Service>>,
    pub banner: String,
}

delegate_components! {
    Service {
        GreeterComponent: UseDyn<Symbol!("greeter")>,
    }
}

#[cgp_fn]
#[uses(CanGreet)]
#[builder(banner => build_banner)]
pub fn make_banner(&self) -> String {
    self.greet()
}

fn main() {
    let greeter: Arc<dyn DynGreeter<Service>> = Arc::new(AsDyn::<GreetHello>::new());

    let _: Service = Service::builder()
        .build_field(PhantomData::<Symbol!("greeter")>, greeter)
        .build_banner()
        .finalize_build();
}
