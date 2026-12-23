//! Folding the `help` facts of one cause reached by several routes.

use crate::diagnosis::leaf::{
    AssocTypeMismatch, Bound, CopiedFieldNotCopy, DataTraitUnimplemented, Field, FieldAlreadySet,
    FieldNotOptional, FieldsNotSet, Leaf, MissingRedirectWiring, MissingVariant, MissingWiring,
    NotAProvider, PartialLacksDataTrait, PayloadWithoutTrait, SourceWithoutErrorKind,
    WiringWithoutProviderFor,
};

impl Leaf {
    /// Fold the `help` facts of `other`, the same cause reached another way, into this leaf. A
    /// `help` that rests on one route's fact would not fix the other route.
    ///
    /// Precondition: `*self == *other`, which compares every field but the `help` facts.
    /// [`add_cause`](crate::diagnosis::CanMergeCauses::add_cause) finds the leaf by that equality
    /// before it folds.
    /// Postcondition: a fact that names something, such as a near miss, a type, a builder's step
    /// list, or an error's formatting trait, stays only when both routes name the same one, and is
    /// empty otherwise. A fact that confirms something, such as that adding the field fixes the
    /// cause, that a field's type is `Clone`, or that a payload is local, holds only when both
    /// routes confirm it.
    pub fn reconcile_fix(&mut self, other: &Leaf) {
        fn agree(mine: &mut Option<String>, theirs: &Option<String>) {
            if mine != theirs {
                *mine = None;
            }
        }
        match (self, other) {
            (
                Leaf::NotAProvider(NotAProvider { fix, .. }),
                Leaf::NotAProvider(NotAProvider { fix: theirs, .. }),
            ) => {
                if fix.adapters != theirs.adapters {
                    fix.adapters.clear();
                }
                if fix.provides != theirs.provides {
                    fix.provides.clear();
                }
                if fix.core != theirs.core {
                    fix.core = None;
                }
            }
            (Leaf::Field(Field { fix, .. }), Leaf::Field(Field { fix: theirs, .. })) => {
                fix.confirmed &= theirs.confirmed;
                agree(&mut fix.ty, &theirs.ty);
                agree(&mut fix.similar, &theirs.similar);
                agree(&mut fix.index_tag, &theirs.index_tag);
            }
            (
                Leaf::MissingRedirectWiring(MissingRedirectWiring { fix, .. }),
                Leaf::MissingRedirectWiring(MissingRedirectWiring { fix: theirs, .. }),
            ) => {
                agree(&mut fix.similar, &theirs.similar);
                if fix.segment != theirs.segment {
                    fix.segment = None;
                }
                agree(&mut fix.nil_payload.variant, &theirs.nil_payload.variant);
            }
            (
                Leaf::MissingWiring(MissingWiring { fix, .. }),
                Leaf::MissingWiring(MissingWiring { fix: theirs, .. }),
            ) => {
                agree(&mut fix.similar, &theirs.similar);
                if fix.routing != theirs.routing {
                    fix.routing = None;
                }
            }
            (
                Leaf::MissingVariant(MissingVariant { similar, .. }),
                Leaf::MissingVariant(MissingVariant {
                    similar: theirs, ..
                }),
            ) => agree(&mut similar.0, &theirs.0),
            (
                Leaf::DataTraitUnimplemented(DataTraitUnimplemented { derive, .. }),
                Leaf::DataTraitUnimplemented(DataTraitUnimplemented { derive: theirs, .. }),
            ) => agree(&mut derive.0, &theirs.0),
            (
                Leaf::WiringWithoutProviderFor(WiringWithoutProviderFor { delegate, .. }),
                Leaf::WiringWithoutProviderFor(WiringWithoutProviderFor {
                    delegate: theirs, ..
                }),
            ) => agree(&mut delegate.0, &theirs.0),
            (
                Leaf::FieldNotOptional(FieldNotOptional { convert: fix, .. }),
                Leaf::FieldNotOptional(FieldNotOptional {
                    convert: theirs, ..
                }),
            )
            | (
                Leaf::PartialLacksDataTrait(PartialLacksDataTrait {
                    replacement: fix, ..
                }),
                Leaf::PartialLacksDataTrait(PartialLacksDataTrait {
                    replacement: theirs,
                    ..
                }),
            ) if fix.0 != theirs.0 => fix.0 = None,
            (
                Leaf::FieldsNotSet(FieldsNotSet { steps, .. })
                | Leaf::FieldAlreadySet(FieldAlreadySet { steps, .. }),
                Leaf::FieldsNotSet(FieldsNotSet { steps: theirs, .. })
                | Leaf::FieldAlreadySet(FieldAlreadySet { steps: theirs, .. }),
            ) if steps.fields != theirs.fields || steps.before != theirs.before => {
                *steps = Default::default();
            }
            (
                Leaf::CopiedFieldNotCopy(CopiedFieldNotCopy { fix, .. }),
                Leaf::CopiedFieldNotCopy(CopiedFieldNotCopy { fix: theirs, .. }),
            ) => fix.clone &= theirs.clone,
            (
                Leaf::PayloadWithoutTrait(PayloadWithoutTrait { fix, .. }),
                Leaf::PayloadWithoutTrait(PayloadWithoutTrait { fix: theirs, .. }),
            ) => fix.local &= theirs.local,
            (
                Leaf::SourceWithoutErrorKind(SourceWithoutErrorKind { fix, .. }),
                Leaf::SourceWithoutErrorKind(SourceWithoutErrorKind { fix: theirs, .. }),
            ) => {
                fix.local &= theirs.local;
                if fix.format != theirs.format {
                    fix.format = None;
                }
                if fix.route != theirs.route {
                    fix.route = None;
                }
            }
            (
                Leaf::AssocTypeMismatch(AssocTypeMismatch { dispatch, .. }),
                Leaf::AssocTypeMismatch(AssocTypeMismatch {
                    dispatch: theirs, ..
                }),
            ) if dispatch.0 != theirs.0 => dispatch.0 = None,
            (Leaf::Bound(Bound { fix, .. }), Leaf::Bound(Bound { fix: theirs, .. }))
                if fix.0 != theirs.0 =>
            {
                fix.0 = None;
            }
            _ => {}
        }
    }
}
