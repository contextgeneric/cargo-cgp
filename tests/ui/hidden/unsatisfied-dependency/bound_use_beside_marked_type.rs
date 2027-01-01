//! A bound that fails on the type that a context binds an abstract type to, at uses of the context.
//!
//! `App` binds `Item` to `Parcel`, which lacks the `Display` that `DescribeItem` and the function
//! `print_item` need. The compiler marks the definition of `Parcel` for that. The output names the
//! bound on `Parcel` at each use. It does not ask for wiring on `Parcel`, which is no context.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E101 CGP-E102 CGP-E104 CGP-E117

use core::fmt::Display;

use cgp::prelude::*;

#[cgp_type]
pub trait HasItemType {
    type Item;
}

#[cgp_component(Describer)]
pub trait CanDescribe {
    fn describe(&self) -> String;
}

#[cgp_impl(new DescribeItem)]
#[use_type(HasItemType.Item)]
impl Describer
where
    Item: Display,
{
    fn describe(&self, #[implicit] item: &Item) -> String {
        item.to_string()
    }
}

#[cgp_fn]
#[use_type(HasItemType.Item)]
pub fn print_item(&self, #[implicit] item: &Item)
where
    Item: Display,
{
    println!("{item}");
}

pub struct Parcel;

#[derive(HasField)]
pub struct App {
    pub item: Parcel,
}

delegate_components! {
    App {
        ItemTypeProviderComponent: UseType<Parcel>,
        DescriberComponent: DescribeItem,
    }
}

pub struct Server {
    pub app: App,
}

pub fn describe_all<Context: CanDescribe>(context: &Context) -> String {
    context.describe()
}

pub fn by_variable(app: &App) -> String {
    describe_all(app)
}

pub fn by_method(server: &Server) {
    server.app.print_item();
}

fn main() {}
