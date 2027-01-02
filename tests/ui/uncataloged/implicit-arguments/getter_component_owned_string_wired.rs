//! A `#[cgp_getter]` component with an owned `String` return, which a context wires to `UseField`,
//! checks, and calls.
//!
//! The `[CGP-E071]` at the attribute is the one error. The check and the call add none.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.

//@quality: acceptable
//@codes: CGP-E071

use cgp::core::field::impls::UseField;
use cgp::prelude::*;

#[cgp_getter]
pub trait HasName {
    fn name(&self) -> String;
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        NameGetterComponent: UseField<Symbol!("name")>,
    }
}

check_components! {
    App {
        NameGetterComponent,
    }
}

fn main() {
    let app = App {
        name: String::new(),
    };
    let _ = app.name();
}
