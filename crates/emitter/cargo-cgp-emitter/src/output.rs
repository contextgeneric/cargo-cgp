//! The emitter's output half: the real inner emitter and the diagnostics buffered for it.
//!
//! The emitter holds every diagnostic until its flush, so a crash in the compiler would print
//! rustc's crash report before the diagnostics that preceded it, and an unwinding flush could print
//! them only afterwards. To keep rustc's order, the panic hook must be able to emit the buffer
//! before the report, so this state lives behind a shared lock that the emitter registers for the
//! hook to reach from whichever thread panics ([`register_output`], [`flush_registered_output`]).
//! The passes that run after name resolution reach the buffer the same way
//! ([`with_registered_buffer`]). The one over the wiring's names also records there the
//! requirements that a wrong name leaves unprovable, and the provider headers that it reported.

use std::cell::RefCell;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use cargo_cgp_buffer::BufEntry;
use cargo_cgp_stage::UnprovableRequirement;
use rustc_data_structures::marker::DynSend;
use rustc_errors::emitter::Emitter;
use rustc_span::def_id::DefId;

use crate::deferred::take_queued;
use crate::{LocalSlot, Registry};

/// The inner emitter and the buffered diagnostics, shared between the emitter and the panic hook.
pub struct Output<E> {
    /// The compiler's own emitter for the active error format, which renders every diagnostic.
    pub inner: E,
    /// Every diagnostic kept so far, in the order kept, held until the flush so separate failures
    /// sharing one root cause can be coalesced into one block. The compiler streams diagnostics one
    /// at a time with no end-of-compilation hook, so a headline listing every consumer one mistake
    /// breaks can only be built once they have all arrived, which is why the emitter flushes from
    /// its `Drop`. A coalescible [`BufEntry::Resolved`] joins the group of every failure it shares
    /// a root cause with, and a [`BufEntry::Pending`] goes when another states its mistake.
    /// Anything else is emitted at its own place in the flush's order.
    pub buffer: Vec<BufEntry>,
    /// The requirements that wiring entries with an unresolved key or value leave unprovable,
    /// recorded by the name-resolution pass after expansion. The resolver's step drops a later
    /// `E0275` overflow on one as that entry's consequence, unless the walk of the wiring explains
    /// it.
    pub unprovable_requirements: Vec<UnprovableRequirement>,
    /// The impls of the provider headers whose derived component a pass after expansion reported,
    /// so the emitter drops a later error on the same header.
    pub early_headers: Vec<DefId>,
}

/// Lock `output`, recovering it if a panic poisoned the lock: the state stays usable, and the
/// diagnostics in it are still worth printing.
pub fn lock_output<T: ?Sized>(output: &Mutex<T>) -> MutexGuard<'_, T> {
    output.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the panic hook and the passes after name resolution can do with a registered output without
/// knowing its emitter type.
trait RegisteredOutput {
    /// Emit every buffered diagnostic as rustc built it, emptying the buffer.
    fn flush_on_crash(&mut self);

    /// The buffered diagnostics, to reshape in place.
    fn buffer_mut(&mut self) -> &mut Vec<BufEntry>;

    /// The requirements recorded as unprovable, to add to.
    fn unprovable_requirements_mut(&mut self) -> &mut Vec<UnprovableRequirement>;

    /// The headers recorded as reported, to add to.
    fn early_headers_mut(&mut self) -> &mut Vec<DefId>;
}

impl<E: Emitter> RegisteredOutput for Output<E> {
    fn flush_on_crash(&mut self) {
        // A crash leaves no room for the flush's own rendering, which could panic again and abort,
        // so every entry goes out untransformed.
        for entry in std::mem::take(&mut self.buffer) {
            self.inner.emit_diagnostic(entry.untransformed(None));
        }
    }

    fn buffer_mut(&mut self) -> &mut Vec<BufEntry> {
        &mut self.buffer
    }

    fn unprovable_requirements_mut(&mut self) -> &mut Vec<UnprovableRequirement> {
        &mut self.unprovable_requirements
    }

    fn early_headers_mut(&mut self) -> &mut Vec<DefId> {
        &mut self.early_headers
    }
}

/// The registered output, as the panic hook and the passes after name resolution reach it.
type SharedOutput = Mutex<dyn RegisteredOutput + DynSend>;

thread_local! {
    /// The registration of [`REGISTERED`] when rustc runs on one thread.
    static LOCAL_OUTPUT: LocalSlot<SharedOutput> = const { RefCell::new(None) };
}

/// The output of the emitter the compiler installed, for the panic hook on whichever thread
/// panics.
static REGISTERED: Registry<SharedOutput> = Registry::new(&LOCAL_OUTPUT);

/// Register `output` as the one the panic hook flushes.
pub fn register_output<E: Emitter + DynSend + 'static>(output: &Arc<Mutex<Output<E>>>) {
    let output: Arc<SharedOutput> = output.clone();
    REGISTERED.register(&output);
}

/// Emit the registered output's buffered diagnostics, and the diagnostics still queued during
/// the analysis after them, untransformed. Called by the panic hook on a crash, before rustc's
/// report, on the thread that panicked. Does nothing when no output is registered, or when the
/// output is locked, since the emitter is then mid-way through writing it.
pub fn flush_registered_output() {
    let Some(output) = REGISTERED.get() else {
        return;
    };
    let mut guard = match output.try_lock() {
        Ok(guard) => guard,
        Err(std::sync::TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
        Err(std::sync::TryLockError::WouldBlock) => return,
    };
    // A crash during the analysis leaves its diagnostics in the queue, ahead of the report too.
    for diag in take_queued() {
        guard.buffer_mut().push(BufEntry::Plain(Box::new(diag)));
    }
    guard.flush_on_crash();
}

/// Run `f` on the buffered diagnostics of the registered output, under its lock, or return `None`
/// when no output is registered. `f` must not run compiler queries: one that emits a
/// diagnostic would try to take the same lock.
pub fn with_registered_buffer<R>(f: impl FnOnce(&mut Vec<BufEntry>) -> R) -> Option<R> {
    with_registered_output(|output| f(output.buffer_mut()))
}

/// Add `requirements` to the unprovable requirements of the registered output, if one is
/// registered.
pub fn record_unprovable_requirements(requirements: Vec<UnprovableRequirement>) {
    with_registered_output(|output| output.unprovable_requirements_mut().extend(requirements));
}

/// Add the impls of `headers` to the headers that the registered output knows as reported, if one
/// is registered.
pub fn record_early_headers(headers: Vec<DefId>) {
    with_registered_output(|output| output.early_headers_mut().extend(headers));
}

/// Run `f` on the registered output, under its lock, or return `None` when no output is registered.
fn with_registered_output<R>(f: impl FnOnce(&mut dyn RegisteredOutput) -> R) -> Option<R> {
    let output = REGISTERED.get()?;
    let mut guard = lock_output(&output);
    Some(f(&mut *guard))
}
