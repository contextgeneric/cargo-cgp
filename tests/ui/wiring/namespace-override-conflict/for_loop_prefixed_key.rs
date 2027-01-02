//! A `for` loop that wires each `ErrorHandlers` entry under the prefixed path
//! `@cgp.core.error.raiser.ErrorRaiserComponent.Key`, beside a `namespace AppDefaults;` join that
//! already registers `@cgp.core.error.raiser.ErrorRaiserComponent.String`. The loop lowers to a
//! `DelegateComponent<PathCons<.., PathCons<Key, ..>>>` whose generic key overlaps the namespace
//! forwarding, so coherence rejects the pair with E0119.
//!
//! This is the *prefixed* `for`-key counterpart of the bare-key [for_loop_bare_key.rs]: a bare
//! loop key overlaps *every* key, while a prefixed loop key overlaps only where the namespace
//! itself routes the prefix path. Here `AppDefaults` registers the path that ends in `String`, so
//! the loop's generic tail collides with it. (A prefix the namespace does not register does *not*
//! overlap: the orphan rule proves it, which is why prefixing an otherwise-bare `for` key is the
//! fix.)
//!
//! The tool drops the redundant `IsProviderFor` half and rewrites the `DelegateComponent` half to
//! `[CGP-E011]`, whose headline names the loop's key parameter as written.
//!
//! See cgp-knowledge-base/cgp/errors/wiring/namespace-override-conflict.md and
//! cgp-knowledge-base/cargo-cgp/error-code.md (CGP-E011).

//@quality: acceptable
//@codes: CGP-E011

use cgp::core::error::ErrorRaiserComponent;
use cgp::extra::error::DisplayError;
use cgp::prelude::*;

cgp_namespace! {
    new ErrorHandlers {
        String: DisplayError,
    }
}

cgp_namespace! {
    new AppDefaults: DefaultNamespace {
        @cgp.core.error.raiser.ErrorRaiserComponent.String: DisplayError,
    }
}

pub struct App;

delegate_components! {
    App {
        namespace AppDefaults;

        for <Key, Value> in ErrorHandlers {
            @cgp.core.error.raiser.ErrorRaiserComponent.Key: Value,
        }
    }
}

fn main() {}
