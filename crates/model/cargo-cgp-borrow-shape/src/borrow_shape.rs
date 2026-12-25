//! The borrowed form of a type.

/// The borrowed form that an implicit argument or a getter's return takes for a field's type: a
/// `String` as `&str`, an `Option<String>` as `Option<&str>`, and any other `T` as `&T`. CGP's
/// macros convert the field to each of these forms.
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

/// The type that an implicit argument or a getter's return writes to borrow a field of type
/// `field_ty` in the form `shape`.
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
