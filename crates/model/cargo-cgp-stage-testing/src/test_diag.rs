//! A diagnostic that a test writes as data.

/// What the stages read of a diagnostic, over the test's own type of a place in the source.
///
/// Its default is a diagnostic without anything. So a test names only the parts that its stage
/// reads, and takes the others from `TestDiag::default()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestDiag<Place> {
    /// The number of its error code, such as 119 for `E0119`.
    pub code: Option<u32>,
    /// Its main message, or `None` where the compiler words it through a message type.
    pub message: Option<&'static str>,
    /// Its caret.
    pub caret: Option<Place>,
    /// The texts of its labels.
    pub labels: Vec<&'static str>,
    /// The places of its labels, without the caret.
    pub label_places: Vec<Place>,
    /// The texts of its notes and helps.
    pub notes: Vec<&'static str>,
    /// The places of its notes and helps.
    pub note_places: Vec<Place>,
    /// The arguments of its message, by name.
    pub arguments: Vec<(&'static str, &'static str)>,
}

// By hand, since a derived impl would ask the place for a default too.
impl<Place> Default for TestDiag<Place> {
    fn default() -> Self {
        Self {
            code: None,
            message: None,
            caret: None,
            labels: Vec::new(),
            label_places: Vec::new(),
            notes: Vec::new(),
            note_places: Vec::new(),
            arguments: Vec::new(),
        }
    }
}
