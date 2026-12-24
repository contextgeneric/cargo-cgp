//! Turning a terminal predicate into the rustc-free [`Leaf`] the emitter words.

use cargo_cgp_bounds::{AssocTypeMismatch, Bound};
use cargo_cgp_fields::{Field, FieldFix, FieldIssue, FieldTypeMismatch};
use cargo_cgp_item_names::{
    CGP_COMPONENT_CRATE, CGP_FIELD_CRATE, DELEGATE_COMPONENT_TRAIT, HAS_FIELD_TRAIT,
};
use cargo_cgp_leaf::Leaf;
use cargo_cgp_providers::{
    DelegateLeafFacts, DelegateLeafShape, NotAProvider, NotAProviderFix, ProviderForOtherArguments,
    delegate_leaf_shape,
};
use cargo_cgp_wiring::{
    MissingDispatchEntry, MissingRedirectWiring, MissingRedirectWiringFix, MissingWiring,
    MissingWiringFix, NilPayloadFix,
};
use rustc_middle::ty::print::PrintTraitRefExt as _;
use rustc_middle::ty::{self, Ty, TyCtxt};

use crate::resolve::classify::{
    bound_shape_leaf, builder_target, classify_data_leaf, copied_field_type_mismatch,
    core_provider_hint, dispatch_mismatch_owner, dyn_bound_hint, field_issue, field_type,
    has_named_fields, is_blanket_dead_end, is_dispatch_lookup, missing_route, near_miss_segment,
    provided_components, provider_for_other_arguments, required_field_type, similar_field,
    similar_wired_key, tuple_index_tag, unset_builder_field, wrapping_adapters,
};
use crate::resolve::ctx::RustcCx;
use crate::resolve::label::fold_empty_lists;
use crate::resolve::query::{
    ProjectionMismatch, abstract_type_component_marker, decode_symbol, is_cgp_item,
    is_namespace_lookup_trait, is_nil, is_path_cons, owner_has_impl_of, path_cons_parts,
    projected_type, render_path,
};

/// Classify the terminal predicate a dependency chain bottoms out on, or `None` when it is a
/// `DelegateComponent` routing dead-end rather than a root cause (`delegate_component_leaf`). The
/// walk never hands it an unmet `CanUseComponent` or `IsProviderFor`, which it drops as plumbing
/// before descending. A `HasField` whose branch carried an unmet projection (`mismatch` is `Some`)
/// becomes a [`Leaf::FieldTypeMismatch`], its actual field type queried from the struct, and so
/// does an owned `#[implicit]` read's `ValueGetter` projection ([`copied_field_type_mismatch`]); a
/// plain `HasField` becomes a [`Leaf::Field`] (inspecting the struct so the emitter can tell
/// missing from underived), or a [`Leaf::FieldsNotSet`] on a builder that does not hold the field;
/// a branch whose unmet projection is on any *other* associated type becomes a
/// [`Leaf::AssocTypeMismatch`]; an unmet `DelegateComponent<Marker>`, a component the context does
/// not wire, becomes a [`Leaf::MissingWiring`] naming that component marker (or, for a redirect
/// path, a [`Leaf::MissingRedirectWiring`] on the context and a [`Leaf::MissingDispatchEntry`] on
/// an aggregate provider); an unmet namespace lookup (`Path: DefaultNamespace<Table>` or a user
/// `cgp_namespace!` trait), a `RedirectLookup` whose path the table does not terminate, becomes a
/// [`Leaf::MissingRedirectWiring`] naming the path when the table is the context, and a
/// [`Leaf::MissingDispatchEntry`] when it is an aggregate provider; a `#[cgp_auto_dispatch]` walk's
/// bound on a variant's payload becomes the [`bound_shape_leaf`]; any other bound becomes a
/// [`Leaf::Bound`] restating it as `self: Trait`, with the [`dyn_bound_hint`] of a `UseDyn`
/// component's bound on its field's value.
pub fn classify_leaf<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    leaf_ref: ty::TraitRef<'tcx>,
    context: Ty<'tcx>,
    parent: Option<ty::TraitRef<'tcx>>,
    mismatch: Option<ProjectionMismatch<'tcx>>,
) -> Option<Leaf> {
    let tcx = cx.tcx;
    // An extensible-data operation's bound names the field or variant whose state its partial value
    // records, read off the presence markers before the generic shapes below claim it.
    if let Some(leaf) = classify_data_leaf(tcx, leaf_ref, parent, mismatch) {
        return Some(leaf);
    }
    let is_delegate_component = is_cgp_item(
        tcx,
        leaf_ref.def_id,
        DELEGATE_COMPONENT_TRAIT,
        CGP_COMPONENT_CRATE,
    );
    // An owned `#[implicit]` read of a field of another type fails on its getter's `Value`. That
    // projection names the field, as a `HasField` projection does.
    if let Some(mismatch) = mismatch
        && let Some(leaf) = copied_field_type_mismatch(tcx, mismatch)
    {
        return Some(leaf);
    }
    // A projection mismatch on a trait that is *not* `HasField`, most often a CGP abstract type the
    // context binds one way and a provider pins another. Classified before the trait-keyed branches
    // below, since the leaf is about the projected type rather than the trait bound (which holds).
    if let Some(mismatch) = mismatch
        && !is_cgp_item(tcx, leaf_ref.def_id, HAS_FIELD_TRAIT, CGP_FIELD_CRATE)
    {
        // A `DelegateComponent` projection is reported only where an unmet lookup would be.
        if is_delegate_component && delegate_component_leaf(cx, leaf_ref, context, parent).is_none()
        {
            return None;
        }
        return Some(assoc_type_mismatch(tcx, mismatch, parent));
    }
    if is_delegate_component {
        return delegate_component_leaf(cx, leaf_ref, context, parent);
    }
    if is_namespace_lookup_trait(tcx, leaf_ref.def_id) {
        return Some(namespace_lookup_leaf(tcx, leaf_ref, context));
    }
    if is_cgp_item(tcx, leaf_ref.def_id, HAS_FIELD_TRAIT, CGP_FIELD_CRATE)
        && let Some(name) = decode_symbol(tcx, leaf_ref.args.type_at(1))
    {
        return Some(field_leaf(tcx, leaf_ref, name, parent, mismatch));
    }
    // An ordinary bound whose facts give it a shape of its own, such as a `#[cgp_auto_dispatch]`
    // walk's payload without the trait, takes that shape's leaf.
    if let Some(leaf) = bound_shape_leaf(tcx, leaf_ref, context, parent) {
        return Some(leaf);
    }
    // A `UseDyn` component's bound on its field's value names what the field must hold.
    let fix = dyn_bound_hint(tcx, leaf_ref, parent);
    // An empty list in the bound reads as the `Product![]` the program wrote.
    let leaf_ref = fold_empty_lists(tcx, leaf_ref);
    Some(Leaf::Bound(Bound {
        summary: format!(
            "{}: {}",
            leaf_ref.self_ty(),
            leaf_ref.print_only_trait_path()
        ),
        fix,
    }))
}

/// Classify an unmet `DelegateComponent<Key>`, or `None` when it is a routing dead-end rather than
/// a root cause. [`delegate_leaf_shape`] decides which leaf it is, over the facts
/// [`RustcDelegateLeafFacts`] reads from the compiler, and its doc lists the cases; this function
/// names each shape from the compiler's types.
///
/// `parent` is the obligation one hop above the leaf, which only the walk's root lacks.
fn delegate_component_leaf<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    leaf_ref: ty::TraitRef<'tcx>,
    context: Ty<'tcx>,
    parent: Option<ty::TraitRef<'tcx>>,
) -> Option<Leaf> {
    let tcx = cx.tcx;
    let key = leaf_ref.args.type_at(1);
    let self_ty = tcx.erase_and_anonymize_regions(leaf_ref.self_ty());
    let facts = RustcDelegateLeafFacts {
        tcx,
        leaf_ref,
        context,
        parent,
        key,
        self_ty,
    };
    let owner = self_ty.to_string();
    Some(match delegate_leaf_shape(&facts)? {
        // A `PathCons` key is a redirect *path* an `open` statement or a namespace routed the
        // lookup along, so the leaf names the whole path, which resugars to `@…` when the note is
        // post-processed; its ADT item name alone would flatten it to `PathCons`.
        DelegateLeafShape::RedirectWiring => {
            let similar = wired_near_miss(tcx, self_ty, render_path(tcx, key));
            let segment = similar
                .as_deref()
                .and_then(|near| near_miss_segment(tcx, self_ty, key, near));
            Leaf::MissingRedirectWiring(MissingRedirectWiring {
                path: tcx.erase_and_anonymize_regions(key).to_string(),
                context: owner,
                fix: MissingRedirectWiringFix {
                    similar,
                    segment,
                    nil_payload: nil_payload_fix(tcx, key),
                },
            })
        }
        DelegateLeafShape::Wiring => {
            // The programmer fixes it by writing the marker's own item name
            // (`BarProviderComponent`), so the leaf names it.
            let component = component_marker_name(tcx, key);
            Leaf::MissingWiring(MissingWiring {
                fix: MissingWiringFix {
                    similar: wired_near_miss(tcx, self_ty, Some(component.clone())),
                    routing: missing_route(tcx, self_ty, key),
                },
                component,
                owner,
            })
        }
        DelegateLeafShape::OtherArguments(cause) => Leaf::ProviderForOtherArguments(cause),
        // The key is named in full, since it may be a path or a dispatched-on type.
        DelegateLeafShape::DispatchEntry => Leaf::MissingDispatchEntry(MissingDispatchEntry {
            key: tcx.erase_and_anonymize_regions(key).to_string(),
            table: owner,
        }),
        DelegateLeafShape::NotAProvider => {
            // The shape is decided only under a parent obligation `owner: ProviderTrait<Ctx>`,
            // whose blanket produced this leaf, so `parent` is present; it names the provider
            // trait.
            let parent = parent?;
            Leaf::NotAProvider(NotAProvider {
                provider: owner,
                provider_trait: tcx.item_name(parent.def_id).to_string(),
                fix: NotAProviderFix {
                    adapters: wrapping_adapters(tcx, parent),
                    provides: provided_components(tcx, parent),
                    core: core_provider_hint(tcx, parent),
                },
            })
        }
    })
}

/// The compiler reads behind [`delegate_leaf_shape`]'s facts about one unmet
/// `DelegateComponent<Key>` leaf. Private, since `key` and `self_ty` are read from `leaf_ref`.
struct RustcDelegateLeafFacts<'tcx> {
    tcx: TyCtxt<'tcx>,
    leaf_ref: ty::TraitRef<'tcx>,
    context: Ty<'tcx>,
    parent: Option<ty::TraitRef<'tcx>>,
    key: Ty<'tcx>,
    self_ty: Ty<'tcx>,
}

impl DelegateLeafFacts for RustcDelegateLeafFacts<'_> {
    fn on_context(&self) -> bool {
        self.self_ty == self.context
    }

    fn key_is_path(&self) -> bool {
        is_path_cons(self.tcx, self.key)
    }

    fn has_parent(&self) -> bool {
        self.parent.is_some()
    }

    /// [`is_blanket_dead_end`] on the parent.
    fn blanket_dead_end(&self) -> bool {
        self.parent
            .is_some_and(|parent| is_blanket_dead_end(self.tcx, self.self_ty, parent))
    }

    /// [`provider_for_other_arguments`], the solver query, on the parent.
    fn other_arguments(&self) -> Option<ProviderForOtherArguments> {
        provider_for_other_arguments(self.tcx, self.parent?)
    }

    /// [`is_dispatch_lookup`], which reaches even an empty table.
    fn dispatch_lookup(&self) -> bool {
        self.parent
            .is_some_and(|parent| is_dispatch_lookup(self.tcx, self.self_ty, parent.self_ty()))
    }

    /// [`owner_has_impl_of`] for `DelegateComponent`.
    fn owner_wires_other_key(&self) -> bool {
        owner_has_impl_of(self.tcx, self.leaf_ref.def_id, self.self_ty)
    }
}

/// Classify an unmet namespace lookup (`Path: DefaultNamespace<Table>` or a user `cgp_namespace!`
/// trait): the redirect path missing from the context's wiring, or from an aggregate provider's
/// table when the table is another type.
fn namespace_lookup_leaf<'tcx>(
    tcx: TyCtxt<'tcx>,
    leaf_ref: ty::TraitRef<'tcx>,
    context: Ty<'tcx>,
) -> Leaf {
    // A namespace lookup trait (`DefaultNamespace`, a user `cgp_namespace!` trait, …) unmet at
    // the terminal: a `RedirectLookup` forwarded the lookup to this path inside a table's
    // wiring, but nothing terminates it. The `Self` type is the redirect path (its `PathCons`
    // spine resugars to `Path!(@…)` when the note is post-processed) and the trait's last type
    // argument is the table that carries no entry for it.
    let path = tcx
        .erase_and_anonymize_regions(leaf_ref.self_ty())
        .to_string();
    let table = leaf_ref
        .args
        .types()
        .last()
        .map(|table| tcx.erase_and_anonymize_regions(table));
    // A table other than the context is an aggregate provider that joins the namespace itself,
    // so the leaf names that provider table, as for a path missing from its own `open` table.
    if let Some(table) = table
        && table != context
    {
        return Leaf::MissingDispatchEntry(MissingDispatchEntry {
            key: path,
            table: table.to_string(),
        });
    }
    let similar = wired_near_miss(
        tcx,
        table.unwrap_or(context),
        render_path(tcx, leaf_ref.self_ty()),
    );
    let context = table
        .map(|table| table.to_string())
        .unwrap_or_else(|| path.clone());
    Leaf::MissingRedirectWiring(MissingRedirectWiring {
        path,
        context,
        fix: MissingRedirectWiringFix {
            similar,
            segment: None,
            nil_payload: nil_payload_fix(tcx, leaf_ref.self_ty()),
        },
    })
}

/// The fact behind a fieldless variant's `help` for a missing redirect path: whether the path's
/// last segment is `Nil`, the payload a dispatch step looks up for a fieldless variant. The walk
/// names the variant when the path is below such a step.
fn nil_payload_fix<'tcx>(tcx: TyCtxt<'tcx>, path: Ty<'tcx>) -> NilPayloadFix {
    let mut last = None;
    let mut rest = path;
    while let Some((head, tail)) = path_cons_parts(tcx, rest) {
        last = Some(head);
        rest = tail;
    }
    NilPayloadFix {
        nil_key: last.is_some_and(|segment| is_nil(tcx, segment)),
        variant: None,
    }
}

/// Classify an unmet `HasField` for the field `name`: a field present with another type when the
/// branch carried an unmet projection, and otherwise a field missing or present but underived, with
/// the facts its fix names. On a builder, a field that the builder lacks is not set. A field that
/// it holds with another type is named on the struct it builds.
fn field_leaf<'tcx>(
    tcx: TyCtxt<'tcx>,
    leaf_ref: ty::TraitRef<'tcx>,
    name: String,
    parent: Option<ty::TraitRef<'tcx>>,
    mismatch: Option<ProjectionMismatch<'tcx>>,
) -> Leaf {
    let owner = tcx.erase_and_anonymize_regions(leaf_ref.self_ty());
    if mismatch.is_none()
        && let Some(leaf) = unset_builder_field(tcx, owner, &name)
    {
        return leaf;
    }
    if let Some(mismatch) = mismatch {
        // A builder stores the field as its marker's `Map` of the struct's own field type, so the
        // struct names the field and its type.
        let owner = builder_target(tcx, owner).unwrap_or(owner);
        let expected = mismatch.expected.to_string();

        // A required type read off the projection may itself project through the context's own
        // wiring, as `Pool<<App as HasDbType>::Db>` does when a provider reads a field whose
        // type is expressed through an abstract type it imports. Keep that form, since it names
        // where the requirement comes from, and carry what it reduces to alongside; a
        // requirement that is already concrete normalizes to itself and gets nothing extra.
        let expected_normalized = projected_type(tcx, mismatch.expected)
            .map(|ty| ty.to_string())
            .filter(|normalized| *normalized != expected);

        return Leaf::FieldTypeMismatch(FieldTypeMismatch {
            actual: field_type(tcx, owner, &name).unwrap_or_else(|| "_".to_owned()),
            name,
            owner: owner.to_string(),
            expected,
            expected_normalized,
        });
    }
    let issue = field_issue(tcx, owner, &name);
    // Adding a missing field fixes the cause only when the struct has named fields, which a
    // tuple struct cannot gain one of, and derives `HasField`, which it shows by implementing
    // it for another field; the fix then names the type the requirement gives the field, and
    // a similar field the struct carries, a likely typo.
    let fix = match issue {
        FieldIssue::Missing => FieldFix {
            confirmed: has_named_fields(owner) && owner_has_impl_of(tcx, leaf_ref.def_id, owner),
            ty: parent.and_then(|parent| required_field_type(tcx, parent, leaf_ref)),
            similar: similar_field(owner, &name),
            index_tag: tuple_index_tag(owner, &name),
        },
        _ => FieldFix::default(),
    };
    Leaf::Field(Field {
        name,
        owner: owner.to_string(),
        issue,
        fix,
    })
}

/// Build the [`Leaf::AssocTypeMismatch`] for a projection mismatch on a trait other than
/// `HasField`: the associated type and its trait named off the projection, the *expected* type read
/// from the failing projection's right-hand side, and the *actual* one read by normalizing the
/// projection, the same query for a `UseType<T>` wiring and a hand-written impl alike. When the
/// trait is a CGP abstract-type component, its wiring marker rides along so the emitter can offer
/// the `UseType<…>` fix and call the type an *abstract* rather than a plain associated type. An
/// actual type that does not reduce is rendered `_`, as the field query's does. Below a dispatch
/// walk's step, the owner is the [`dispatch_mismatch_owner`], which gives the type.
fn assoc_type_mismatch<'tcx>(
    tcx: TyCtxt<'tcx>,
    mismatch: ProjectionMismatch<'tcx>,
    parent: Option<ty::TraitRef<'tcx>>,
) -> Leaf {
    let trait_did = mismatch.trait_ref.def_id;
    // Below a dispatch walk's step, the owner is what gives the variant's type, and the help says
    // that it must give the first variant's.
    let dispatched = dispatch_mismatch_owner(tcx, mismatch.trait_ref, parent);
    let owner = match dispatched {
        Some(dispatched) => dispatched.owner,
        None => tcx.erase_and_anonymize_regions(mismatch.trait_ref.self_ty()),
    };
    let named_trait = dispatched.map_or(trait_did, |dispatched| dispatched.trait_did);
    let actual = projected_type(tcx, mismatch.alias)
        .map(|ty| ty.to_string())
        .unwrap_or_else(|| "_".to_owned());
    let expected = mismatch.expected.to_string();

    // A required type read off the projection may itself project through another abstract type, as
    // the unification pin form produces, so carry what it reduces to alongside the
    // form the provider wrote, on the same rule as the field leaf.
    let expected_normalized = projected_type(tcx, mismatch.expected)
        .map(|ty| ty.to_string())
        .filter(|normalized| *normalized != expected);

    Leaf::AssocTypeMismatch(AssocTypeMismatch {
        assoc: tcx.item_name(mismatch.assoc_did).to_string(),
        trait_name: tcx.item_name(named_trait).to_string(),
        owner: owner.to_string(),
        expected,
        expected_normalized,
        actual,
        component: abstract_type_component_marker(tcx, trait_did)
            .map(|marker| component_marker_name(tcx, marker)),
        dispatch: dispatched.map(|dispatched| dispatched.kind),
    })
}

/// The plain item name of a component marker type (`BarProviderComponent` for the
/// `DelegateComponent<BarProviderComponent>` key), which is the identifier a programmer writes on
/// the left of a `delegate_components!` entry. Falls back to the marker's printed form when it is
/// not an ADT (which a real component marker always is).
fn component_marker_name<'tcx>(tcx: TyCtxt<'tcx>, marker: Ty<'tcx>) -> String {
    match marker.kind() {
        ty::Adt(def, _) => tcx.item_name(def.did()).to_string(),
        _ => marker.to_string(),
    }
}

/// The near miss for a key missing from `context`'s wiring: a key the context wires that is a
/// likely slip of `target`, the missing key rendered as an entry writes it (`None` when it has no
/// such rendering).
fn wired_near_miss<'tcx>(
    tcx: TyCtxt<'tcx>,
    context: Ty<'tcx>,
    target: Option<String>,
) -> Option<String> {
    target.and_then(|target| similar_wired_key(tcx, context, &target))
}
