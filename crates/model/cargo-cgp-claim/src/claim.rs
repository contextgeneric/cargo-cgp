//! What a handler that claims an input makes of it.

/// What a handler makes of an input it claims. A handler returns `Option<Claim<T>>`, whose `None`
/// means that the input is not its own, so `Option::or_else` tries the next handler and `?` leaves
/// the input to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Claim<T> {
    /// A consequence of something already reported, or a dead-end: nothing is produced.
    Drop,
    /// The handler's input, with what it makes of it.
    Take(T),
}

impl<T> Claim<T> {
    /// The claim with its value mapped.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Claim<U> {
        match self {
            Claim::Drop => Claim::Drop,
            Claim::Take(value) => Claim::Take(f(value)),
        }
    }
}
