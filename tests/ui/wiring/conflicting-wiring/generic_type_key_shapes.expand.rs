#![feature(prelude_import)]
//! Keys that are generic types and conflict in other ways than one covering the other.
//!
//! `App` wires `Wrap<T>` twice. In `Shop`, the two keys meet at `Pair<u8, u8>`, which neither
//! writes. In `Mall`, one entry redirects the key that another wires. In `Kiosk`, the parameter is
//! a lifetime. A key with a parameter has no wording outside a path, so rustc's `E0119`s stay.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct Wrap<T>(pub T);
pub struct Pair<A, B>(pub A, pub B);
pub struct First;
pub struct Second;
pub struct App;
impl<T> DelegateComponent<Wrap<T>> for App {
    type Delegate = First;
}
impl<T, __Context__, __Params__: ?Sized> IsProviderFor<Wrap<T>, __Context__, __Params__>
for App
where
    First: IsProviderFor<Wrap<T>, __Context__, __Params__>,
{}
impl<T> DelegateComponent<Wrap<T>> for App {
    type Delegate = Second;
}
impl<T, __Context__, __Params__: ?Sized> IsProviderFor<Wrap<T>, __Context__, __Params__>
for App
where
    Second: IsProviderFor<Wrap<T>, __Context__, __Params__>,
{}
pub struct Shop;
impl<T> DelegateComponent<Pair<T, u8>> for Shop {
    type Delegate = First;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<Pair<T, u8>, __Context__, __Params__> for Shop
where
    First: IsProviderFor<Pair<T, u8>, __Context__, __Params__>,
{}
impl<T> DelegateComponent<Pair<u8, T>> for Shop {
    type Delegate = Second;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<Pair<u8, T>, __Context__, __Params__> for Shop
where
    Second: IsProviderFor<Pair<u8, T>, __Context__, __Params__>,
{}
pub struct Mall;
impl<T> DelegateComponent<Wrap<T>> for Mall {
    type Delegate = RedirectLookup<Mall, Path!(@app.wraps)>;
}
impl<T, __Context__, __Params__: ?Sized> IsProviderFor<Wrap<T>, __Context__, __Params__>
for Mall
where
    RedirectLookup<
        Mall,
        Path!(@app.wraps),
    >: IsProviderFor<Wrap<T>, __Context__, __Params__>,
{}
impl<T> DelegateComponent<Wrap<T>> for Mall {
    type Delegate = Second;
}
impl<T, __Context__, __Params__: ?Sized> IsProviderFor<Wrap<T>, __Context__, __Params__>
for Mall
where
    Second: IsProviderFor<Wrap<T>, __Context__, __Params__>,
{}
pub struct Kiosk;
impl<'a> DelegateComponent<&'a str> for Kiosk {
    type Delegate = First;
}
impl<'a, __Context__, __Params__: ?Sized> IsProviderFor<&'a str, __Context__, __Params__>
for Kiosk
where
    First: IsProviderFor<&'a str, __Context__, __Params__>,
{}
impl DelegateComponent<&'static str> for Kiosk {
    type Delegate = Second;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<&'static str, __Context__, __Params__> for Kiosk
where
    Second: IsProviderFor<&'static str, __Context__, __Params__>,
{}
fn main() {}
