//! A partial value of extensible data, named in words in place of its generated type.

use cargo_cgp_phrase::quoted_list;

/// A partial value an extensible-data operation runs on (a record builder or an enum extractor),
/// described by what it builds or matches and the state of each field or variant. Its type is one a
/// derive generates (`__PartialPerson<IsPresent, IsNothing>`), whose markers record each field's
/// state, so a chain names it in words instead: ``the builder of `Person` with `first_name` set``.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PartialValue {
    /// Whether it builds a record or matches an enum, and how it holds an enum's payloads.
    pub kind: PartialKind,
    /// The struct or enum it builds or matches, e.g. `Person`.
    pub target: String,
    /// The fields a builder holds, or the variants an extractor has ruled out, in declaration
    /// order.
    pub marked: Vec<String>,
    /// The fields a builder holds as optional (the optional builder's state), in declaration order.
    pub optional: Vec<String>,
}

/// What kind of partial value a [`PartialValue`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PartialKind {
    /// A record builder, from `builder()` or `into_builder()`.
    Builder,
    /// An enum extractor that owns its payloads, from `to_extractor()`.
    Extractor,
    /// An enum extractor over shared references, from `extractor_ref()`.
    RefExtractor,
    /// An enum extractor over mutable references, from `extractor_mut()`.
    MutExtractor,
}

impl PartialKind {
    /// What a partial value of this kind is called: `builder`, `extractor`, `reference extractor`,
    /// or `mutable reference extractor`.
    pub fn noun(self) -> &'static str {
        match self {
            PartialKind::Builder => "builder",
            PartialKind::Extractor => "extractor",
            PartialKind::RefExtractor => "reference extractor",
            PartialKind::MutExtractor => "mutable reference extractor",
        }
    }

    /// The [noun](Self::noun) with its indefinite article: `a builder`, `an extractor`.
    pub fn with_article(self) -> String {
        let noun = self.noun();
        let article = if noun.starts_with('e') { "an" } else { "a" };
        format!("{article} {noun}")
    }
}

impl PartialValue {
    /// The value in words: ``the builder of `Person` with `first_name` set``, or ``the extractor of
    /// `Shape` with `Circle` ruled out``.
    pub fn describe(&self) -> String {
        let target = &self.target;
        match self.kind {
            PartialKind::Builder => {
                let mut states = Vec::new();
                if !self.marked.is_empty() {
                    states.push(format!("{} set", quoted_list(&self.marked)));
                }
                if !self.optional.is_empty() {
                    states.push(format!("{} optional", quoted_list(&self.optional)));
                }
                if states.is_empty() {
                    format!("the builder of `{target}` with no field set")
                } else {
                    format!("the builder of `{target}` with {}", states.join(" and "))
                }
            }
            PartialKind::Extractor | PartialKind::RefExtractor | PartialKind::MutExtractor => {
                let noun = self.kind.noun();
                if self.marked.is_empty() {
                    format!("the {noun} of `{target}`")
                } else {
                    format!(
                        "the {noun} of `{target}` with {} ruled out",
                        quoted_list(&self.marked)
                    )
                }
            }
        }
    }
}
