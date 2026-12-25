//! Two components whose providers raise the same unrouted `std::io::Error`, in a crate with its own
//! `Error`.
//!
//! `LoadFile` and `SaveFile` each raise a `std::io::Error`, and `App`'s open `ErrorRaiserComponent`
//! table has no entry for it. The two failed checks share that cause, so the tool reports them as
//! one block. Its headline, its note, and its `help` keep the qualifier of `std::io::Error`, which
//! tells the type apart from the crate's own `backend::Error`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E113

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::extra::error::DebugError;
use cgp::prelude::*;

pub mod backend {
    #[derive(Debug)]
    pub struct Error(pub String);
}

#[cgp_component(Loader)]
#[use_type(HasErrorType.Error)]
pub trait CanLoad {
    fn load(&self) -> Result<String, Error>;
}

#[cgp_component(Saver)]
#[use_type(HasErrorType.Error)]
pub trait CanSave {
    fn save(&self) -> Result<(), Error>;
}

#[cgp_impl(new LoadFile)]
#[uses(CanRaiseError<std::io::Error>)]
#[use_type(HasErrorType.Error)]
impl Loader {
    fn load(&self) -> Result<String, Error> {
        Err(Self::raise_error(std::io::Error::other("no file")))
    }
}

#[cgp_impl(new SaveFile)]
#[uses(CanRaiseError<std::io::Error>)]
#[use_type(HasErrorType.Error)]
impl Saver {
    fn save(&self) -> Result<(), Error> {
        Err(Self::raise_error(std::io::Error::other("no space")))
    }
}

pub struct App;

delegate_components! {
    App {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseType<String>,
        @ErrorRaiserComponent.String: DebugError,
        LoaderComponent: LoadFile,
        SaverComponent: SaveFile,
    }
}

check_components! {
    App {
        LoaderComponent,
        SaverComponent,
    }
}

pub fn unused(_error: backend::Error) {}

fn main() {}
