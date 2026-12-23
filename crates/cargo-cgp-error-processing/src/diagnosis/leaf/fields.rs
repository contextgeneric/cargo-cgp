//! Causes in a struct's field: one that is absent, underived, of another type, or not `Copy`.

use cgp::prelude::*;

use crate::diagnosis::leaf::{CopiedFieldFix, FieldFix, FieldIssue};

/// A cause in a struct's field. Each variant has the name it has in
/// [`Leaf`](crate::diagnosis::Leaf), so the enum widens into that one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, CgpData)]
pub enum FieldLeaf {
    /// A field that is missing, or that its struct does not derive.
    Field(Field),
    /// A field of another type than the required one.
    FieldTypeMismatch(FieldTypeMismatch),
    /// Several fields that one struct does not derive.
    UnderivedFields(UnderivedFields),
    /// A field read by value whose type is not `Copy`.
    CopiedFieldNotCopy(CopiedFieldNotCopy),
}

/// A `HasField` bound the wiring needs. The emitter renders this as a clean, tree-first
/// diagnostic of its own, with a lead worded by the [`FieldIssue`] and a derive `help`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Field {
    /// The field name, decoded from its `Symbol!`, e.g. `height`.
    pub name: String,
    /// The struct the `HasField` bound lands on: the type that must carry (or derive) the
    /// field. Usually the checked context, but a nested getter can make it another type.
    pub owner: String,
    /// Whether the field is genuinely missing, present-but-underived, or behind a `Deref`.
    pub issue: FieldIssue,
    /// What the field's `help`s can name: whether adding it is confirmed to fix the cause, its
    /// type, and a similar field. It is not part of the leaf's identity (see [`FieldFix`]).
    pub fix: FieldFix,
}

/// A field that is present but carries the wrong type. The trait bound holds, and only the
/// `Value` projection fails: `<owner as HasField<name>>::Value == expected`, or the same on an
/// owned `#[implicit]` read's `ValueGetter`. The emitter words this as a `[CGP-E004]` main
/// message of its own.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FieldTypeMismatch {
    /// The field name, decoded from its `Symbol!`, e.g. `height`.
    pub name: String,
    /// The struct that carries the field, e.g. `Rectangle`.
    pub owner: String,
    /// The type the wiring requires the field to have, taken from the failing projection's
    /// right-hand side and rendered *un-normalized*, e.g. `f64` or
    /// `Pool<<App as HasDbType>::Db>`. Keeping the projection is deliberate: it names where the
    /// requirement comes from, so a reader is pointed at the wiring rather than left wondering
    /// why a type they never wrote is demanded of them.
    pub expected: String,
    /// What `expected` normalizes to, when normalizing changes it and reduces to a concrete
    /// type: `Some("Pool<Postgres>")` for `Pool<<App as HasDbType>::Db>`, and `None` for an
    /// `expected` that is already concrete or does not reduce. The un-normalized form alone
    /// says where the requirement comes from but not what it currently resolves to, and the two
    /// things in conflict are then never put side by side, so both are carried.
    pub expected_normalized: Option<String>,
    /// The type the field actually has, queried from the struct by `DefId`, e.g. `i32`.
    pub actual: String,
}

/// Several fields of one struct, each present but with no `HasField` implementation: the
/// coalesced form of two or more [`Field`] causes whose issue is [`FieldIssue::Present`]
/// on the same owner. `#[derive(HasField)]` derives an impl for *every* field, so several
/// underived fields on one struct are one mistake with one fix (the missing derive), and
/// reporting them as separate root causes would overstate the work. Built by
/// [`coalesce_underived_fields`](crate::diagnosis::coalesce_underived_fields), never by the
/// driver's classifier directly; the merged cause's tree still branches to the per-field
/// leaves, so each field stays visible in the chain.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnderivedFields {
    /// The field names with no `HasField` impl, in first-seen order, e.g.
    /// `["height", "width"]`.
    pub names: Vec<String>,
    /// The struct that carries the fields but not the derive, e.g. `Rectangle`.
    pub owner: String,
}

/// A field that a bare owned `#[implicit]` argument reads by value through `CopyField`, whose
/// type is not `Copy`. `CopyField`'s `ValueGetter` impl requires the field's type to be `Copy`,
/// so a `String` field read as `#[implicit] name: String` fails there.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CopiedFieldNotCopy {
    /// The field, e.g. `name`.
    pub field: String,
    /// The struct that holds it, e.g. `App`, or the struct a builder builds.
    pub owner: String,
    /// The field's type, e.g. `String`.
    pub field_ty: String,
    /// The borrow and the clone a `help` names. Like [`NearMiss`](super::NearMiss), it is not part
    /// of the leaf's identity.
    pub fix: CopiedFieldFix,
}
