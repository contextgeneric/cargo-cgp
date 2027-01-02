//! An entry written before the forwarding that already covers it.
//!
//! `App` wires `@app.First` in one block and joins `Base`, which binds that path, in a later one.
//! `NameIt` registers `NamerComponent` into `Child`, whose header, written later, inherits the
//! parent that binds the key. rustc names the forwarding as the conflicting implementation, and
//! each `[CGP-E011]` still names it as the entry that covers the other.
//!
//! CGP error class: namespace override conflict (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/namespace-override-conflict.md).

//@quality: acceptable
//@codes: CGP-E011

use cgp::prelude::*;

#[cgp_component(Namer)]
pub trait CanName {
    fn name(&self) -> String;
}

pub struct First;

pub struct Second;

cgp_namespace! {
    new Base {
        @app.First: First,
        NamerComponent: First,
    }
}

pub struct App;

// MISTAKE: the namespace joined below binds this path.
delegate_components! {
    App {
        @app.First: Second,
    }
}

delegate_components! {
    App {
        namespace Base;
    }
}

// MISTAKE: the parent of `Child` binds this key.
#[cgp_impl(new NameIt)]
#[default_impl(NamerComponent in Child)]
impl Namer {
    fn name(&self) -> String {
        "name".to_owned()
    }
}

cgp_namespace! {
    new Child: Base
}

fn main() {}
