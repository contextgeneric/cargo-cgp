//! `#[check_providers]` naming a provider that a `UseDyn` field may hold but the context cannot
//! satisfy.
//!
//! `check_components!` on a `UseDyn` entry checks only the field, so a second check names each
//! provider the configuration can store. `NotifyByEmail` reads an `smtp_relay` field, which
//! `App` lacks, so that check fails on `NotifyByEmail` while `NotifyBySlack` passes.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E002 CGP-E102 CGP-E110

use std::sync::Arc;

use cgp::core::component::UseDyn;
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

#[cgp_impl(new NotifyBySlack)]
impl Notifier {
    fn notify(&self, #[implicit] slack_channel: &str, message: &str) -> String {
        format!("slack in {slack_channel}: {message}")
    }
}

#[derive(HasField)]
pub struct App {
    pub slack_channel: String,
    pub notifier: Arc<dyn DynNotifier<App>>,
}

delegate_components! {
    App {
        NotifierComponent: UseDyn<Symbol!("notifier")>,
    }
}

check_components! {
    #[check_trait(CheckSelectableNotifiers)]
    #[check_providers(NotifyByEmail, NotifyBySlack)]
    App {
        NotifierComponent,
    }
}

fn main() {}
