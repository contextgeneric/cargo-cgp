//! An `async` method and an associated type over a type of their component's requirement, which the
//! providers do not declare.
//!
//! Each `[CGP-E036]` names the import. rustc cannot compare the types without it, so it also gives
//! an `E0271` on the future of `load` and on the `Output` of `RunHere`. The tool does not know
//! these errors as consequences, since they do not say which type is not well-formed. They stay, on
//! the generated `__Context__`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

#[cgp_component(Loader)]
#[async_trait]
#[use_type(HasErrorType.Error)]
pub trait CanLoad {
    async fn load(&self) -> Result<u8, Error>;
}

#[cgp_component(Runner)]
#[use_type(HasErrorType.Error)]
pub trait CanRun {
    type Output;

    fn run(&self, last: Error) -> Self::Output;
}

#[cgp_impl(new LoadLater)]
#[async_trait]
impl Loader {
    async fn load(&self) -> Result<u8, <Self as HasErrorType>::Error> {
        Ok(1)
    }
}

#[cgp_impl(new RunHere)]
impl Runner {
    type Output = Vec<<Self as HasErrorType>::Error>;

    fn run(&self, last: <Self as HasErrorType>::Error) -> Vec<<Self as HasErrorType>::Error> {
        vec![last]
    }
}

fn main() {}
