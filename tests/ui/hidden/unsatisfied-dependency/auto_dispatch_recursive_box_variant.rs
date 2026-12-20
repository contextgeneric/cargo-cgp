//! A recursive enum under `#[cgp_auto_dispatch]`, whose variant holds `Box<Expr>`.
//!
//! The variant `Neg`'s payload is `Box<Expr>`, which does not implement `CanEval`. The tool leads
//! with ``[CGP-E003] the trait bound `Box<Expr>: CanEval` is not satisfied``, through the walk's
//! step for `Neg`, without a help; an impl for `Box<Expr>` compiles, since `Box` is a fundamental
//! type.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E105 CGP-E117

use cgp::prelude::*;
pub struct Lit(pub i64);
impl CanEval for Lit {
    fn eval(&self) -> i64 {
        self.0
    }
}
#[cgp_auto_dispatch]
pub trait CanEval {
    fn eval(&self) -> i64;
}
#[derive(CgpData)]
pub enum Expr {
    Lit(Lit),
    Neg(Box<Expr>),
}
fn main() {
    let _ = Expr::Neg(Box::new(Expr::Lit(Lit(1)))).eval();
}
