//! Finding the impl of a type that names the consumer trait where its provider trait belongs.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::HasTraitRefType;
use cgp::prelude::*;

/// Finding the impl whose wrong header is why a type is no provider.
#[cgp_component(MisdirectedImplFinder)]
#[use_type(HasTraitRefType.TraitRef)]
pub trait CanFindMisdirectedImpl {
    /// Where the impl stands that `#[cgp_impl]` wrote for the type that `parent` is on, with the
    /// consumer trait of the component in the place of the provider trait of `parent`. It is the
    /// whole impl, as in the mistake `[CGP-E032]`. Of several impls, it is the first of the crate.
    ///
    /// The impl has to be for the type itself, with some types for its own parameters. An impl for
    /// `GreetWith<T>` counts for `GreetWith<u8>`, and one for `GreetWith<u16>` does not. An impl
    /// whose header plainly writes another argument than `parent` has does not fit either, as
    /// `CanShow<u8>` for `Shower<App, u16>`. An argument that the header writes as an
    /// associated type or an array is not compared, and neither are a constant beside a parameter
    /// of the impl and the context.
    ///
    /// `None` when `parent` is on no provider trait of a component, and when no impl of this crate
    /// fits.
    fn misdirected_impl(&self, parent: TraitRef) -> Option<ByteRange>;
}
