//! A call that gives an associated type of a trait with a parameter, beside a misspelled key.
//!
//! The output must show the error on the key alone. `MakerComponent` has a provider that is right.
//! rustc also reports an overflow on `<App as CanMake<u8>>::Output`, which only follows from the
//! key of the component that the provider requires.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E042

use cgp::prelude::*;

#[cgp_component(Waver)]
pub trait CanWave {
    fn wave(&self);
}

#[cgp_impl(new WaveHand)]
impl Waver {
    fn wave(&self) {}
}

#[cgp_component(Maker)]
pub trait CanMake<Input> {
    type Output;

    fn make(&self, input: Input) -> Self::Output;
}

#[cgp_impl(new MakeByWave)]
#[uses(CanWave)]
impl<Input> Maker<Input> {
    type Output = Input;

    fn make(&self, input: Input) -> Input {
        self.wave();
        input
    }
}

pub struct App;

delegate_components! {
    App {
        WaverComponen: WaveHand,
        MakerComponent: MakeByWave,
    }
}

fn main() {
    let _made = App.make(1u8);
}
