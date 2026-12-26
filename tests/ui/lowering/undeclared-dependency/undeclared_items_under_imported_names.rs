//! Undeclared items whose modules have the trait under another name than its declaration's.
//!
//! The name comes from a `use … as`, through a glob of the parent module, through a glob of a
//! module that re-exports the trait, or through a glob of another crate's module. Each help has to
//! write that name, with the arguments that the call fixes, since the module has no other.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E030 CGP-E031 CGP-E035
//@aux-build: cgp-test-component-library

pub mod traits {
    use cgp::prelude::*;

    #[cgp_component(Formatter)]
    pub trait CanFormat<Value> {
        fn format(&self, value: Value) -> String;
    }

    #[cgp_type]
    pub trait HasNameType {
        type Name;
    }
}

pub mod exports {
    pub use super::traits::CanFormat as Renders;
}

pub mod renamed {
    use cgp::prelude::*;

    use super::traits::CanFormat as Formats;

    #[cgp_fn]
    pub fn format_count(&self) -> String {
        self.format(1_u8)
    }

    pub mod inside {
        use super::*;

        #[cgp_fn]
        pub fn format_flag(&self) -> String {
            Self::format(self, true)
        }
    }
}

pub mod by_glob {
    use cgp::prelude::*;

    use super::exports::*;

    #[cgp_fn]
    pub fn format_letter(&self) -> String {
        self.format('a')
    }
}

pub mod by_foreign_glob {
    use cgp::prelude::*;
    use cgp_test_component_library::counts::*;

    #[cgp_fn]
    pub fn doubled(&self) -> u64 {
        self.count_all() * 2
    }
}

pub mod provider {
    use cgp::prelude::*;

    use super::traits::{
        Formatter as FormatProvider, FormatterComponent as FormatProviderComponent,
    };

    #[cgp_impl(new FormatTwice<Inner>)]
    impl<Inner> FormatProvider<u16> {
        fn format(&self, _value: u16) -> String {
            Inner::format(self, 2_u8)
        }
    }
}

pub mod abstract_type {
    use cgp::prelude::*;

    use super::traits::HasNameType as NameType;

    #[cgp_fn]
    pub fn has_name(&self) -> bool {
        let name: Option<Self::Name> = None;
        name.is_some()
    }
}

fn main() {}
