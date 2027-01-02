//! Providers that require a namespace to have an entry, on contexts that wire the key themselves.
//!
//! Each provider bounds a key by a namespace: `App` a component's key, `Shop` a path, `Mall` a
//! component's key by a namespace that inherits another one, and `Kiosk` a path for the table
//! `Labels`. An entry in the wiring of a context or of a table does not add one to a namespace, so
//! none of these bounds holds. Each chain ends at the bound as the provider wrote it, and nothing
//! asks for wiring that is there. The headline for `Mall` names the inherited namespace, where the
//! compiler's lookup ends.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).

//@quality: acceptable
//@codes: CGP-E101 CGP-E102 CGP-E117

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(Waver)]
pub trait CanWave {
    fn wave(&self);
}

pub struct Label;

#[cgp_impl(new WaveHello)]
impl Waver {
    fn wave(&self) {}
}

cgp_namespace! {
    new BaseNamespace {
        GreeterComponent: WaveHello,
    }
}

cgp_namespace! {
    new ShopNamespace: BaseNamespace {}
}

#[cgp_impl(new GreetByComponent)]
impl Greeter
where
    WaverComponent: BaseNamespace<Self>,
{
    fn greet(&self) {}
}

#[cgp_impl(new GreetByPath)]
impl Greeter
where
    Path!(@app.Label): BaseNamespace<Self>,
{
    fn greet(&self) {}
}

#[cgp_impl(new GreetByInherited)]
impl Greeter
where
    WaverComponent: ShopNamespace<Self>,
{
    fn greet(&self) {}
}

#[cgp_impl(new GreetByTable<Table>)]
impl<Table> Greeter
where
    Path!(@app.Label): BaseNamespace<Table>,
{
    fn greet(&self) {}
}

pub struct App;
pub struct Shop;
pub struct Mall;
pub struct Kiosk;

delegate_components! {
    App {
        GreeterComponent: GreetByComponent,
        WaverComponent: WaveHello,
    }
}

delegate_components! {
    Shop {
        GreeterComponent: GreetByPath,
        @app.Label: WaveHello,
    }
}

delegate_components! {
    Mall {
        GreeterComponent: GreetByInherited,
        WaverComponent: WaveHello,
    }
}

delegate_components! {
    new Labels {
        @app.Label: WaveHello,
    }
}

delegate_components! {
    Kiosk {
        GreeterComponent: GreetByTable<Labels>,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

check_components! {
    Shop {
        GreeterComponent,
    }
}

check_components! {
    Mall {
        GreeterComponent,
    }
}

check_components! {
    Kiosk {
        GreeterComponent,
    }
}

fn main() {}
