//! A program that may not type-check, and a context whose walk tells only from where it starts.

use cargo_cgp_bounds::Bound;
use cargo_cgp_cause::{CanMergeCauses as _, ChainNode, LeafTypeProviderComponent};
use cargo_cgp_leaf::{ConsumerFailure, Leaf, RealLeaf, Resolved, ResolvedClass};
use cargo_cgp_rustc_anchors::{AnchorInput, AnchorResolver};
use cargo_cgp_rustc_testing::{place_of, with_resolved_tcx};
use cargo_cgp_rustc_walk::ResolveLeaves;
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;
use rustc_errors::ErrCode;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{PolyTraitClause, Ty, TyCtxt};
use rustc_span::Span;

/// The compiler handle, with a walk that ends where it starts.
#[derive(HasField)]
pub struct StartCx<'tcx> {
    /// The compiler handle.
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> StartCx<'tcx> {
        namespace DefaultNamespace;

        @cargo_cgp.wording: SharedWordings,
        LeafTypeProviderComponent: UseType<Leaf>,
    }
}

impl<'tcx> StartCx<'tcx> {
    /// The failure whose one cause is the requirement `top` itself, beside a lookup of that name
    /// that grows.
    fn start(&self, top: PolyTraitClause<'tcx>, context: Ty<'tcx>) -> Resolved {
        let summary = top.to_string();
        let leaf = Leaf::Bound(Bound { summary, fix: None });
        let path = vec![ChainNode::<RealLeaf>::Leaf(leaf.clone())];
        Resolved {
            growing: Some(top.to_string()),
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

/// A program whose names are resolved.
pub struct Program<'tcx, 's> {
    /// The context over the program.
    pub cx: StartCx<'tcx>,
    source: &'s str,
}

/// Resolve the names of `items`, and run `check` with the program.
pub fn with_program(items: &str, check: impl for<'tcx> FnOnce(Program<'tcx, '_>) + Send) {
    let source = format!("use cgp::prelude::*;\n{items}\n");
    with_resolved_tcx(&source, |tcx| {
        check(Program {
            cx: StartCx { tcx },
            source: &source,
        });
    });
}

impl<'tcx> Program<'tcx, '_> {
    /// The place of `text`, which the program holds once.
    pub fn place(&self, text: &str) -> Span {
        place_of(self.cx.tcx, self.source, text)
    }

    /// What the anchor `Anchor` finds for an error with the caret `primary` and further places in
    /// `notes`. Its texts ask `App` for every trait of the program, so the places decide.
    pub fn read<Anchor>(&self, primary: Span, notes: &[Span]) -> Option<Resolved>
    where
        Anchor: AnchorResolver<StartCx<'tcx>>,
    {
        self.read_code::<Anchor>(None, primary, notes)
    }

    /// What [`read`](Self::read) gives, for an error with the code `code`.
    pub fn read_code<Anchor>(
        &self,
        code: Option<ErrCode>,
        primary: Span,
        notes: &[Span],
    ) -> Option<Resolved>
    where
        Anchor: AnchorResolver<StartCx<'tcx>>,
    {
        let tcx = self.cx.tcx;
        let traits = tcx
            .all_traits_including_private()
            .filter(|did| did.is_local());
        let texts: Vec<String> = traits
            .map(|did| {
                let name = tcx.item_name(did);
                format!("required for `App` to implement `{name}`")
            })
            .collect();
        let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
        self.read_texts::<Anchor>(code, primary, notes, &texts)
    }

    /// What [`read_code`](Self::read_code) gives, for an error with the texts `texts`.
    pub fn read_texts<Anchor>(
        &self,
        code: Option<ErrCode>,
        primary: Span,
        notes: &[Span],
        texts: &[&str],
    ) -> Option<Resolved>
    where
        Anchor: AnchorResolver<StartCx<'tcx>>,
    {
        let input = AnchorInput {
            code,
            primary_span: primary,
            primary_spans: &[primary],
            spans: [&[primary], notes].concat(),
            message: None,
            texts: texts.to_vec(),
            data_call_only: false,
        };
        with_forced_trimmed_paths!(Anchor::resolve_anchor(&self.cx, &input))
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
