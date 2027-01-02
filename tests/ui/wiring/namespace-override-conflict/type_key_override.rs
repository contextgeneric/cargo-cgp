//! A namespace's entry for an ordinary type, `String`, that a context and a child namespace bind
//! again.
//!
//! `Base` binds `String`. `App` joins `Base` and `Child` inherits it, and each binds `String` too.
//! The key is a type and not a component, so each `[CGP-E011]` words it as one.
//!
//! CGP error class: namespace override conflict (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/namespace-override-conflict.md).

//@quality: acceptable
//@codes: CGP-E011

use cgp::prelude::*;

pub struct First;

pub struct Second;

cgp_namespace! {
    new Base {
        String: First,
        // A path key, which tells the tool that `Base` is a namespace.
        @app.String: First,
    }
}

pub struct App;

// MISTAKE: the joined namespace binds `String` already.
delegate_components! {
    App {
        namespace Base;

        String: Second,
    }
}

// MISTAKE: the parent namespace binds `String` already.
cgp_namespace! {
    new Child: Base {
        String: Second,
    }
}

fn main() {}
