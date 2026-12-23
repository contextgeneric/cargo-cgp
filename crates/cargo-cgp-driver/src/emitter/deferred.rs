//! Holding the diagnostics rustc emits during its analysis passes, and transforming them once the
//! passes end.
//!
//! rustc emits each diagnostic while holding its diagnostic context's lock, and the emitter's
//! transforms force compiler queries. A query that emits re-enters that lock, which panics on one
//! thread and blocks under the parallel front end. So while the analysis runs, the emitter only
//! queues what arrives ([`defer`]). rustc's `full_analysis` first runs the `required_analysis`
//! query, where the crate is type-checked, and stops a crate that reported an error there with a
//! fatal error. For any other crate, it runs the lint passes and returns. A wrapper around the
//! query ([`override_required_analysis`]) starts the queue and transforms it at once for a crate
//! that stops, and the `after_analysis` callback transforms it for one that does not
//! ([`transform_deferred`]), each with no lock held. Diagnostics emitted before or after the
//! analysis, such as name resolution's, keep the streaming path. See
//! `cgp-knowledge-base/cargo-cgp/implementation/emitter/deferral.md`.

use std::any::Any;
use std::cell::RefCell;
use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use cargo_cgp_error_processing::order::{Spanless, preferred_first};
use rustc_data_structures::FatalErrorMarker;
use rustc_data_structures::marker::DynSend;
use rustc_errors::DiagInner;
use rustc_middle::ty::TyCtxt;
use rustc_middle::util::Providers;
use rustc_session::Session;

use crate::emitter::check_entry::CheckEntryLookup;
use crate::emitter::containment::contain;
use crate::emitter::order::sort_canonically;
use crate::emitter::output::lock_output;
use crate::emitter::registry::{LocalSlot, Registry};

/// The most batches the processing takes from the queue. Each batch after the first holds the
/// diagnostics that the previous batch's queries emitted; past the cap, the rest is kept
/// untransformed, so a transform whose queries keep emitting cannot loop.
pub const MAX_ROUNDS: usize = 8;

/// Whether the analysis is running, so a diagnostic arriving now is queued rather than
/// transformed.
///
/// Invariant: `DEFERRING` holds only from [`required_analysis_deferred`]'s call of the original
/// provider until the queue's processing starts ([`transform_deferred`] or [`transform_queue`]),
/// or until that call unwinds with a panic other than a fatal error.
static DEFERRING: AtomicBool = AtomicBool::new(false);

/// The diagnostics queued while the analysis runs or while the processing holds the emitter, in
/// arrival order.
static QUEUE: Mutex<Vec<DiagInner>> = Mutex::new(Vec::new());

/// The `required_analysis` provider the compiler would have run, which the wrapper calls.
static ORIGINAL_REQUIRED_ANALYSIS: OnceLock<for<'tcx> fn(TyCtxt<'tcx>, ())> = OnceLock::new();

/// What the processing can do with the emitter, without knowing its inner emitter's type.
pub trait DeferredTarget {
    /// Read the first batch before any of it is transformed, so a rule that pairs two diagnostics
    /// knows both whichever comes first.
    fn prepare(&mut self, batch: &[DiagInner]);

    /// Transform `diag` and buffer the result, as a diagnostic on the streaming path is.
    fn transform(&mut self, diag: DiagInner);

    /// Buffer `diag` as rustc built it.
    fn keep_untransformed(&mut self, diag: DiagInner);

    /// How to tell a diagnostic at a check entry, which goes ahead of the others of its batch. A
    /// function rather than an answer, since the processing asks between two transforms.
    fn check_entry_lookup(&self) -> CheckEntryLookup;
}

/// The registered emitter, as the processing of the queue reaches it.
type SharedTarget = Mutex<dyn DeferredTarget + DynSend>;

thread_local! {
    /// The registration of [`TARGET`] when rustc runs on one thread.
    static LOCAL_TARGET: LocalSlot<SharedTarget> = const { RefCell::new(None) };
}

/// The emitter the queue is processed with, found on whichever thread runs the analysis.
static TARGET: Registry<SharedTarget> = Registry::new(&LOCAL_TARGET);

/// Register `target` as the emitter that processes the queue.
pub fn register_target<T: DeferredTarget + DynSend + 'static>(target: &Arc<Mutex<T>>) {
    let target: Arc<SharedTarget> = target.clone();
    TARGET.register(&target);
}

/// Whether a diagnostic arriving now must be queued, because the analysis is running.
pub fn is_deferring() -> bool {
    DEFERRING.load(Ordering::SeqCst)
}

/// Queue `diag` for the processing.
pub fn defer(diag: DiagInner) {
    lock_output(&QUEUE).push(diag);
}

/// Take every queued diagnostic, in arrival order, leaving the queue empty.
pub fn take_queued() -> Vec<DiagInner> {
    std::mem::take(&mut *lock_output(&QUEUE))
}

/// Replace the `required_analysis` provider with one that queues the diagnostics of the analysis.
/// Passed to the compiler as `Config::override_queries`.
pub fn override_required_analysis(_session: &Session, providers: &mut Providers) {
    let _ = ORIGINAL_REQUIRED_ANALYSIS.set(providers.queries.required_analysis);
    providers.queries.required_analysis = required_analysis_deferred;
}

/// Run the original `required_analysis` with the diagnostics queued, and transform the queue
/// ([`transform_queue`]) when `full_analysis` stops the crate right after the query. It stops a
/// crate whose query raised a fatal error or reported an error other than a lint's. Any other
/// crate keeps queueing through the lint passes that follow, for the `after_analysis` callback to
/// transform ([`transform_deferred`]).
///
/// Relies on (assumed from `rustc_interface::passes::full_analysis` on `nightly-2026-12-18`):
/// `full_analysis` calls `required_analysis` first, raises a fatal error right after it when
/// `has_errors_excluding_lint_errors()` holds, and otherwise returns to `rustc_driver`, which then
/// calls `after_analysis`.
///
/// Postcondition: when the wrapper returns or unwinds with a fatal error, the queue is open
/// (`DEFERRING` holds) exactly when the original returned and no error other than a lint's was
/// reported; otherwise the queue has been transformed.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/emitter/deferral.md` for the batches and the
/// unwinds.
fn required_analysis_deferred(tcx: TyCtxt<'_>, key: ()) {
    let original = *ORIGINAL_REQUIRED_ANALYSIS
        .get()
        .expect("the original required analysis is stored with the override");
    if registered_target().is_none() {
        return original(tcx, key);
    }

    DEFERRING.store(true, Ordering::SeqCst);
    let result = panic::catch_unwind(AssertUnwindSafe(|| original(tcx, key)));
    let unwound = match result {
        Ok(()) => None,
        Err(payload) if payload.is::<FatalErrorMarker>() => Some(payload),
        Err(payload) => {
            DEFERRING.store(false, Ordering::SeqCst);
            panic::resume_unwind(payload)
        }
    };
    // `full_analysis` raises a fatal error on this condition once the query returns, before the
    // `after_analysis` callback could transform the queue.
    let stops_here = unwound.is_some() || tcx.dcx().has_errors_excluding_lint_errors().is_some();
    if !stops_here {
        return;
    }
    // The queue is transformed even when the query unwound, and the query's own fatal error then
    // takes precedence over one the processing kept.
    let kept = transform_queue(tcx);
    if let Some(payload) = unwound.or(kept) {
        panic::resume_unwind(payload);
    }
}

/// End the queueing that [`override_required_analysis`] started and transform the queue in the
/// canonical order, resuming a fatal error the processing kept. A closed queue is left as it is,
/// as after a crate whose required analysis already transformed it.
///
/// Precondition: rustc's analysis has returned and no diagnostic lock is held, as in the
/// `after_analysis` callback; a call from the emitter would transform under rustc's lock.
/// Postcondition: the queue is closed (`DEFERRING` is false), and a second call does nothing.
pub fn transform_deferred(tcx: TyCtxt<'_>) {
    if !DEFERRING.swap(false, Ordering::SeqCst) {
        return;
    }
    if let Some(payload) = transform_queue(tcx) {
        panic::resume_unwind(payload);
    }
}

/// Stop queueing, then transform the queue in the canonical order ([`sort_canonically`],
/// [`preferred_first`]), and return a fatal error the processing kept, for the caller to resume.
fn transform_queue(tcx: TyCtxt<'_>) -> Option<Box<dyn Any + Send>> {
    DEFERRING.store(false, Ordering::SeqCst);
    let target = registered_target()?;

    // A query a transform forces may emit; that diagnostic finds the emitter locked and is queued,
    // to be taken in the next batch.
    let source_map = tcx.sess.source_map();
    // The lookup forces queries, so it is contained like a transform, and a fatal error it raises
    // stops the transforms and is resumed once the queue is buffered, so no diagnostic already
    // taken is lost.
    let fatal = RefCell::new(None);
    let is_check_entry = lock_output(&target).check_entry_lookup();
    let at_check_entry = |diag: &DiagInner| {
        contained_lookup(
            || {
                diag.span
                    .primary_span()
                    .is_some_and(|span| is_check_entry(tcx, span))
            },
            &fatal,
        )
    };
    let take_ordered = || {
        preferred_first(
            sort_canonically(take_queued(), |diag| diag, source_map, Spanless::ByContent),
            at_check_entry,
        )
    };
    let stopped = {
        let mut target = lock_output(&target);
        let mut first = Some(take_ordered());
        if let Some(first) = &first {
            // `prepare` forces queries; its own containment lets a fatal error through, which is
            // kept here, so the batch already taken is still buffered.
            let _ = unless_fatal(|| target.prepare(first), &fatal);
        }
        let take = || first.take().unwrap_or_else(take_ordered);
        // Once a lookup or `prepare` has kept a fatal error, nothing more is transformed, as after
        // a transform's own.
        let stop = || fatal.borrow().is_some();
        drain_queue(take, MAX_ROUNDS, stop, |diag, handling| match handling {
            Handling::Transform => target.transform(diag),
            Handling::KeepUntransformed => target.keep_untransformed(diag),
        })
    };
    stopped.or(fatal.into_inner())
}

/// The fatal error a step of the processing raised, kept for the caller to resume.
pub type KeptFatal = RefCell<Option<Box<dyn Any + Send>>>;

/// Run `lookup`, a yes-or-no question that forces compiler queries, through [`unless_fatal`],
/// answering no when it does not return.
///
/// Postcondition: the result is `lookup`'s answer when `fatal` was empty and `lookup` returned;
/// otherwise it is `false`, and `fatal` holds the first fatal error raised.
pub fn contained_lookup(lookup: impl FnOnce() -> bool, fatal: &KeptFatal) -> bool {
    unless_fatal(lookup, fatal).unwrap_or(false)
}

/// Run `step`, which forces compiler queries, unless an earlier step raised a fatal error. A panic
/// is contained, so the panic hook reports nothing; a fatal error is kept in `fatal`, for the
/// caller to resume once it has buffered what it holds, and no later step runs.
///
/// Postcondition: the result is `Some` of `step`'s result when `fatal` was empty and `step`
/// returned; otherwise it is `None`, `step` ran only if `fatal` was empty, and `fatal` holds the
/// first fatal error raised.
pub fn unless_fatal<R>(step: impl FnOnce() -> R, fatal: &KeptFatal) -> Option<R> {
    if fatal.borrow().is_some() {
        return None;
    }
    match panic::catch_unwind(AssertUnwindSafe(|| contain(step))) {
        Ok(Ok(result)) => Some(result),
        Ok(Err(_panic)) => None,
        Err(payload) => {
            *fatal.borrow_mut() = Some(payload);
            None
        }
    }
}

/// The registered emitter, while it is alive.
fn registered_target() -> Option<Arc<SharedTarget>> {
    TARGET.get()
}

/// How [`drain_queue`] hands an item on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handling {
    /// Transform the item.
    Transform,
    /// Keep the item as it was queued.
    KeepUntransformed,
}

/// Hand every item `take` yields to `handle`, in the order taken: the first `max_rounds` batches to
/// be transformed, and the rest, which only items queued while transforming can fill, to be kept
/// untransformed.
///
/// An unwind out of a transform stops the transforms: that item, the rest of its batch, and every
/// later batch are kept untransformed, and the payload is returned for the caller to resume. So
/// does `stop` holding before an item, as when a step outside the transforms kept a fatal error,
/// which the caller then resumes.
///
/// Postcondition: `take` is called until it yields an empty batch, and every item it yields is
/// handed to `handle` once, in the order taken, as `Transform` until the cap, an unwind, or the
/// first item before which `stop()` holds, and as `KeepUntransformed` from then on; the result is
/// the unwind's payload, or `None`.
pub fn drain_queue<T: Clone>(
    mut take: impl FnMut() -> Vec<T>,
    max_rounds: usize,
    stop: impl Fn() -> bool,
    mut handle: impl FnMut(T, Handling),
) -> Option<Box<dyn Any + Send>> {
    for _ in 0..max_rounds {
        let batch = take();
        if batch.is_empty() {
            return None;
        }
        let mut rest = batch.into_iter();
        while let Some(item) = rest.next() {
            if stop() {
                handle(item, Handling::KeepUntransformed);
                rest.for_each(|item| handle(item, Handling::KeepUntransformed));
                keep_remaining(&mut take, &mut handle);
                return None;
            }
            let kept = item.clone();
            let transformed =
                panic::catch_unwind(AssertUnwindSafe(|| handle(item, Handling::Transform)));
            if let Err(payload) = transformed {
                handle(kept, Handling::KeepUntransformed);
                rest.for_each(|item| handle(item, Handling::KeepUntransformed));
                keep_remaining(&mut take, &mut handle);
                return Some(payload);
            }
        }
    }
    keep_remaining(&mut take, &mut handle);
    None
}

/// Hand every item `take` still yields to `handle` as `KeepUntransformed`.
fn keep_remaining<T>(take: &mut impl FnMut() -> Vec<T>, handle: &mut impl FnMut(T, Handling)) {
    loop {
        let batch = take();
        if batch.is_empty() {
            return;
        }
        batch
            .into_iter()
            .for_each(|item| handle(item, Handling::KeepUntransformed));
    }
}
