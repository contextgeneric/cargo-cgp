//! Tests for the decision on the enums that a derive rejected, over a program given as a list.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{
    ByteRangeReader, ByteRangeReaderComponent, HasSpanType, SpanTypeProviderComponent,
};
use cargo_cgp_rejected_derives::{
    HasLocalEnumType, LocalEnum, LocalEnumLister, LocalEnumListerComponent, RejectedEnums as _,
};
use cgp::prelude::*;

/// The enums of a program. A place is its bytes.
#[derive(HasField)]
struct ProgramCx {
    enums: Vec<LocalEnum<ProgramCx>>,
}

/// Gives the list back.
#[cgp_impl(new ListEnums)]
#[use_type(
    HasSpanType.{Span = ByteRange},
    HasLocalEnumType.{open LocalEnum},
)]
impl LocalEnumLister {
    fn local_enums(&self, #[implicit] enums: &Vec<LocalEnum>) -> Vec<LocalEnum> {
        enums.clone()
    }
}

/// Gives the place back, which is its bytes.
#[cgp_impl(new ReadRange)]
#[use_type(HasSpanType.{Span = ByteRange})]
impl ByteRangeReader {
    fn byte_range(span: Span) -> ByteRange {
        span
    }
}

delegate_components! {
    ProgramCx {
        SpanTypeProviderComponent: UseType<ByteRange>,
        LocalEnumListerComponent: ListEnums,
        ByteRangeReaderComponent: ReadRange,
    }
}

/// The bytes from `lo` to `hi`.
fn at(lo: u32, hi: u32) -> ByteRange {
    ByteRange { lo, hi }
}

/// The enum `path`, whose variants' names stand at `names`.
fn declared(path: &str, names: &[ByteRange]) -> LocalEnum<ProgramCx> {
    LocalEnum::<ProgramCx> {
        path: path.to_owned(),
        variant_names: names.to_vec(),
    }
}

/// Check that the errors at `rejections` reject the enums `expected` of a program with four enums,
/// two of which share a name.
fn check(rejections: &[ByteRange], expected: &[&str]) {
    let program = ProgramCx {
        enums: vec![
            declared("shop::Shape", &[at(10, 14), at(20, 24)]),
            declared("shop::Never", &[]),
            declared("mall::Shape", &[at(40, 44)]),
            declared("mall::Color", &[at(60, 63), at(70, 75)]),
        ],
    };
    assert_eq!(
        program.rejected_enums(rejections),
        expected,
        "{rejections:?}"
    );
}

// Property: an enum is rejected exactly when an error covers the whole name of one of its variants.
//   Each such enum is listed once, by its path, in the order of the program.
// Concern: two enums can share a name, and only one of them is rejected.
// Handled: the path tells them apart.
#[test]
fn an_enum_is_rejected_when_an_error_covers_a_variants_name() {
    check(&[], &[]);
    check(&[at(20, 38)], &["shop::Shape"]);
    check(&[at(40, 58)], &["mall::Shape"]);
    check(&[at(60, 63)], &["mall::Color"]);
    check(
        &[at(60, 68), at(10, 18), at(20, 38)],
        &["shop::Shape", "mall::Color"],
    );
    check(&[at(20, 38), at(40, 58)], &["shop::Shape", "mall::Shape"]);
    check(&[at(5, 80)], &["shop::Shape", "mall::Shape", "mall::Color"]);
}

// Concern: an error inside a variant, or beside it, could reject the enum that holds it.
// Handled: the error has to cover every byte of the name.
#[test]
fn an_error_on_a_part_of_a_name_rejects_nothing() {
    for rejection in [at(11, 18), at(8, 13), at(14, 20), at(24, 38), at(0, 5)] {
        check(&[rejection], &[]);
    }
}
