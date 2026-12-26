//! Reading from the compiler what the decision on a rejected derive asks.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/rejected-derives.md`.

use cargo_cgp_facts::HasSpanType;
use cargo_cgp_rejected_derives::{
    HasLocalEnumType, LocalEnum, LocalEnumLister, LocalEnumListerComponent,
};
use cargo_cgp_rustc_handle::HasTcx;
use cgp::prelude::*;
use rustc_hir::def::DefKind;
use rustc_span::Span;

/// Lists the enums by a scan of the crate's definitions. The compiler's span of a variant ends with
/// its name, or is the whole variant when the name comes from another place than the rest. The path
/// of an enum is printed as the path of a type in a message is.
#[cgp_impl(new ScanLocalEnums)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasSpanType.{Span = Span},
    HasLocalEnumType.{open LocalEnum},
)]
impl<'tcx> LocalEnumLister {
    fn local_enums(&self) -> Vec<LocalEnum> {
        let tcx = self.tcx();
        tcx.hir_crate_items(())
            .definitions()
            .filter(|&local| tcx.def_kind(local) == DefKind::Enum)
            .map(|local| local.to_def_id())
            .map(|enum_did| LocalEnum {
                path: tcx.def_path_str(enum_did),
                variant_names: tcx
                    .adt_def(enum_did)
                    .variants()
                    .iter()
                    .map(|variant| tcx.def_span(variant.def_id))
                    .collect(),
            })
            .collect()
    }
}
