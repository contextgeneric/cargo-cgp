//! What several causes share when one help or one headline states them together.

/// What several causes share when one sentence states them together. Two causes are stated together
/// when their groups are equal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// The kind of group, such as the fields that one struct lacks. No two kinds share a name.
    pub kind: &'static str,
    /// What the items belong to, such as the struct that lacks the fields.
    pub owner: String,
    /// A further part of the identity, such as the enum of a dispatched payload.
    pub detail: Option<String>,
}

impl Group {
    /// The group of `kind` on `owner`, without a detail.
    pub fn new(kind: &'static str, owner: &str) -> Self {
        Group {
            kind,
            owner: owner.to_owned(),
            detail: None,
        }
    }
}

/// Words a whole group over its items.
pub type WordGroup = fn(&Group, &[String]) -> String;

/// One cause's part in a group.
///
/// Property: for all `a` and `b` with `a.group == b.group`, `a.word` and `b.word` word the group
///   alike, so either one can word it.
#[derive(Debug, Clone)]
pub struct Grouped {
    /// The group.
    pub group: Group,
    /// What the cause adds to the group, or `None` where the group is worded without its items.
    pub item: Option<String>,
    /// The wording of the whole group over the items that its causes add.
    pub word: WordGroup,
}

/// One help of a cause.
#[derive(Debug, Clone)]
pub enum Help {
    /// A help worded whole, such as a near miss, which never merges with another.
    Whole(String),
    /// A help that causes of one group share.
    Grouped(Grouped),
    /// A cause's part in the help of a group that a program could not write as it stands. The group
    /// then has no help at all, since one with the other parts alone would pass for the whole fix.
    Unwritable(Group),
}
