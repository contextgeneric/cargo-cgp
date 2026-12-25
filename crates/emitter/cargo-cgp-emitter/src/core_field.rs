//! Reading a part of the emitter's core through the context that holds it.

use cgp::core::field::impls::{ChainGetters, UseField};
use cgp::prelude::*;

/// The getter of the field `Tag` of the value in a context's field `emitter_core`, for an implicit
/// argument. A function that takes one names neither the context nor the type of its core.
pub type CoreField<Tag> = ChainGetters<Product![UseField<Symbol!("emitter_core")>, UseField<Tag>]>;
