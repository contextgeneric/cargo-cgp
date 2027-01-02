//! Telling a generic parameter, and a type that holds one, by the compiler's type.

use cargo_cgp_facts::{
    HasTyType, ParamRecognizer, ParamRecognizerComponent, TypeParamNamer, TypeParamNamerComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TypeVisitableExt as _};

/// Reads the kind and the flags of the compiler's type.
#[cgp_impl(new RecognizeParamByKind)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> ParamRecognizer {
    fn is_type_param(&self, ty: Ty) -> bool {
        matches!(ty.kind(), ty::Param(_))
    }

    fn holds_param(&self, ty: Ty) -> bool {
        ty.has_param()
    }
}

/// Reads the name off the compiler's type.
#[cgp_impl(new NameParamByKind)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> TypeParamNamer {
    fn type_param_name(&self, ty: Ty) -> Option<String> {
        match ty.kind() {
            ty::Param(param) => Some(param.name.to_string()),
            _ => None,
        }
    }
}
