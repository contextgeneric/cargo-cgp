//! A program that may not type-check, and a context whose walk tells only from where it starts.

use cargo_cgp_bounds::Bound;
use cargo_cgp_cause::{
    CanMergeCauses as _, CauseReconcilerComponent, ChainNode, DataStateRecognizerComponent,
    FixClearerComponent, LeafTypeProviderComponent, UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_leaf::{ConsumerFailure, Leaf, RealLeaf, Resolved, ResolvedClass};
use cargo_cgp_rustc_anchors::{AnchorInput, AnchorResolver};
use cargo_cgp_rustc_check_impls::impl_self_ty_span;
use cargo_cgp_rustc_testing::{trait_named, with_expanded_tcx};
use cargo_cgp_rustc_walk::{ResolveLeaves, ResolveProviderLeaves};
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{PolyTraitClause, Ty, TyCtxt};
use rustc_span::{BytePos, Span};

/// The compiler handle, with a walk that ends where it starts.
#[derive(HasField)]
pub struct StartCx<'tcx> {
    /// The compiler handle.
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> StartCx<'tcx> {
        LeafTypeProviderComponent: UseType<Leaf>,
        [
            CauseReconcilerComponent,
            DataStateRecognizerComponent,
            FixClearerComponent,
            UnimplementedProviderRecognizerComponent,
        ]: SharedWordings,
    }
}

impl<'tcx> StartCx<'tcx> {
    /// The failure whose one cause is the requirement `top` itself.
    fn start(&self, top: PolyTraitClause<'tcx>, context: Ty<'tcx>) -> Resolved {
        let summary = top.to_string();
        let leaf = Leaf::Bound(Bound { summary, fix: None });
        let path = vec![ChainNode::<RealLeaf>::Leaf(leaf.clone())];
        Resolved {
            context: context.to_string(),
            consumers: vec![self.tcx.item_name(top.def_id()).to_string()],
            class: ResolvedClass::Consumer(ConsumerFailure),
            subject_is_context: true,
            causes: self.from_sub_chains([(leaf, path)]),
        }
    }
}

impl<'tcx> ResolveLeaves<'tcx> for StartCx<'tcx> {
    fn resolve_leaves(&self, top: PolyTraitClause<'tcx>) -> Option<Resolved> {
        Some(self.start(top, top.skip_binder().self_ty()))
    }
}

impl<'tcx> ResolveProviderLeaves<'tcx> for StartCx<'tcx> {
    fn resolve_provider_leaves(
        &self,
        top: PolyTraitClause<'tcx>,
        context: Ty<'tcx>,
    ) -> Option<Resolved> {
        Some(self.start(top, context))
    }
}

/// A program whose names are resolved.
pub struct Program<'tcx, 's> {
    /// The context over the program.
    pub cx: StartCx<'tcx>,
    source: &'s str,
}

/// Resolve the names of `items`, and run `check` with the program.
pub fn with_program(items: &str, check: impl for<'tcx> FnOnce(Program<'tcx, '_>) + Send) {
    let source = format!("use cgp::prelude::*;\n{items}\n");
    with_expanded_tcx(&source, |tcx| {
        check(Program {
            cx: StartCx { tcx },
            source: &source,
        });
    });
}

impl<'tcx> Program<'tcx, '_> {
    /// The place of `text`, which the program holds once.
    pub fn place(&self, text: &str) -> Span {
        let mut found = self.source.match_indices(text).map(|(at, _)| at);
        let at = found.next().unwrap_or_else(|| panic!("no `{text}`"));
        assert_eq!(found.next(), None, "one `{text}`");
        let start = self.cx.tcx.hir_root_module().spans.inner_span.lo();
        let offset = |bytes: usize| start + BytePos(u32::try_from(bytes).expect("a short source"));
        Span::with_root_ctxt(offset(at), offset(at + text.len()))
    }

    /// What the anchor `Anchor` finds for an error with the carets `primary` and further places in
    /// `notes`, whose message is `message`.
    pub fn read_message<Anchor>(
        &self,
        primary: &[Span],
        notes: &[Span],
        message: Option<&str>,
    ) -> Option<Resolved>
    where
        Anchor: AnchorResolver<StartCx<'tcx>>,
    {
        let input = AnchorInput {
            code: None,
            primary_span: primary[0],
            primary_spans: primary,
            spans: [primary, notes].concat(),
            message,
            data_call_only: false,
        };
        with_forced_trimmed_paths!(Anchor::resolve_anchor(&self.cx, &input))
    }

    /// What the anchor `Anchor` finds for an error with the caret `primary` and further places in
    /// `notes`.
    pub fn read<Anchor>(&self, primary: Span, notes: &[Span]) -> Option<Resolved>
    where
        Anchor: AnchorResolver<StartCx<'tcx>>,
    {
        self.read_message::<Anchor>(&[primary], notes, None)
    }
}

/// The requirements from which the walks of `found` started.
pub fn starts(found: &Option<Resolved>) -> Vec<String> {
    let causes = found.iter().flat_map(|resolved| resolved.causes.iter());
    causes
        .map(|cause| match &cause.leaf {
            Leaf::Bound(bound) => bound.summary.clone(),
            leaf => panic!("{leaf:?} is no start of a walk"),
        })
        .collect()
}

/// The place of the entry of the check trait `name` whose impl holds `text` in its header.
pub fn entry(tcx: TyCtxt<'_>, name: &str, text: &str) -> Span {
    let mut impls = tcx.all_impls(trait_named(tcx, name)).filter(|&impl_did| {
        let header = tcx
            .impl_trait_ref(impl_did)
            .instantiate_identity()
            .skip_norm_wip();
        with_forced_trimmed_paths!(header.to_string()).contains(text)
    });
    let found = impls
        .next()
        .unwrap_or_else(|| panic!("no entry of `{name}` holds `{text}`"));
    assert_eq!(impls.next(), None, "one entry of `{name}` holds `{text}`");
    impl_self_ty_span(tcx, found).expect("an impl of the program")
}
