//! Upstream library for the UI fixtures whose provider headers name a dependency's provider trait.
//!
//! `Waver` is defined in this crate's own `direct` module, and `cgp-test-crate-a`, whose `Greeter`
//! component sits at its root, is re-exported whole as `core`. A downstream provider that imports
//! either provider trait without its key reaches the key only through these public paths:
//! `cgp_test_component_library::direct::WaverComponent` and
//! `cgp_test_component_library::core::GreeterComponent`.
//!
//! `Sealer` is re-exported from the private module `sealed` without its key, so no path reaches the
//! key of that component. Of the two in the module `internals`, it exports one consumer trait.
//!
//! `Minter` is re-exported at the root without its key, which is public in the module `mints`.
//!
//! `CanTally` is re-exported from the private module `tallies` as `Tally`, so a downstream crate
//! can name that trait only by its new name. `CanCount` is public in the module `counts`, and the
//! root re-exports it as `Count`.
//!
//! `Weigher` and `Parcel` are re-exported from the private module `parcels` under new names, for a
//! provider trait and an argument that a downstream crate can name only by those.
//!
//! The private module `freights` holds a component that requires a getter and an abstract type of
//! the context. The provider trait, the getter's trait, and the abstract type's trait are
//! re-exported under new names, which a downstream crate can name them by alone.
//!
//! The public module `badges` holds the types of a `#[cgp_module]`, which a downstream crate opens.

pub use cgp_test_crate_a as core;

/// A component defined in this crate's own module.
pub mod direct {
    use cgp::prelude::*;

    /// Waves, as a component a downstream crate provides.
    #[cgp_component(Waver)]
    pub trait CanWave {
        fn wave(&self) -> String;
    }
}

mod sealed {
    use cgp::prelude::*;

    /// Seals, as a component whose key no public path reaches.
    #[cgp_component(Sealer)]
    pub trait CanSeal {
        fn seal(&self);
    }
}

pub use sealed::Sealer;

/// A component whose provider trait alone is public at the root too.
pub mod mints {
    use cgp::prelude::*;

    /// Mints, as a component whose key is public beside its traits alone.
    #[cgp_component(Minter)]
    pub trait CanMint {
        fn mint(&self) -> u64;
    }
}

pub use mints::Minter;

mod tallies {
    use cgp::prelude::*;

    /// Tallies, as a component whose consumer trait has another name in public.
    #[cgp_component(Tallier)]
    pub trait CanTally {
        fn tally(&self) -> u64;
    }
}

pub use tallies::CanTally as Tally;

/// A component whose consumer trait has a second name at the root.
pub mod counts {
    use cgp::prelude::*;

    /// Counts, as a component whose consumer trait is public under two names.
    #[cgp_component(Counter)]
    pub trait CanCount {
        fn count_all(&self) -> u64;
    }
}

pub use counts::CanCount as Count;

mod parcels {
    use cgp::prelude::*;

    /// Weighs an item, as a component whose provider trait has another name in public.
    #[cgp_component(Weigher)]
    pub trait CanWeigh<Item> {
        fn weigh(&self, item: Item) -> u64;
    }

    /// An item, with another name in public.
    pub struct Parcel;
}

pub use parcels::{
    Parcel as Package, Weigher as WeightProvider, WeigherComponent as WeightProviderComponent,
};

mod freights {
    use cgp::prelude::*;

    /// The type of what is shipped, as an abstract type whose trait has another name in public.
    #[cgp_type]
    pub trait HasFreightType {
        type Freight;
    }

    /// A label, as a getter whose trait has another name in public.
    #[cgp_auto_getter]
    pub trait HasLabel {
        fn label(&self) -> &str;
    }

    /// Ships, as a component that requires both of the context.
    #[cgp_component(Shipper)]
    #[extend(HasLabel, HasFreightType)]
    pub trait CanShip {
        fn ship(&self) -> u64;
    }
}

pub use freights::{
    HasFreightType as FreightType, HasLabel as Labelled, Shipper as ShippingProvider,
    ShipperComponent as ShippingProviderComponent,
};

mod internals {
    use cgp::prelude::*;

    /// Caches, as a component that the crate keeps to itself.
    #[cgp_component(Cacher)]
    pub trait CanCache {
        fn cache(&self);
    }

    /// Stamps, as a component whose consumer trait alone is public, with a provider.
    #[cgp_component(Stamper)]
    pub trait CanStamp {
        fn stamp(&self);
    }

    pub struct StampNothing;

    #[cgp_impl(StampNothing)]
    impl Stamper {
        fn stamp(&self) {}
    }
}

pub use internals::{CanStamp, StampNothing};

/// A `#[cgp_module]` with a type that holds another, and a function that takes the inner one.
pub mod badges {
    use cgp::prelude::*;

    /// The abstract type of a badge's code.
    #[cgp_type]
    pub trait HasCodeType {
        /// The code.
        type Code;
    }

    /// The types of a badge.
    #[cgp_module(HasBadgeTypes)]
    #[use_type(HasCodeType.Code)]
    pub mod badge_types {
        use super::HasCodeType;

        /// A badge.
        pub struct Badge {
            /// Its code.
            pub code: Code,
        }

        /// A lanyard with a badge.
        pub struct Lanyard {
            /// The badge.
            pub badge: Badge,
        }
    }

    /// Gives the code of a badge.
    #[cgp_fn]
    #[use_type(HasBadgeTypes.{open Badge}, HasCodeType.Code)]
    pub fn read_badge(&self, badge: Badge) -> Code {
        badge.code
    }
}

/// A component and an abstract type, each with a parameter, for a program to import with a glob.
pub mod grades {
    use cgp::prelude::*;

    /// Grades an item, as a component that dispatches on its parameter.
    #[cgp_component(Grader)]
    pub trait CanGrade<Item> {
        /// The grade of `item`.
        fn grade(&self, item: &Item) -> u8;
    }

    /// The type of a mark, which depends on the kind of mark.
    #[cgp_type]
    pub trait HasMarkType<Kind> {
        /// The mark.
        type Mark;
    }
}
