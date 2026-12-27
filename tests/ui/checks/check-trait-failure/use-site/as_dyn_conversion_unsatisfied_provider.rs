//! An `AsDyn::<NotifyByEmail>::new()` converted to the dyn type of a context that cannot satisfy
//! `NotifyByEmail`, without a `#[check_providers]` check.
//!
//! `AsDyn<P>` implements `DynNotifier<App>` only when `P: Notifier<App>`. `NotifyByEmail` reads an
//! `smtp_relay` field, which `App` lacks, so the coercion into the field's
//! `Arc<dyn DynNotifier<App>>` fails on that bound at the conversion. The tool keeps rustc's
//! `E0277` and rewrites only its symbols as `Symbol!`, so the missing field appears only in a
//! `help:` note on the provider, where `check_providers_unsatisfied_dyn_provider` reports it as the
//! root cause.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use std::sync::Arc;

use cgp::core::component::{AsDyn, UseDyn};
use cgp::prelude::*;

#[cgp_component(Notifier)]
#[derive_dyn]
pub trait CanNotify {
    fn notify(&self, message: &str) -> String;
}

#[cgp_impl(new NotifyByEmail)]
impl Notifier {
    fn notify(&self, #[implicit] smtp_relay: &str, message: &str) -> String {
        format!("email via {smtp_relay}: {message}")
    }
}

#[derive(HasField)]
pub struct App {
    pub notifier: Arc<dyn DynNotifier<App>>,
}

delegate_components! {
    App {
        NotifierComponent: UseDyn<Symbol!("notifier")>,
    }
}

fn main() {
    let _app = App {
        notifier: Arc::new(AsDyn::<NotifyByEmail>::new()),
    };
}
