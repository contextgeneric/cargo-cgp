//! The borrowed form of a type.

/// The borrowed form an implicit argument takes for a field's type, which the `#[implicit]`
/// conversions accept: a `String` as `&str`, an `Option<String>` as `Option<&str>`, and any other
/// `T` as `&T`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum BorrowShape {
    /// A `String`, borrowed as `&str`.
    Str,
    /// An `Option<String>`, borrowed as `Option<&str>`.
    OptionStr,
    /// Any other type `T`, borrowed as `&T`.
    #[default]
    Ref,
}

/// The type an implicit argument writes to borrow a field of type `field_ty` in the form `shape`.
///
/// Postcondition: `"&str"` for `Str`, `"Option<&str>"` for `OptionStr`, and `&` followed by
/// `field_ty` for `Ref`.
pub fn borrowed_type(shape: BorrowShape, field_ty: &str) -> String {
    match shape {
        BorrowShape::Str => "&str".to_owned(),
        BorrowShape::OptionStr => "Option<&str>".to_owned(),
        BorrowShape::Ref => format!("&{field_ty}"),
    }
}
