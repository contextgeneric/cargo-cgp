//! Check entries that name no parameters, for components whose parameters cannot be `()`.
//!
//! Such a check uses the unit parameters `()`. They can be a single type parameter, and never two
//! parameters or a lifetime. Each provider serves every parameter, so the tool has none to offer.
//! Each context is in a module of its own: one binds an abstract type, two wire a provider, one
//! opens the component, and one wires nothing. The last one binds a type with one parameter, whose
//! check at `()` is valid, and fails for a missing bound.
//!
//! CGP error class: mistake in a check table (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-tables.md).

//@quality: acceptable
//@codes: CGP-E006 CGP-E060 CGP-E101 CGP-E102 CGP-E134

pub mod shop {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasPairType<First, Second> {
        type Pair;
    }

    #[cgp_type]
    pub trait HasLabelType<Kind> {
        type Label: Copy;
    }

    #[cgp_component(Joiner)]
    pub trait CanJoin<First, Second> {
        fn join(&self, first: First, second: Second);
    }

    #[cgp_impl(new JoinAny)]
    impl<First, Second> Joiner<First, Second> {
        fn join(&self, _first: First, _second: Second) {}
    }

    #[cgp_component(Reader)]
    pub trait CanRead<'a> {
        fn read(&self, text: &'a str) -> &'a str;
    }

    #[cgp_impl(new ReadAny)]
    impl<'a> Reader<'a> {
        fn read(&self, text: &'a str) -> &'a str {
            text
        }
    }
}

/// An abstract type with two parameters.
pub mod paired {
    use cgp::prelude::*;

    use crate::shop::pair_type_provider::Pair;

    pub struct Paired;

    delegate_and_check_components! {
        Paired {
            type Pair = u8;
        }
    }
}

/// A component with two parameters.
pub mod wired {
    use cgp::prelude::*;

    use crate::shop::{JoinAny, JoinerComponent};

    pub struct Wired;

    delegate_components! {
        Wired {
            JoinerComponent: JoinAny,
        }
    }

    check_components! {
        Wired {
            JoinerComponent,
        }
    }
}

/// A component with a lifetime.
pub mod reading {
    use cgp::prelude::*;

    use crate::shop::{ReadAny, ReaderComponent};

    pub struct Reading;

    delegate_and_check_components! {
        Reading {
            ReaderComponent: ReadAny,
        }
    }
}

/// An entry for two particular types, under `open`.
pub mod opened {
    use cgp::prelude::*;

    use crate::shop::{JoinAny, JoinerComponent};

    pub struct Opened;

    delegate_components! {
        Opened {
            open JoinerComponent;

            @JoinerComponent.u8.u16: JoinAny,
        }
    }

    check_components! {
        Opened {
            JoinerComponent,
        }
    }
}

/// No entry, so the wiring is what is missing.
pub mod unwired {
    use cgp::prelude::*;

    use crate::shop::JoinerComponent;

    pub struct Unwired;

    check_components! {
        Unwired {
            JoinerComponent,
        }
    }
}

/// One parameter, and a bound that the type misses.
pub mod labeled {
    use cgp::prelude::*;

    use crate::shop::label_type_provider::Label;

    pub struct Labeled;

    delegate_and_check_components! {
        Labeled {
            type Label = String;
        }
    }
}

fn main() {}
