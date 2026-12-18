//! A self-containing enum under argument dispatch, whose boxed payload's provider is generic over
//! the context.
//!
//! `EvalNegate` serves `Box<Expr>` for any context that can evaluate `Expr`, through `#[uses]`, so
//! `UseDispatch`'s bound for `Expr` asks for itself again and rustc overflows (`E0275`). The tool
//! names the loop, ``[CGP-E020] the wiring for the consumer trait `CanEvaluate<Expr>` on context `App` never resolves``,
//! and its help names `EvalNegate`. A provider written for the concrete context `App` dispatches
//! without the overflow.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E020

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Evaluator)]
#[derive_dispatch]
pub trait CanEvaluate<T> {
    fn evaluate(&self, #[dispatch] value: &T) -> i64;
}

#[derive(CgpData)]
pub enum Expr {
    Literal(Literal),
    Negate(Box<Expr>),
}

pub struct Literal(pub i64);

#[cgp_impl(new EvalLiteral)]
impl Evaluator<Literal> {
    fn evaluate(&self, value: &Literal) -> i64 {
        value.0
    }
}

#[cgp_impl(new EvalNegate)]
#[uses(CanEvaluate<Expr>)]
impl Evaluator<Box<Expr>> {
    fn evaluate(&self, value: &Box<Expr>) -> i64 {
        -self.evaluate(&**value)
    }
}

pub struct App;

delegate_components! {
    App {
        open EvaluatorComponent;

        @EvaluatorComponent.Literal: EvalLiteral,
        @EvaluatorComponent.Box<Expr>: EvalNegate,
        @EvaluatorComponent.Expr: UseDispatch,
    }
}

check_components! {
    App {
        EvaluatorComponent: Expr,
    }
}

fn main() {}
