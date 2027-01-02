//! The wording of every class of mistake, whether or not a context has its helps.
//!
//! The checks here run when the target compiles. A new class joins both lists by hand. Its
//! providers register themselves, so the lists show one that is not registered.

use cargo_cgp_body_mistakes::{
    LogFieldNotLogValue, QuestionMarkOnForeignError, UntypedRaise, WrapForeignError,
};
use cargo_cgp_builder_mistakes::CompositeStepOutOfOrder;
use cargo_cgp_check_tables::{
    CheckAtUnitParameters, CheckMistake, CheckOfNonComponent, DuplicateCheck, DuplicateCheckTrait,
};
use cargo_cgp_dispatch_overlaps::AutoDispatchOverlap;
use cargo_cgp_entry_generics::{
    EntryMistake, EntryParametersNotInKey, GenericDefaultImpl, LoopKeyWithoutVariable,
};
use cargo_cgp_getters::GetterReturnsNonCopy;
use cargo_cgp_module_types::{ModuleTypeNotOpen, ModuleTypeWithoutContext};
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent};
use cargo_cgp_trait_misuse::{
    CgpImplMisuse, ConsumerTraitInProviderBound, ConsumerTraitInProviderImpl, NonCgpTraitInCgpImpl,
    ProviderImplWithoutMacro, ProviderTraitInUses,
};
use cargo_cgp_undeclared_requirements::{UndeclaredRequirement, UnimportedAbstractType};
use cargo_cgp_undeclared_traits::{MissingUseProvider, UndeclaredTrait};
use cargo_cgp_wiring_conflicts::{
    DuplicateRedirect, DuplicateWiring, MultipleNamespaces, OrphanConflict, OverlappingWiring,
    RedirectCollision, WiringConflict,
};
use cargo_cgp_wiring_names::{
    CgpImplProviderNotDeclared, ComponentNotImported, ComponentNotInModule, ComponentPrivate,
    ConsumerTraitAsKey, DerivedComponentName, KeyNamesNoComponent, MisspelledKey,
    MisspelledTypeName, PathTypeNotDeclared, ProviderNotDeclared, StatementOnOtherKey,
    TypeNotImported, UnresolvedWiringName,
};
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;

/// A context with the plans of the classes and without their helps.
pub struct PlansAlone;

delegate_components! {
    PlansAlone {
        ClassPlannerComponent: SharedWordings,
    }
}

// Property: the plan of each class needs no provider of helps, and a plan holds none. So a context
//   whose helps are others, or none, gives each class the same header and notes.
check_components! {
    PlansAlone {
        ClassPlannerComponent: [
            DuplicateWiring,
            OverlappingWiring,
            MultipleNamespaces,
            RedirectCollision,
            DuplicateRedirect,
            OrphanConflict,
            AutoDispatchOverlap,
            DuplicateCheck,
            DuplicateCheckTrait,
            CheckAtUnitParameters,
            CheckOfNonComponent,
            LoopKeyWithoutVariable,
            GenericDefaultImpl,
            EntryParametersNotInKey,
            UndeclaredTrait,
            CompositeStepOutOfOrder,
            QuestionMarkOnForeignError,
            UntypedRaise,
            WrapForeignError,
            LogFieldNotLogValue,
            ModuleTypeNotOpen,
            ModuleTypeWithoutContext,
            GetterReturnsNonCopy,
            MissingUseProvider,
            ConsumerTraitInProviderImpl,
            NonCgpTraitInCgpImpl,
            ConsumerTraitInProviderBound,
            ProviderTraitInUses,
            ProviderImplWithoutMacro,
            UnimportedAbstractType,
            UndeclaredRequirement,
            ConsumerTraitAsKey,
            StatementOnOtherKey,
            ComponentNotImported,
            ComponentNotInModule,
            ComponentPrivate,
            DerivedComponentName,
            KeyNamesNoComponent,
            MisspelledKey,
            TypeNotImported,
            MisspelledTypeName,
            ProviderNotDeclared,
            CgpImplProviderNotDeclared,
            PathTypeNotDeclared,
            WiringConflict,
            CheckMistake,
            EntryMistake,
            CgpImplMisuse,
            UnresolvedWiringName,
        ],
    }
}

/// A context with the helps of the classes and without their plans.
pub struct HelpsAlone;

delegate_components! {
    HelpsAlone {
        ClassHelperComponent: SharedWordings,
    }
}

// Property: each class has a provider of helps, which needs no plan.
check_components! {
    HelpsAlone {
        ClassHelperComponent: [
            DuplicateWiring,
            OverlappingWiring,
            MultipleNamespaces,
            RedirectCollision,
            DuplicateRedirect,
            OrphanConflict,
            AutoDispatchOverlap,
            DuplicateCheck,
            DuplicateCheckTrait,
            CheckAtUnitParameters,
            CheckOfNonComponent,
            LoopKeyWithoutVariable,
            GenericDefaultImpl,
            EntryParametersNotInKey,
            UndeclaredTrait,
            CompositeStepOutOfOrder,
            QuestionMarkOnForeignError,
            UntypedRaise,
            WrapForeignError,
            LogFieldNotLogValue,
            ModuleTypeNotOpen,
            ModuleTypeWithoutContext,
            GetterReturnsNonCopy,
            MissingUseProvider,
            ConsumerTraitInProviderImpl,
            NonCgpTraitInCgpImpl,
            ConsumerTraitInProviderBound,
            ProviderTraitInUses,
            ProviderImplWithoutMacro,
            UnimportedAbstractType,
            UndeclaredRequirement,
            ConsumerTraitAsKey,
            StatementOnOtherKey,
            ComponentNotImported,
            ComponentNotInModule,
            ComponentPrivate,
            DerivedComponentName,
            KeyNamesNoComponent,
            MisspelledKey,
            TypeNotImported,
            MisspelledTypeName,
            ProviderNotDeclared,
            CgpImplProviderNotDeclared,
            PathTypeNotDeclared,
            WiringConflict,
            CheckMistake,
            EntryMistake,
            CgpImplMisuse,
            UnresolvedWiringName,
        ],
    }
}
