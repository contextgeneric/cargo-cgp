//! Reading from the compiler what the decisions on an entry's generic parameters ask.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/entry-generics.md`.

use cargo_cgp_entry_generics::{
    EntryTrait, EntryTraitReader, EntryTraitReaderComponent, HasParamBoundType, HasParamImplType,
    ImplParam, ImplParamLister, ImplParamListerComponent, NamedParamLister,
    NamedParamListerComponent, OwnNameNamespaceDescriber, OwnNameNamespaceDescriberComponent,
    ParamBinding, ParamBound, ParamBoundLister, ParamBoundListerComponent, ParamImpl,
    ParamImplLister, ParamImplListerComponent, ParamKind, ParamReplacer, ParamReplacerComponent,
    StatementTypeReader, StatementTypeReaderComponent,
};
use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cargo_cgp_item_names::{
    CGP_COMPONENT_CRATE, CGP_TYPE_CRATE, DELEGATE_COMPONENT_TRAIT, IS_PROVIDER_FOR_TRAIT,
    USE_TYPE_TYPE,
};
use cargo_cgp_rustc_handle::{HasTcx, byte_range, is_cgp_item};
use cargo_cgp_rustc_impls::impls_declaring_param_at;
use cargo_cgp_rustc_keys::render_lookup_trait;
use cargo_cgp_rustc_wiring_entries::{impl_delegate_type, key_of_statement};
use cgp::prelude::*;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, GenericArg, GenericArgKind, GenericParamDefKind, Ty, TyCtxt};
use rustc_span::Span;
use rustc_span::def_id::DefId;

/// Lists the impls by a scan of the crate's, as [`impls_declaring_param_at`] does, and puts those
/// first whose parameter has the expansion of the span. The tokens that a `macro_rules!` macro
/// writes carry the call that they come from, also through a macro of CGP's.
#[cgp_impl(new ListImplsDeclaringParam)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasSpanType.{Span = Span},
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasParamImplType.{open ParamImpl},
)]
impl<'tcx> ParamImplLister {
    fn impls_with_param_at(&self, span: Span) -> Vec<ParamImpl> {
        let tcx = self.tcx();
        let mut declaring: Vec<_> = impls_declaring_param_at(tcx, span).collect();
        declaring.sort_by_key(|(_, param, _)| tcx.def_span(param.def_id).ctxt() != span.ctxt());
        declaring
            .into_iter()
            .map(|(impl_did, param, trait_ref)| ParamImpl {
                impl_did,
                trait_did: trait_ref.def_id,
                self_ty: trait_ref.self_ty(),
                first_arg: trait_ref.args.types().nth(1),
                header_params: trait_ref.args.iter().flat_map(param_indices).collect(),
                param: impl_param(tcx, param),
            })
            .collect()
    }
}

/// Reads the bounds off the impl's clauses.
#[cgp_impl(new ReadParamBounds)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasParamBoundType.{open ParamBound})]
impl<'tcx> ParamBoundLister {
    fn param_bounds(&self, impl_did: DefId) -> Vec<ParamBound> {
        self.tcx()
            .clauses_of(impl_did)
            .clauses
            .iter()
            .filter_map(|(clause, _)| clause.as_trait_clause())
            .map(|bound| bound.skip_binder())
            .filter_map(|bound| match bound.self_ty().kind() {
                ty::Param(param) => Some(ParamBound {
                    param: param.index,
                    name: param.name.to_string(),
                    trait_did: bound.def_id(),
                }),
                _ => None,
            })
            .collect()
    }
}

/// Reads the parameters off the impl's generics, and the bounds off its clauses.
#[cgp_impl(new ReadImplGenerics)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> ImplParamLister {
    fn impl_params(&self, impl_did: DefId) -> Vec<ImplParam> {
        let tcx = self.tcx();
        let generics = tcx.generics_of(impl_did);
        generics
            .own_params
            .iter()
            .map(|param| impl_param(tcx, param))
            .collect()
    }

    fn param_bindings(&self, impl_did: DefId) -> Vec<ParamBinding> {
        let tcx = self.tcx();
        let own = tcx
            .impl_trait_ref(impl_did)
            .instantiate_identity()
            .skip_norm_wip();
        tcx.clauses_of(impl_did)
            .clauses
            .iter()
            .filter_map(|(clause, _)| clause.as_projection_clause())
            .map(|projection| projection.skip_binder())
            .filter(|projection| projection.projection_term.trait_ref(tcx) != own)
            .map(|projection| ParamBinding {
                inputs: projection
                    .projection_term
                    .args
                    .iter()
                    .flat_map(param_indices)
                    .collect(),
                outputs: param_indices(projection.term.into()),
            })
            .collect()
    }
}

/// Walks the type for its parameters.
#[cgp_impl(new WalkForParams)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> NamedParamLister {
    fn params_named_in(&self, ty: Ty) -> Vec<u32> {
        param_indices(ty.into())
    }
}

/// Instantiates the type with the impl's own parameters, apart from the one.
#[cgp_impl(new InstantiateParam)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> ParamReplacer {
    fn replace_param(&self, ty: Ty, impl_did: DefId, param: u32, value: Ty) -> Ty {
        let tcx = self.tcx();
        let args = ty::GenericArgs::for_item(tcx, impl_did, |def, _| {
            if def.index == param {
                value.into()
            } else {
                tcx.mk_param_from_def(def)
            }
        });
        ty::EarlyBinder::bind(tcx, ty)
            .instantiate(tcx, args)
            .skip_norm_wip()
    }
}

/// Compares the trait's name and the crate that defines it.
#[cgp_impl(new RecognizeEntryTraits)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> EntryTraitReader {
    fn entry_trait(&self, trait_did: DefId) -> Option<EntryTrait> {
        let is_trait = |name| is_cgp_item(self.tcx(), trait_did, name, CGP_COMPONENT_CRATE);
        if is_trait(DELEGATE_COMPONENT_TRAIT) {
            Some(EntryTrait::Table)
        } else if is_trait(IS_PROVIDER_FOR_TRAIT) {
            Some(EntryTrait::Marker)
        } else {
            None
        }
    }
}

/// Describes the trait of the impl as [`render_lookup_trait`] does, under
/// `with_forced_trimmed_paths!`, which needs no map of the shortest paths.
#[cgp_impl(new DescribeLookupTraitTrimmed)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> OwnNameNamespaceDescriber {
    fn describe_namespace_by_own_name(&self, impl_did: DefId) -> String {
        with_forced_trimmed_paths!(render_lookup_trait(self.tcx(), impl_did))
    }
}

/// The parameter `param` as a decision reads it.
fn impl_param(tcx: TyCtxt<'_>, param: &ty::GenericParamDef) -> ImplParam {
    ImplParam {
        index: param.index,
        name: param.name.to_string(),
        range: byte_range(tcx.def_span(param.def_id)),
        kind: match param.kind {
            GenericParamDefKind::Type { .. } => ParamKind::Type,
            GenericParamDefKind::Const { .. } => ParamKind::Const,
            GenericParamDefKind::Lifetime => ParamKind::Lifetime,
        },
    }
}

/// The indices of the parameters `arg` names, at any depth, each once, since the compiler's walk
/// passes over a part that it has seen. A lifetime that a `for<'x>` binds is none.
fn param_indices(arg: GenericArg<'_>) -> Vec<u32> {
    arg.walk()
        .filter_map(|inner| match inner.kind() {
            GenericArgKind::Type(ty) => match ty.kind() {
                ty::Param(param) => Some(param.index),
                _ => None,
            },
            GenericArgKind::Const(ct) => match ct.kind() {
                ty::ConstKind::Param(param) => Some(param.index),
                _ => None,
            },
            GenericArgKind::Lifetime(lifetime) => match lifetime.kind() {
                ty::ReEarlyParam(param) => Some(param.index),
                _ => None,
            },
        })
        .collect()
}

/// Reads the argument of `UseType` off an impl with the bound that a statement writes, as
/// [`key_of_statement`] finds it.
#[cgp_impl(new ReadUseTypeOfStatement)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> StatementTypeReader {
    fn statement_type(&self, impl_did: DefId) -> Option<Ty> {
        let tcx = self.tcx();
        key_of_statement(tcx, impl_did.as_local()?)?;
        match impl_delegate_type(tcx, impl_did)?.kind() {
            ty::Adt(provider, args)
                if is_cgp_item(tcx, provider.did(), USE_TYPE_TYPE, CGP_TYPE_CRATE) =>
            {
                Some(args.type_at(0))
            }
            _ => None,
        }
    }
}
