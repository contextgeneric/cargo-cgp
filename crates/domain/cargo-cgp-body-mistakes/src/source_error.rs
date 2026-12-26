//! Deciding how a magic method comes to raise a foreign error.

use cargo_cgp_facts::{CanRenderTy, HasTyType};
use cgp::prelude::*;

use crate::{
    BodySite, CanListRaisedSources, CanNameLifetimes, HasBodySiteType, RaisedBy, SourceError,
    raise_bound_text,
};

/// The foreign error `source` at `site`, with how a magic method there can raise it.
///
/// A bound that the impl around `site` states for the type, by the trait that a magic method there
/// calls, declares it, on whatever type the bound is. One that borrows needs a bound over its
/// lifetimes otherwise, since rustc rejects a type without them at the call and in the attribute.
#[cgp_fn]
#[uses(CanListRaisedSources, DescribeUndeclaredSource)]
#[use_type(HasTyType.Ty, HasBodySiteType.{open BodySite})]
pub fn describe_source(&self, source: Ty, site: BodySite) -> SourceError {
    let is_declared = site.impl_did.is_some_and(|impl_did| {
        let declared = self.raised_sources(impl_did, site.takes_context);
        declared.contains(&source)
    });
    let undeclared = self.describe_undeclared_source(source, site);
    if is_declared {
        SourceError {
            raised_by: RaisedBy::DeclaredBound,
            ..undeclared
        }
    } else {
        undeclared
    }
}

/// The foreign error `source` at `site`, which no bound declares.
#[cgp_fn]
#[uses(CanNameLifetimes, CanRenderTy)]
#[use_type(HasTyType.Ty, HasBodySiteType.{open BodySite})]
pub fn describe_undeclared_source(&self, source: Ty, site: BodySite) -> SourceError {
    let raised_by = match self.with_named_lifetimes(source) {
        Some((lifetimes, named)) => RaisedBy::BoundOverLifetimes(raise_bound_text(
            &lifetimes,
            &self.render_ty(named),
            site.takes_context,
        )),
        None => RaisedBy::NamedType,
    };
    SourceError {
        ty: self.render_ty(source),
        raised_by,
    }
}
