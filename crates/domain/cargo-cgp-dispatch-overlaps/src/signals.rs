//! What the messages of an `E0119` say of the two impls.

/// The conflict of two impls, as the messages of an `E0119` describe it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NamedConflict<'a> {
    /// The trait as the compiler prints it, without its arguments. It has a path where its own name
    /// is not enough, as `first::HasArea`.
    pub trait_name: Option<&'a str>,
    /// The type as the compiler prints it, without the associated types that an impl names it by,
    /// or `None` for a conflict that covers many types.
    pub self_ty: Option<&'a str>,
    /// Whether the conflict rests on what another crate may do. The impls of a type that the
    /// program defines conflict for what they are.
    pub is_open: bool,
}

/// Whether `text` is a note of an `E0119` on an impl that another crate may add, such as "upstream
/// crates may add a new impl of trait `HasFields` for type `f64` in future versions".
pub fn is_open_conflict_text(text: &str) -> bool {
    text.starts_with("upstream crates may add a new impl of trait")
        || text.starts_with("downstream crates may implement trait")
}
