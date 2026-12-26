//! Writing a bound with the names that a declaration of it needs.

use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{
    self, BoundVariableKind, List, Region, Ty, TyCtxt, TyKind, TypeFoldable as _, TypeFolder,
    TypeSuperFoldable as _,
};
use rustc_span::{Symbol, kw};

/// `bound` with each type that a trimmed printing would write too short replaced by a parameter
/// whose name is the whole text. `context` reads as `Self`.
///
/// `with_forced_trimmed_paths!` leaves out the lifetime of a reference and of a trait object, and
/// the `for<'a>` of a function pointer. A lifetime without a name stays left out, and so does one
/// that a trait object binds itself, as in `dyn for<'a> Fn(&'a u8)`.
///
/// Precondition: the result is printed and not used as a type.
pub fn as_declared<'tcx>(
    tcx: TyCtxt<'tcx>,
    bound: ty::TraitRef<'tcx>,
    context: Ty<'tcx>,
) -> ty::TraitRef<'tcx> {
    bound.fold_with(&mut WriteLifetimes {
        tcx,
        context,
        binders: Vec::new(),
        is_function: false,
    })
}

/// The `for<'a, 'b> ` that binds the lifetimes with a name among `bound_vars`, or an empty text
/// without one.
pub fn every_lifetime<'tcx>(
    tcx: TyCtxt<'tcx>,
    bound_vars: &'tcx List<BoundVariableKind<'tcx>>,
) -> String {
    let named = bound_vars.iter().filter_map(|var| match var {
        BoundVariableKind::Region(kind) => kind.get_name(tcx),
        _ => None,
    });
    let names: Vec<String> = named.map(|name| name.to_string()).collect();
    if names.is_empty() {
        return String::new();
    }
    format!("for<{}> ", names.join(", "))
}

/// The folder of [`as_declared`].
struct WriteLifetimes<'tcx> {
    tcx: TyCtxt<'tcx>,
    context: Ty<'tcx>,
    /// For each binder around the current type, inside the bound, whether its `for<…>` is written.
    binders: Vec<bool>,
    /// Whether the next binder is that of a function pointer, whose `for<…>` is written.
    is_function: bool,
}

impl<'tcx> WriteLifetimes<'tcx> {
    /// The type that prints as `text`.
    fn written(&self, text: &str) -> Ty<'tcx> {
        Ty::new_param(self.tcx, 0, Symbol::intern(text))
    }

    /// The name of `region`, when the text around it declares that name.
    fn name_of(&self, region: Region<'tcx>) -> Option<Symbol> {
        if let ty::ReBound(ty::BoundVarIndexKind::Bound(index), _) = region.kind()
            && let Some(inside) = self.binders.len().checked_sub(index.as_usize() + 1)
            && !self.binders[inside]
        {
            return None;
        }
        region.get_name(self.tcx)
    }
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for WriteLifetimes<'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_binder<T>(&mut self, bound: ty::Binder<'tcx, T>) -> ty::Binder<'tcx, T>
    where
        T: ty::TypeFoldable<TyCtxt<'tcx>>,
    {
        let is_function = std::mem::take(&mut self.is_function);
        self.binders.push(is_function);
        let folded = bound.super_fold_with(self);
        self.binders.pop();
        folded
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        if ty == self.context {
            return Ty::new_param(self.tcx, 0, kw::SelfUpper);
        }
        self.is_function = matches!(ty.kind(), TyKind::FnPtr(..));
        let folded = ty.super_fold_with(self);
        let text = |ty: Ty<'tcx>| with_forced_trimmed_paths!(ty.to_string());
        match (ty.kind(), folded.kind()) {
            (TyKind::Ref(region, of, _), TyKind::Ref(_, inner, mutability)) => {
                let Some(name) = self.name_of(region) else {
                    return folded;
                };
                let mut inner = text(inner);
                // Without a lifetime, a trait object takes that of the reference.
                if let TyKind::Dynamic(_, held) = of.kind()
                    && held.is_static()
                    && !region.is_static()
                {
                    inner = format!("({inner} + 'static)");
                }
                self.written(&format!("&{name} {}{inner}", mutability.prefix_str()))
            }
            (TyKind::Dynamic(_, region), _) if !region.is_static() => match self.name_of(region) {
                Some(name) => self.written(&format!("({} + {name})", text(folded))),
                None => folded,
            },
            (TyKind::FnPtr(signature, _), _) => {
                let every_lifetime = every_lifetime(self.tcx, signature.bound_vars());
                if every_lifetime.is_empty() {
                    return folded;
                }
                self.written(&format!("{every_lifetime}{}", text(folded)))
            }
            _ => folded,
        }
    }
}
