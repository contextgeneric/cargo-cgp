//! `for` loops over namespaces without an entry for a component or a path.
//!
//! `EmptyTable` has no entry, `RenamedTable` comes from `cgp_namespace!` under another name,
//! `MadeTable` from a macro of the program, and `ChildTable` has a parent with an entry for a type
//! alone. The tool knows a namespace by its entries for a component or a path, so each loop gets
//! the `[CGP-E019]` of an entry, whose help says to remove the loop's variables.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E019

use cgp::prelude::{cgp_namespace as table, *};

#[cgp_component(ShowImpl)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

#[cgp_impl(new ShowText)]
impl ShowImpl<String> {
    fn show(&self, value: &String) -> String {
        value.clone()
    }
}

cgp_namespace! {
    new EmptyTable {}
}

table! {
    new RenamedTable {
        String: ShowText,
    }
}

macro_rules! make_table {
    ($name:ident) => {
        cgp_namespace! {
            new $name {
                String: ShowText,
            }
        }
    };
}

make_table!(MadeTable);

cgp_namespace! {
    new ChildTable: MadeTable {}
}

pub struct App;
pub struct Shop;
pub struct Kiosk;
pub struct Mall;

// MISTAKE: the key does not use `T`.
delegate_components! {
    App {
        for <T, Provider> in EmptyTable {
            @app.ShowImplComponent: Provider,
        }
    }
}

// MISTAKE: the key does not use `T`.
delegate_components! {
    Shop {
        for <T, Provider> in RenamedTable {
            @app.ShowImplComponent: Provider,
        }
    }
}

// MISTAKE: the key does not use `T`.
delegate_components! {
    Kiosk {
        for <T, Provider> in MadeTable {
            @app.ShowImplComponent: Provider,
        }
    }
}

// MISTAKE: the key does not use `T`.
delegate_components! {
    Mall {
        for <T, Provider> in ChildTable {
            @app.ShowImplComponent: Provider,
        }
    }
}

fn main() {}
