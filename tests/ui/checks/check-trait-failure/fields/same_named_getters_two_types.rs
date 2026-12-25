//! A missing field that one provider requires through two getters of one name, from two modules,
//! which give the field two types.
//!
//! `DescribeHeight` needs `metric::HasHeight`, whose `height` is an `f64`, and
//! `imperial::HasHeight`, whose `height` is a `u32`. `Person` has no `height` field. A step of the
//! chain leaves the module out, so both routes read alike and end at one cause: the chain states
//! each step once. The routes require different types, so the `help` names none.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E110

use cgp::prelude::*;

pub mod metric {
    use cgp::prelude::*;

    #[cgp_auto_getter]
    pub trait HasHeight {
        fn height(&self) -> &f64;
    }
}

pub mod imperial {
    use cgp::prelude::*;

    #[cgp_auto_getter]
    pub trait HasHeight {
        fn height(&self) -> &u32;
    }
}

#[cgp_component(HeightDescriber)]
pub trait CanDescribeHeight {
    fn describe_height(&self) -> String;
}

#[cgp_impl(new DescribeHeight)]
#[uses(metric::HasHeight, imperial::HasHeight)]
impl HeightDescriber {
    fn describe_height(&self) -> String {
        format!(
            "{} m, or {} in",
            metric::HasHeight::height(self),
            imperial::HasHeight::height(self),
        )
    }
}

#[derive(HasField)]
pub struct Person {
    pub name: String,
}

delegate_components! {
    Person {
        HeightDescriberComponent: DescribeHeight,
    }
}

check_components! {
    Person {
        HeightDescriberComponent,
    }
}

fn main() {}
