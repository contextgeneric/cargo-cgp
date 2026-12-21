//! The causes a dependency chain bottoms out on.

use crate::diagnosis::leaf::{
    AdapterFix, BoundFix, CopiedFieldFix, CoreProviderFix, DeriveFix, DispatchMismatchFix,
    EntryFix, ErrorKindFix, FieldFix, FieldIssue, KeySegmentFix, MethodFix, NearMiss,
    NilPayloadFix, PayloadFix, ProvidesFix, RoutingFix, StepsFix,
};
use crate::diagnosis::node::PartialKind;

/// What a resolved dependency chain bottoms out on: the actual root cause the tree leads to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Leaf {
    /// A `HasField` bound the wiring needs. The emitter renders this as a clean, tree-first
    /// diagnostic of its own, with a lead worded by the [`FieldIssue`] and a derive `help`.
    Field {
        /// The field name, decoded from its `Symbol!`, e.g. `height`.
        name: String,
        /// The struct the `HasField` bound lands on: the type that must carry (or derive) the
        /// field. Usually the checked context, but a nested getter can make it another type.
        owner: String,
        /// Whether the field is genuinely missing, present-but-underived, or behind a `Deref`.
        issue: FieldIssue,
        /// What the field's `help`s can name: whether adding it is confirmed to fix the cause, its
        /// type, and a similar field. It is not part of the leaf's identity (see [`FieldFix`]).
        fix: FieldFix,
    },
    /// A field that is present but carries the wrong type. The trait bound holds, and only the
    /// `Value` projection fails: `<owner as HasField<name>>::Value == expected`, or the same on an
    /// owned `#[implicit]` read's `ValueGetter`. The emitter words this as a `[CGP-E004]` main
    /// message of its own.
    FieldTypeMismatch {
        /// The field name, decoded from its `Symbol!`, e.g. `height`.
        name: String,
        /// The struct that carries the field, e.g. `Rectangle`.
        owner: String,
        /// The type the wiring requires the field to have, taken from the failing projection's
        /// right-hand side and rendered *un-normalized*, e.g. `f64` or
        /// `Pool<<App as HasDbType>::Db>`. Keeping the projection is deliberate: it names where the
        /// requirement comes from, so a reader is pointed at the wiring rather than left wondering
        /// why a type they never wrote is demanded of them.
        expected: String,
        /// What `expected` normalizes to, when normalizing changes it and reduces to a concrete
        /// type: `Some("Pool<Postgres>")` for `Pool<<App as HasDbType>::Db>`, and `None` for an
        /// `expected` that is already concrete or does not reduce. The un-normalized form alone
        /// says where the requirement comes from but not what it currently resolves to, and the two
        /// things in conflict are then never put side by side, so both are carried.
        expected_normalized: Option<String>,
        /// The type the field actually has, queried from the struct by `DefId`, e.g. `i32`.
        actual: String,
    },
    /// Several fields of one struct, each present but with no `HasField` implementation: the
    /// coalesced form of two or more [`Leaf::Field`] causes whose issue is [`FieldIssue::Present`]
    /// on the same owner. `#[derive(HasField)]` derives an impl for *every* field, so several
    /// underived fields on one struct are one mistake with one fix (the missing derive), and
    /// reporting them as separate root causes would overstate the work. Built by
    /// [`coalesce_underived_fields`](crate::diagnosis::coalesce_underived_fields), never by the
    /// driver's classifier directly; the merged cause's tree still branches to the per-field
    /// leaves, so each field stays visible in the chain.
    UnderivedFields {
        /// The field names with no `HasField` impl, in first-seen order, e.g.
        /// `["height", "width"]`.
        names: Vec<String>,
        /// The struct that carries the fields but not the derive, e.g. `Rectangle`.
        owner: String,
    },
    /// A component the wiring needs but the context does not delegate at all: the
    /// `DelegateComponent<Marker>` bound has no impl, so no provider is chosen for it. Parallel
    /// to a genuinely missing field, but the fix is to wire the component rather than add a
    /// field. The emitter renders this as a tree-first diagnostic of its own, with a lead naming
    /// the component to wire.
    MissingWiring {
        /// The component marker the context does not wire, e.g. `BarProviderComponent`: the name
        /// the programmer writes on the left of a `delegate_components!` entry to fix it.
        component: String,
        /// The context that must wire the component, e.g. `App`.
        owner: String,
        /// A key the context wires that is a likely slip of this one, for a `help`.
        similar: NearMiss,
        /// The statement the context's wiring lacks when no lookup reaches the entries it wires for
        /// the component, for a `help`.
        routing: RoutingFix,
    },
    /// A non-context delegation table that has no entry for a key it is asked to resolve. The owner
    /// is a *provider* that delegates: an [aggregate
    /// provider](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/concepts/aggregate-providers.md)
    /// missing a component wiring, or a
    /// [`UseDelegate`](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/reference/providers/use_delegate.md)
    /// / `UseInputDelegate` dispatch table missing a branch for the type it dispatches on (a `Code`
    /// fragment or an `Input` value's type). Parallel to [`Leaf::MissingWiring`], but the owner is
    /// a provider table rather than the context: the fix is to add the entry to *that provider's*
    /// table (or feed the stage a type the table already covers), not to wire a component on the
    /// context.
    MissingDispatchEntry {
        /// The key with no entry: a component marker (`BarProviderComponent`) for an aggregate
        /// provider, a redirect path (`@HandlerComponent.Code.Input`) for an aggregate provider
        /// that opens its own components, or a dispatched-on type (`GenericArray<u8, U32>`) for a
        /// `UseDelegate` / `UseInputDelegate` table.
        key: String,
        /// The provider table that lacks the entry, e.g. `CommonProvider` or
        /// `ToTokioAsyncReadHandlers`.
        table: String,
    },
    /// A type wired where a *provider* was expected that does not implement the provider trait at
    /// all. A higher-order provider's inner slot (or any wiring position that expects a provider)
    /// is filled with a type that has no impl of the provider trait, such as a request type wired
    /// where a handler provider belongs. Distinct from [`Leaf::MissingDispatchEntry`]: the owner is
    /// not a delegation table missing one key, it is simply not a provider, so the fix is to use an
    /// actual provider (e.g. wrap it in the endpoint handler), not to add a wiring entry.
    NotAProvider {
        /// The type wired where a provider was expected, e.g. `QueryBalanceRequest`.
        provider: String,
        /// The provider trait it fails to implement, e.g. `ApiHandler`.
        provider_trait: String,
        /// The adapter types that make it a provider of the trait, for the `help`. Not part of the
        /// leaf's identity.
        adapter: AdapterFix,
        /// The other components the wired type is a provider of, for the `help`. Not part of the
        /// leaf's identity.
        provides: ProvidesFix,
        /// The CGP core provider that serves the slot where the wired one cannot, for the `help`.
        /// Not part of the leaf's identity.
        core: CoreProviderFix,
    },
    /// A provider that implements the provider trait, but not for the context or the component
    /// arguments the wiring uses it with: a provider written for one context and wired on another,
    /// or a pipeline stage whose input type is not the type the stage before it produces. Distinct
    /// from [`Leaf::NotAProvider`]: the provider does implement the trait, for other arguments, so
    /// the fix is a provider for these arguments, or other arguments for this provider.
    ProviderForOtherArguments {
        /// The provider, e.g. `GreetPerson`.
        provider: String,
        /// The provider trait it implements for other arguments, e.g. `Greeter`.
        provider_trait: String,
        /// The parameter whose argument no impl of the provider accepts: `None` for the context,
        /// or the provider trait's name for a component parameter, e.g. `Input`.
        param: Option<String>,
        /// The arguments the provider's impls take for that parameter, as the impls write them and
        /// in their order, e.g. `["Person"]`.
        provided: Vec<String>,
        /// The argument the wiring gives that parameter, e.g. `Robot`.
        required: String,
    },
    /// A component the context wires through a hand-written `DelegateComponent` impl, with no
    /// `IsProviderFor` impl beside it. `delegate_components!` writes both, and a consumer call
    /// needs the context's `IsProviderFor` as well as its delegate, so a check of the component
    /// passes while every call fails.
    WiringWithoutProviderFor {
        /// The component the context wires, e.g. `GreeterComponent`.
        component: String,
        /// The context, e.g. `App`.
        owner: String,
        /// The provider the hand-written impl delegates to, for the `help`, when the impl is one
        /// the program wrote. Like [`NearMiss`], it is not part of the leaf's identity.
        delegate: EntryFix,
    },
    /// A consumer-trait method called on a value of a generic item's type parameter that the item
    /// does not bound by the consumer trait: the method exists only where the parameter has the
    /// bound, so the call needs it, and the fix is the bound, not wiring.
    UnboundedParameter {
        /// The type parameter, e.g. `Context`.
        param: String,
        /// The consumer trait whose method the call names, e.g. `CanGreet`.
        trait_name: String,
        /// The generic item that declares the parameter, e.g. `run`.
        item: String,
    },
    /// A namespace redirect whose target path has no delegate entry in the context. A
    /// `RedirectLookup<Ctx, Path>` provider resolves a component by forwarding the lookup to `Path`
    /// inside `Ctx`'s wiring (through the namespace lookup trait every joined namespace supplies),
    /// but nothing (no direct entry, no namespace default, no `#[default_impl]`) terminates that
    /// path with a provider, so the redirect resolves to nothing. Parallel to
    /// [`Leaf::MissingWiring`], but keyed by a redirect *path* rather than a bare component marker:
    /// the fix is to add a wiring entry for the path (on the context, or in the namespace it
    /// joins).
    MissingRedirectWiring {
        /// The redirect path with no terminating entry, e.g.
        /// `Path!(@app.finance.types.QuantityTypeProviderComponent)` (resugared from its `PathCons`
        /// spine when the emitter post-processes the note).
        path: String,
        /// The context the lookup is forwarded inside, e.g. `MockApp`: the table that carries no
        /// delegate entry for the path.
        context: String,
        /// A key the context wires that is a likely slip of this path, for a `help`.
        similar: NearMiss,
        /// The generic key the near miss should be written as, when it lacks a parameter's segment,
        /// for a `help` in place of the near miss's.
        segment: KeySegmentFix,
        /// The fieldless variant whose `Nil` payload a dispatch step looks up at the path, for a
        /// `help`. Like [`NearMiss`], it is not part of the leaf's identity.
        nil_payload: NilPayloadFix,
    },
    /// An associated type the wiring projects through that carries a different type from the one a
    /// provider requires. Like [`Leaf::FieldTypeMismatch`], the trait bound itself holds and only
    /// the `<owner as Trait>::Assoc == expected` projection fails; unlike it, the projection is
    /// *not* `HasField`'s `Value`. The archetype is a CGP [abstract
    /// type](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/concepts/abstract-types.md):
    /// the context binds `HasErrorType::Error` to one concrete type by wiring
    /// `ErrorTypeProviderComponent` to `UseType<T>`, while a provider pins it to another with the
    /// `#[use_type(HasErrorType.{Error = AppError})]` equality form. The emitter words this as a
    /// `[CGP-E005]` main message of its own.
    AssocTypeMismatch {
        /// The associated type's name, e.g. `Error`.
        assoc: String,
        /// The trait that declares it, e.g. `HasErrorType`.
        trait_name: String,
        /// The type the projection is taken on: the context for an abstract type, e.g. `App`.
        owner: String,
        /// The type the wiring requires, taken from the failing projection's right-hand side, e.g.
        /// `AppError`.
        expected: String,
        /// What `expected` normalizes to, when normalizing changes it and reduces to a concrete
        /// type: `Some("Tx<Postgres>")` for `Tx<<App as HasDbType>::Db>`, and `None` for an
        /// `expected` that is already concrete or does not reduce. A pin whose right-hand side
        /// projects through another abstract type (the `{HashedPassword = Password}` unification
        /// form, or `{Transaction = Tx<Db>}`) produces exactly such a requirement, and naming only
        /// the projection would say where it comes from without saying what it resolves to. Mirrors
        /// [`Leaf::FieldTypeMismatch::expected_normalized`].
        expected_normalized: Option<String>,
        /// The type the owner actually supplies, read by normalizing the projection, e.g. `String`.
        actual: String,
        /// The component marker a context wires to choose this type (`ErrorTypeProviderComponent`),
        /// present only when the trait is a CGP abstract-type component: a consumer trait with one
        /// associated type whose provider carries the `UseType` blanket `#[cgp_type]` generates. It
        /// selects the `abstract type` wording over the plain `associated type` one, and supplies
        /// the wiring `help`; `None` for an ordinary trait's associated type, which has no such
        /// fix.
        component: Option<String>,
        /// What gives the type when the projection sits below a dispatch walk's step, for the
        /// `help` that every variant takes the first variant's type. Like [`NearMiss`], it is not
        /// part of the leaf's identity.
        dispatch: DispatchMismatchFix,
    },
    /// A field of a record builder that an operation needs unset, which the builder already holds:
    /// a second `build_field`, or a second source of one field in a merge. The builder's partial
    /// type tracks each field's state in a marker, so the operation's `UpdateField` bound finds the
    /// field present where it requires it absent.
    FieldAlreadySet {
        /// The field set twice, e.g. `first_name`.
        name: String,
        /// The struct the builder builds, e.g. `Person`.
        owner: String,
        /// The builder steps that set the field, for the `help`. Like [`NearMiss`], it is not part
        /// of the leaf's identity.
        steps: StepsFix,
    },
    /// Fields of a record builder that an operation needs set, which the builder lacks: a
    /// `finalize_build` before every field is built, or a `take_field` of a field never built.
    FieldsNotSet {
        /// The unset fields, in declaration order, e.g. `["port"]`.
        names: Vec<String>,
        /// The struct the builder builds, e.g. `Config`.
        owner: String,
        /// The builder steps that set each field, for the `help`s. Like [`NearMiss`], it is not
        /// part of the leaf's identity.
        steps: StepsFix,
    },
    /// A variant an extensible-data operation names that the enum does not declare: a cast whose
    /// other enum lacks one of the variants it moves, or a construction by a tag the enum lacks.
    MissingVariant {
        /// The variant the operation names, e.g. `Bar`.
        name: String,
        /// The enum that lacks it, e.g. `Big`.
        owner: String,
        /// A variant the enum declares whose name is a likely slip of this one, for a `help`.
        similar: NearMiss,
    },
    /// A variant an extractor has already ruled out, extracted again: the remainder of an
    /// extraction that did not yield the variant, asked for it a second time.
    VariantAlreadyExtracted {
        /// The variant extracted again, e.g. `Circle`.
        name: String,
        /// The enum the extractor matches, e.g. `Shape`.
        owner: String,
    },
    /// Variants an extractor still holds when it is finalized. A match extracts variants one at a
    /// time, and the remainder finalizes only once every variant is ruled out, so these variants
    /// are the ones the match never handles.
    VariantsNotExtracted {
        /// The variants not yet extracted, in declaration order, e.g. `["Rectangle"]`.
        names: Vec<String>,
        /// The enum the extractor matches, e.g. `Shape`.
        owner: String,
    },
    /// A variant whose payload is not the type an extensible-data operation requires: a cast
    /// between two enums whose variants of one name carry different payloads. The variant
    /// counterpart of [`Leaf::FieldTypeMismatch`].
    VariantTypeMismatch {
        /// The variant, e.g. `Foo`.
        name: String,
        /// The enum whose variant carries the payload, e.g. `FooBarBaz`.
        owner: String,
        /// The payload type the operation requires, e.g. `u64`.
        expected: String,
        /// The payload type the variant declares, e.g. `u32`.
        actual: String,
    },
    /// A type that does not implement a trait an extensible-data operation needs and a data derive
    /// supplies: `HasFields` (from `#[derive(HasFields)]`), `HasExtractor` (from
    /// `#[derive(ExtractField)]`), `HasBuilder` (from `#[derive(BuildField)]`), and the rest.
    DataTraitUnimplemented {
        /// The type, e.g. `Shape`.
        owner: String,
        /// The trait it does not implement, e.g. `HasFields`.
        trait_name: String,
        /// The derive that implements the trait, named for the `help` when `owner` is a struct or
        /// enum the crate defines (so a derive can be added to it), e.g. `HasFields`. `None` when
        /// the derive cannot be added there. Like [`NearMiss`], it is not part of the leaf's
        /// identity.
        derive: DeriveFix,
    },
    /// A field an operation on an optional builder needs held as optional (`set`, `set_optional`),
    /// which the builder holds plainly: the builder is a record's core builder, whose fields are
    /// set or unset, not an optional one.
    FieldNotOptional {
        /// The field, e.g. `foo`.
        name: String,
        /// The struct the builder builds, e.g. `Context`.
        owner: String,
        /// The conversion to an optional builder (`to_optional`), when the builder takes it, for
        /// the `help`. Like [`NearMiss`], it is not part of the leaf's identity.
        convert: MethodFix,
    },
    /// A partial value (a record builder or an enum extractor) given to an operation that needs a
    /// trait the struct or enum itself implements, which no partial value does: `downcast` called
    /// on the remainder of an earlier downcast, where an extractor takes `downcast_fields`.
    PartialLacksDataTrait {
        /// What the partial value is.
        kind: PartialKind,
        /// The struct or enum it builds or matches, e.g. `FooBarBaz`.
        target: String,
        /// The trait it does not implement, e.g. `HasExtractor`.
        trait_name: String,
        /// The method a partial value takes in place of the one called, for the `help`. Like
        /// [`NearMiss`], it is not part of the leaf's identity.
        replacement: MethodFix,
    },
    /// A field that a bare owned `#[implicit]` argument reads by value through `CopyField`, whose
    /// type is not `Copy`. `CopyField`'s `ValueGetter` impl requires the field's type to be `Copy`,
    /// so a `String` field read as `#[implicit] name: String` fails there.
    CopiedFieldNotCopy {
        /// The field, e.g. `name`.
        field: String,
        /// The struct that holds it, e.g. `App`, or the struct a builder builds.
        owner: String,
        /// The field's type, e.g. `String`.
        field_ty: String,
        /// The borrow and the clone a `help` names. Like [`NearMiss`], it is not part of the
        /// leaf's identity.
        fix: CopiedFieldFix,
    },
    /// A source error that an error raiser dispatches on its `ErrorImplKind`, which the type lacks:
    /// it implements no `core::error::Error`, and its crate declares no kind for it.
    SourceWithoutErrorKind {
        /// The source error's type, e.g. `ConfigError`.
        source: String,
        /// The context that raises it, e.g. `App`, which keeps each context's cause apart.
        context: String,
        /// The impl and the route a `help` names. Like [`NearMiss`], it is not part of the leaf's
        /// identity.
        fix: ErrorKindFix,
    },
    /// A payload of an enum's variant that lacks the trait a `#[cgp_auto_dispatch]` trait's walk
    /// dispatches to it. The macro implements the trait for the enum by calling each variant's
    /// payload, so its blanket impl requires every payload to implement the trait.
    PayloadWithoutTrait {
        /// The payload's type, e.g. `Square`.
        payload: String,
        /// The variant that holds it, e.g. `Square`.
        variant: String,
        /// The dispatched trait, e.g. `HasArea`.
        trait_name: String,
        /// The enum, when the walk's context is the enum that declares the variant, e.g. `Shape`.
        owner: Option<String>,
        /// Whether the crate may implement the trait for the payload. Like [`NearMiss`], it is not
        /// part of the leaf's identity.
        fix: PayloadFix,
    },
    /// A fieldless variant of an enum under a `#[cgp_auto_dispatch]` trait's walk. The walk reads
    /// its payload as `Nil`, which lacks the trait. An impl for `Nil` would conflict with the
    /// macro's blanket impl.
    FieldlessVariant {
        /// The variant, e.g. `Empty`.
        variant: String,
        /// The dispatched trait, e.g. `HasArea`.
        trait_name: String,
        /// The enum, when the walk's context is the enum that declares the variant, e.g. `Shape`.
        owner: Option<String>,
    },
    /// Any other terminal unmet bound: an ordinary trait bound such as `f64: Eq`, or a trait
    /// bound the walk cannot descend further. The emitter keeps rustc's own header for these and
    /// only replaces the sub-notes with the dependency tree.
    Bound {
        /// The bound restated as `self: Trait`, e.g. `f64: std::cmp::Eq`, for the note lead and
        /// for de-duplicating a leaf reached by several paths.
        summary: String,
        /// What the `help` names for a bound a `UseDyn` component puts on its field's value. Like
        /// [`NearMiss`], it is not part of the leaf's identity.
        fix: BoundFix,
    },
}

impl Leaf {
    /// Leave out the builder step whose method is `step` from an unset field's step list. A step
    /// whose own call fails cannot set the field before it runs. Any other leaf is unchanged.
    pub fn without_step(&mut self, step: &str) {
        if let Leaf::FieldsNotSet { steps, .. } = self {
            steps.without_step(step);
        }
    }

    /// Name `variant` as the fieldless variant whose `Nil` payload this leaf's path looks up, when
    /// the path ends in `Nil`. Any other leaf is unchanged.
    ///
    /// Precondition: the leaf is below the dispatch step to `variant`.
    pub fn below_fieldless_variant(&mut self, variant: &str) {
        if let Leaf::MissingRedirectWiring { nil_payload, .. } = self
            && nil_payload.nil_key
        {
            nil_payload.variant = Some(variant.to_owned());
        }
    }

    /// Whether this cause is the state of a field or variant that an extensible-data operation does
    /// not allow (set twice, not set, extracted twice, not extracted, not optional), a variant the
    /// operation names that the enum lacks, or a partial value given where its struct or enum
    /// belongs: a cause read off a partial value's presence markers or a variant list.
    pub fn is_data_state(&self) -> bool {
        matches!(
            self,
            Leaf::FieldAlreadySet { .. }
                | Leaf::FieldsNotSet { .. }
                | Leaf::FieldNotOptional { .. }
                | Leaf::MissingVariant { .. }
                | Leaf::VariantAlreadyExtracted { .. }
                | Leaf::VariantsNotExtracted { .. }
                | Leaf::PartialLacksDataTrait { .. }
        )
    }
}

// A leaf carries no separate identity key: two causes are the same cause exactly when their leaves
// are equal in every field but the facts carried for a `help`, the equality the derived
// `PartialEq` above gives. A key naming only the *thing to fix* (a field or associated-type name)
// would merge two leaves naming the same thing on different owners into one cause whose heading
// could name only the first of them. Whole-leaf equality keeps the useful merge (one leaf reached
// by several paths, which is how a diamond survives to the renderer) and separates the rest.
