//! Bare-key `for` loops in a `cgp_namespace!` body, whose entries each cover every key.
//!
//! `Repeated` loops over `TableA` twice, so one key is wired twice, `[CGP-E010]`, and the key is
//! every key forwarded through `TableA`. `Merged` loops over two tables, so the keys differ,
//! `[CGP-E011]`, and the later loop covers the keys of the earlier one. A context with two such
//! loops joins two namespaces instead, `[CGP-E012]`
//! ([for_loop_bare_key.rs](../namespace-forwarding-conflict/for_loop_bare_key.rs)).
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E010 CGP-E011

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

cgp_namespace! {
    new TableA {
        GreeterComponent: GreetHello,
    }
}

cgp_namespace! {
    new TableB {
        GreeterComponent: GreetHello,
    }
}

// MISTAKE: the namespace loops over one table twice.
cgp_namespace! {
    new Repeated {
        for <Key, Value> in TableA {
            Key: Value,
        }

        for <Key, Value> in TableA {
            Key: Value,
        }
    }
}

// MISTAKE: the namespace loops over two tables with a bare key.
cgp_namespace! {
    new Merged {
        for <Key, Value> in TableA {
            Key: Value,
        }

        for <Key, Value> in TableB {
            Key: Value,
        }
    }
}

fn main() {}
