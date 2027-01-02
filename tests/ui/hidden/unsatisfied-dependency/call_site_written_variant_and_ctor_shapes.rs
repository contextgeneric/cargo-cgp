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

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E104 CGP-E110

use cgp::core::error::ErrorTypeProviderComponent;
use cgp::extra::handler::{CanHandle, Handler, HandlerComponent};
use cgp::prelude::*;

/// A conditional program that runs its inner `Cond` on the first component of a tuple input.
pub struct Branch<Cond>(pub PhantomData<Cond>);

/// Inner program marker: read the context's `name`.
pub struct ReadName;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

/// Interpreter for `ReadName`: reads the context's `name` field: the buried root cause.
#[async_trait]
#[cgp_impl(new HandleReadName)]
#[use_type(HasErrorType.Error)]
impl<Input> Handler<ReadName, Input>
where
    Self: HasName,
    Input: Send,
{
    type Output = String;

    async fn handle(&self, _tag: PhantomData<ReadName>, _input: Input) -> Result<String, Error> {
        Ok(self.name().to_owned())
    }
}

/// Interpreter for `Branch<Cond>`: destructures its input as a 2-tuple and runs `Cond` on the first
/// component. Its input *shape* is a tuple, so a call that does not type that tuple must still have
/// its structure recovered for this impl to match.
#[async_trait]
#[cgp_impl(new HandleBranch)]
#[use_type(HasErrorType.Error)]
impl<Cond, CondInput, Rest> Handler<Branch<Cond>, (CondInput, Rest)>
where
    Self: CanHandle<Cond, CondInput, Output = String>,
    Rest: Send,
{
    type Output = String;

    async fn handle(
        &self,
        _tag: PhantomData<Branch<Cond>>,
        (cond_input, _rest): (CondInput, Rest),
    ) -> Result<String, Error> {
        self.handle(PhantomData::<Cond>, cond_input).await
    }
}

cgp_namespace! {
    new MyNamespace: DefaultNamespace {
        @cgp.core.error.ErrorTypeProviderComponent:
            UseType<String>,

        @cgp.extra.handler.HandlerComponent.<Cond> Branch<Cond>:
            HandleBranch,

        @cgp.extra.handler.HandlerComponent.ReadName:
            HandleReadName,
    }
}

#[derive(HasField)]
pub struct App {
    // No `name` field: `HandleReadName`'s `Self: HasName` dependency cannot be met.
}

delegate_components! {
    App {
        namespace MyNamespace;
    }
}

pub enum Mode {
    Fast,
}

pub struct Wrapper(pub u32);

async fn run_app(app: &App) -> Result<(), String> {
    // Every element of the input writes its own type: a unit variant, a signed literal, and a
    // non-generic tuple-struct constructor's call.
    app.handle(
        PhantomData::<Branch<ReadName>>,
        ((Mode::Fast, 1i32), (Wrapper(3), 1i64)),
    )
    .await?;
    Ok(())
}

fn main() {
    let _ = run_app;
}
