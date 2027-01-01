//! A call that needs the provider for an abstract type, beside a misspelled key.
//!
//! The output must show the error on the key alone. `Parts` has an entry for `u8`, which is the
//! `Scalar` of `App`, and every provider is right. So a `[CGP-E020]` on the call would be false.
//! The compiler leaves `Scalar` open here, since the misspelled key can also stand for its key.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E020 CGP-E042

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

#[cgp_component(Waver)]
pub trait CanWave {
    fn wave(&self);
}

#[cgp_impl(new WaveHand)]
impl Waver {
    fn wave(&self) {}
}

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: Option<&T>);
}

#[cgp_impl(new ShowAny)]
impl<T> Shower<T> {
    fn show(&self, _value: Option<&T>) {}
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetByScalar)]
#[uses(CanWave, CanShow<Scalar>)]
#[use_type(HasScalarType.Scalar)]
impl Greeter {
    fn greet(&self) {
        self.wave();
        self.show(None::<&Scalar>);
    }
}

delegate_components! {
    new Parts {
        open ShowerComponent;

        @ShowerComponent.u8: ShowAny,
        @ShowerComponent.u32: ShowAny,
    }
}

pub struct App;

delegate_components! {
    App {
        WaverComponen: WaveHand,
        ScalarTypeProviderComponent: UseType<u8>,
        ShowerComponent: Parts,
        GreeterComponent: GreetByScalar,
    }
}

fn main() {
    App.greet();
}
