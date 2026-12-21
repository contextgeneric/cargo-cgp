#![feature(prelude_import)]
//! A handler call whose tuple input holds a unit variant, signed literals, and a tuple-struct
//! constructor's call.
//!
//! `HandleBranch` matches its input on the tuple's shape, which the call-site anchor reads with
//! each element's written type. `expr_written_ty` reads `Mode::Fast` as a unit variant, `1i32` and
//! `1i64` as signed literals, and `Wrapper(3)` through the constructor's declared output. `App`
//! lacks the `name` field that `HandleReadName` reads through `HasName`. The tool leads with
//! ``[CGP-E001] missing field `name` on `App` ``, and its tree gives the input as
//! `((Mode, i32), (Wrapper, i64))`. `call_site_written_shapes` covers the other written shapes.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::extra::handler::{CanHandle, Handler, HandlerComponent};
use cgp::prelude::*;
/// A conditional program that runs its inner `Cond` on the first component of a tuple input.
pub struct Branch<Cond>(pub PhantomData<Cond>);
/// Inner program marker: read the context's `name`.
pub struct ReadName;
pub trait HasName {
    fn name(&self) -> &str;
}
impl<__Context__> HasName for __Context__
where
    __Context__: HasField<Symbol!("name"), Value = String>,
{
    fn name(&self) -> &str {
        ::core::convert::AsRef::as_ref(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        )
    }
}
/// Interpreter for `ReadName`: reads the context's `name` field: the buried root cause.
impl<__Context__, Input> Handler<__Context__, ReadName, Input> for HandleReadName
where
    __Context__: HasName,
    Input: Send,
    __Context__: HasErrorType,
{
    type Output = String;
    async fn handle(
        __context__: &__Context__,
        _tag: PhantomData<ReadName>,
        _input: Input,
    ) -> Result<String, <__Context__ as HasErrorType>::Error> {
        Ok(__context__.name().to_owned())
    }
}
impl<__Context__, Input> IsProviderFor<HandlerComponent, __Context__, (ReadName, Input)>
for HandleReadName
where
    __Context__: HasName,
    Input: Send,
    __Context__: HasErrorType,
{}
///Provider `HandleReadName` for [`Handler`].
pub struct HandleReadName;
/// Interpreter for `Branch<Cond>`: destructures its input as a 2-tuple and runs `Cond` on the first
/// component. Its input *shape* is a tuple, so a call that does not type that tuple must still have
/// its structure recovered for this impl to match.
impl<
    __Context__,
    Cond,
    CondInput,
    Rest,
> Handler<__Context__, Branch<Cond>, (CondInput, Rest)> for HandleBranch
where
    __Context__: CanHandle<Cond, CondInput, Output = String>,
    Rest: Send,
    __Context__: HasErrorType,
{
    type Output = String;
    async fn handle(
        __context__: &__Context__,
        _tag: PhantomData<Branch<Cond>>,
        (cond_input, _rest): (CondInput, Rest),
    ) -> Result<String, <__Context__ as HasErrorType>::Error> {
        __context__.handle(PhantomData::<Cond>, cond_input).await
    }
}
impl<
    __Context__,
    Cond,
    CondInput,
    Rest,
> IsProviderFor<HandlerComponent, __Context__, (Branch<Cond>, (CondInput, Rest))>
for HandleBranch
where
    __Context__: CanHandle<Cond, CondInput, Output = String>,
    Rest: Send,
    __Context__: HasErrorType,
{}
///Provider `HandleBranch` for [`Handler`].
pub struct HandleBranch;
///Wiring table for the `MyNamespace` namespace.
pub struct __MyNamespaceComponents;
///The `MyNamespace` namespace's wiring table.
pub trait MyNamespace<__Table__> {
    ///The provider table the `MyNamespace` namespace delegates to.
    type Delegate;
}
impl<__Table__, __Key__, __Value__> MyNamespace<__Table__> for __Key__
where
    __Key__: DefaultNamespace<__MyNamespaceComponents>,
    __Key__: DefaultNamespace<__Table__, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<__Table__, __Wildcard__> MyNamespace<__Table__>
for PathCons<
    Symbol!("cgp"),
    PathCons<
        Symbol!("core"),
        PathCons<Symbol!("error"), PathCons<ErrorTypeProviderComponent, __Wildcard__>>,
    >,
> {
    type Delegate = UseType<String>;
}
impl<__Table__, Cond, __Wildcard__> MyNamespace<__Table__>
for PathCons<
    Symbol!("cgp"),
    PathCons<
        Symbol!("extra"),
        PathCons<
            Symbol!("handler"),
            PathCons<HandlerComponent, PathCons<Branch<Cond>, __Wildcard__>>,
        >,
    >,
> {
    type Delegate = HandleBranch;
}
impl<__Table__, __Wildcard__> MyNamespace<__Table__>
for PathCons<
    Symbol!("cgp"),
    PathCons<
        Symbol!("extra"),
        PathCons<
            Symbol!("handler"),
            PathCons<HandlerComponent, PathCons<ReadName, __Wildcard__>>,
        >,
    >,
> {
    type Delegate = HandleReadName;
}
pub struct App {}
impl<__Key__, __Value__> DelegateComponent<__Key__> for App
where
    __Key__: MyNamespace<App, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for App
where
    __Key__: MyNamespace<App, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
pub enum Mode {
    Fast,
}
pub struct Wrapper(pub u32);
async fn run_app(app: &App) -> Result<(), String> {
    app.handle(PhantomData::<Branch<ReadName>>, ((Mode::Fast, 1i32), (Wrapper(3), 1i64)))
        .await?;
    Ok(())
}
fn main() {
    let _ = run_app;
}
