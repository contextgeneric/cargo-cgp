#![feature(prelude_import)]
//! Providers that are not declared, wired for the shapes of an `@`-path.
//!
//! Each message names the key by its path, with each segment as the program wrote it. The keys are
//! a path below an opened component, one of a group, a path with a parameter, one with a type by
//! its path and one with a lifetime, and one that a macro of the program writes. Of the group, the
//! message names the first key. The key `@app.Hexagon` has a mistake of its own, which gets its own
//! report.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}
impl<__Context__, Shape> CanCalculateArea<Shape> for __Context__
where
    __Context__: AreaCalculator<__Context__, Shape>,
{
    fn area(&self, shape: &Shape) -> f64 {
        <__Context__ as AreaCalculator<__Context__, Shape>>::area(self, shape)
    }
}
///Provider trait for [`CanCalculateArea`]. A provider imports this trait's component key, [`AreaCalculatorComponent`], beside it.
pub trait AreaCalculator<
    __Context__,
    Shape,
>: IsProviderFor<AreaCalculatorComponent, __Context__, (Shape)> {
    fn area(__context__: &__Context__, shape: &Shape) -> f64;
}
impl<__Provider__, __Context__, Shape> AreaCalculator<__Context__, Shape>
for __Provider__
where
    __Provider__: DelegateComponent<AreaCalculatorComponent>
        + IsProviderFor<AreaCalculatorComponent, __Context__, (Shape)>,
    <__Provider__ as DelegateComponent<
        AreaCalculatorComponent,
    >>::Delegate: AreaCalculator<__Context__, Shape>,
{
    fn area(__context__: &__Context__, shape: &Shape) -> f64 {
        <<__Provider__ as DelegateComponent<
            AreaCalculatorComponent,
        >>::Delegate as AreaCalculator<__Context__, Shape>>::area(__context__, shape)
    }
}
///Component marker for [`CanCalculateArea`].
pub struct AreaCalculatorComponent;
impl<__Context__, Shape> AreaCalculator<__Context__, Shape> for UseContext
where
    __Context__: CanCalculateArea<Shape>,
{
    fn area(__context__: &__Context__, shape: &Shape) -> f64 {
        <__Context__ as CanCalculateArea<Shape>>::area(__context__, shape)
    }
}
impl<__Context__, Shape> IsProviderFor<AreaCalculatorComponent, __Context__, (Shape)>
for UseContext
where
    __Context__: CanCalculateArea<Shape>,
{}
impl<__Context__, Shape, __Components__, __Path__> AreaCalculator<__Context__, Shape>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Shape)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Shape)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
    >>::Delegate: AreaCalculator<__Context__, Shape>,
{
    fn area(__context__: &__Context__, shape: &Shape) -> f64 {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
        >>::Delegate as AreaCalculator<__Context__, Shape>>::area(__context__, shape)
    }
}
impl<
    __Context__,
    Shape,
    __Components__,
    __Path__,
> IsProviderFor<AreaCalculatorComponent, __Context__, (Shape)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Shape)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Shape)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
    >>::Delegate: IsProviderFor<AreaCalculatorComponent, __Context__, (Shape)>
        + AreaCalculator<__Context__, Shape>,
{}
pub struct Square;
pub struct Circle;
pub struct Scaled<Shape>(pub Shape);
pub struct App;
impl DelegateComponent<AreaCalculatorComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@AreaCalculatorComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<AreaCalculatorComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@AreaCalculatorComponent),
    >: IsProviderFor<AreaCalculatorComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<AreaCalculatorComponent, PathCons<Square, __Wildcard__>>>
for App {
    type Delegate = SquareArea;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<AreaCalculatorComponent, PathCons<Square, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    SquareArea: IsProviderFor<
        PathCons<AreaCalculatorComponent, PathCons<Square, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<AreaCalculatorComponent, PathCons<Circle, __Wildcard__>>>
for App {
    type Delegate = OtherArea;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<AreaCalculatorComponent, PathCons<Circle, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    OtherArea: IsProviderFor<
        PathCons<AreaCalculatorComponent, PathCons<Circle, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<AreaCalculatorComponent, PathCons<u32, __Wildcard__>>>
for App {
    type Delegate = OtherArea;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<AreaCalculatorComponent, PathCons<u32, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    OtherArea: IsProviderFor<
        PathCons<AreaCalculatorComponent, PathCons<u32, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    Shape,
    __Wildcard__,
> DelegateComponent<
    PathCons<AreaCalculatorComponent, PathCons<Scaled<Shape>, __Wildcard__>>,
> for App {
    type Delegate = ScaledArea;
}
impl<
    Shape,
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<AreaCalculatorComponent, PathCons<Scaled<Shape>, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ScaledArea: IsProviderFor<
        PathCons<AreaCalculatorComponent, PathCons<Scaled<Shape>, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<Symbol!("app"), PathCons<std::string::String, __Wildcard__>>,
> for App {
    type Delegate = TextArea;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<std::string::String, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    TextArea: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<std::string::String, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    'a,
    __Wildcard__,
> DelegateComponent<
    PathCons<Symbol!("app"), PathCons<Symbol!("names"), PathCons<&'a str, __Wildcard__>>>,
> for App {
    type Delegate = NameArea;
}
impl<
    'a,
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<
        Symbol!("app"),
        PathCons<Symbol!("names"), PathCons<&'a str, __Wildcard__>>,
    >,
    __Context__,
    __Params__,
> for App
where
    NameArea: IsProviderFor<
        PathCons<
            Symbol!("app"),
            PathCons<Symbol!("names"), PathCons<&'a str, __Wildcard__>>,
        >,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Hexagon, __Wildcard__>>> for App {
    type Delegate = HexagonArea;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Hexagon, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    HexagonArea: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Hexagon, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
pub struct ByMacro;
macro_rules! wire_path {
    ($context:ident, $shape:ident, $provider:ident) => {
        delegate_components! { $context { @ app.$shape .greeter : $provider } }
    };
}
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<
        Symbol!("app"),
        PathCons<Square, PathCons<Symbol!("greeter"), __Wildcard__>>,
    >,
> for ByMacro {
    type Delegate = MacroArea;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<
        Symbol!("app"),
        PathCons<Square, PathCons<Symbol!("greeter"), __Wildcard__>>,
    >,
    __Context__,
    __Params__,
> for ByMacro
where
    MacroArea: IsProviderFor<
        PathCons<
            Symbol!("app"),
            PathCons<Square, PathCons<Symbol!("greeter"), __Wildcard__>>,
        >,
        __Context__,
        __Params__,
    >,
{}
fn main() {}
