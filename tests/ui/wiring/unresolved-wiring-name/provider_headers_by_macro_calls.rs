//! Provider headers that macros of the program write, each deriving a name that is not its key.
//!
//! Every call of a macro writes its header at one place, and each error is about the header of its
//! own call. `area_and_size!` gives the headers of two components, whose keys are `AreaKey` and
//! `SizeKey`. `for_shape!` gives two headers of one component, whose key takes the shape, and each
//! help writes the shape of its call. `by_impl!` passes the provider to a `#[cgp_impl]`. The help
//! shows each attribute as the macro has it.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E070

use cgp::prelude::*;

#[cgp_component {
    name: AreaKey,
    provider: AreaCalculator,
}]
pub trait CanCalculateArea {
    fn compute(&self) -> f64;
}

#[cgp_component {
    name: SizeKey,
    provider: SizeCalculator,
}]
pub trait CanCalculateSize {
    fn compute(&self) -> f64;
}

pub struct AreaCalculatorComponent;

pub struct SizeCalculatorComponent;

pub struct Fixed<T>(pub T);

macro_rules! area_and_size {
    ($provider_trait:ident, $value:ty) => {
        #[cgp_provider]
        impl<Context> $provider_trait<Context> for Fixed<$value> {
            fn compute(_context: &Context) -> f64 {
                1.0
            }
        }
    };
}

// MISTAKE: each header derives another struct than the key of its component.
area_and_size!(AreaCalculator, u8);
area_and_size!(SizeCalculator, u16);

#[cgp_component {
    name: DrawerComponent<Shape>,
    provider: Drawer,
}]
pub trait CanDraw<Shape> {
    fn draw(&self, shape: &Shape);
}

pub struct Square;

pub struct Circle;

macro_rules! for_shape {
    ($shape:ty) => {
        #[cgp_provider]
        impl<Context> Drawer<Context, $shape> for Fixed<$shape> {
            fn draw(_context: &Context, _shape: &$shape) {}
        }
    };
}

// MISTAKE: each header leaves out the parameter of the key.
for_shape!(Square);
for_shape!(Circle);

macro_rules! by_impl {
    ($provider:ident) => {
        #[cgp_impl(new $provider)]
        impl AreaCalculator {
            fn compute(&self) -> f64 {
                2.0
            }
        }
    };
}

// MISTAKE: each header derives `AreaCalculatorComponent`.
by_impl!(One);
by_impl!(Two);

#[cgp_component {
    name: WaveKey,
    provider: Waver,
}]
pub trait CanWave {
    fn wave(&self);
}

macro_rules! by_named_impl {
    ($provider:ident, $key:ident) => {
        #[cgp_impl(new $provider: $key)]
        impl Waver {
            fn wave(&self) {}
        }
    };
}

// The macro names the key, so the header derives nothing.
by_named_impl!(WaveOnce, WaveKey);

fn main() {}
