//! `CanReadPartial` on the compiler's context, over the types that CGP's data derives generate.

use cargo_cgp_facts::CanResolveProjection as _;
use cargo_cgp_partial::{CanReadPartial as _, Marker, PartialKind, PartialMembers};
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_partial::support::with_subject;

/// A record and an enum of extensible data, and the type of a partial value of each: the builder
/// without a field, the one with every field, and the extractors with every variant.
const SHOP: &str = "use cgp::core::field::traits::{\n\
                    BuildField, ExtractField, HasBuilder, HasExtractor, HasExtractorMut,\n\
                    HasExtractorRef, IntoBuilder,\n\
                    };\n\
                    #[derive(CgpData)]\n\
                    pub struct Person<T> { pub name: String, pub tag: T }\n\
                    #[derive(CgpData)]\n\
                    pub enum Shape { Circle(u8), Square(String) }\n\
                    #[derive(CgpData)]\n\
                    pub struct Bare {}\n\
                    #[derive(CgpData)]\n\
                    pub enum Never {}\n\
                    pub type Empty = <Person<u8> as HasBuilder>::Builder;\n\
                    pub type Full = <Person<u8> as IntoBuilder>::Builder;\n\
                    pub type Whole = <Shape as HasExtractor>::Extractor;\n\
                    pub type Shared = <Shape as HasExtractorRef>::ExtractorRef<'static>;\n\
                    pub type Unique = <Shape as HasExtractorMut>::ExtractorMut<'static>;\n\
                    #[derive(CgpData)]\n\
                    pub struct Row<const N: usize> {}\n\
                    #[derive(CgpData)]\n\
                    pub struct Unit;\n\
                    pub struct __PartialNote;\n\
                    pub struct __PartialMemo { pub text: String }";

/// The kind of a partial value, its target by name, and each member with its state.
type Read<'a> = (PartialKind, &'a str, &'a [(&'a str, Marker)]);

/// Check what the compiler's context reads of the type that `ty`, a type or a chain of associated
/// types, stands for.
fn check_read(ty: &str, expected: Option<Read<'_>>) {
    with_subject(SHOP, &format!("Subject = {ty}"), |cx, subject, _| {
        let subject = cx.resolve_projection(subject).expect("the type");
        let read = cx.read_partial(subject).map(|read| {
            let target = with_forced_trimmed_paths!(read.target.to_string());
            (read.kind, target, read.members)
        });
        let expected = expected.map(|(kind, target, members)| {
            let members = members
                .iter()
                .map(|&(name, marker)| (name.to_owned(), marker))
                .collect();
            (kind, target.to_owned(), PartialMembers(members))
        });
        assert_eq!(read, expected, "reading `{ty}`");
    });
}

// Property: a builder reads back as its record, with each field set or not, in declaration order.
#[test]
fn a_builder_reads_back_with_the_fields_it_holds() {
    use Marker::{Nothing, Present};
    use PartialKind::Builder;
    let target = "Person<u8>";
    for (ty, name, tag) in [
        ("Empty", Nothing, Nothing),
        (
            "<Empty as BuildField<Symbol!(\"name\")>>::Output",
            Present,
            Nothing,
        ),
        (
            "<Empty as BuildField<Symbol!(\"tag\")>>::Output",
            Nothing,
            Present,
        ),
        ("Full", Present, Present),
    ] {
        check_read(ty, Some((Builder, target, &[("name", name), ("tag", tag)])));
    }
}

// Property: an extractor reads back as its enum, with how it holds the payloads, and with each
//   variant ruled out or not.
#[test]
fn an_extractor_reads_back_with_the_variants_it_can_yield() {
    use Marker::{Present, Void};
    use PartialKind::{Extractor, MutExtractor, RefExtractor};
    for (ty, kind, circle) in [
        ("Whole", Extractor, Present),
        (
            "<Whole as ExtractField<Symbol!(\"Circle\")>>::Remainder",
            Extractor,
            Void,
        ),
        ("Shared", RefExtractor, Present),
        (
            "<Shared as ExtractField<Symbol!(\"Circle\")>>::Remainder",
            RefExtractor,
            Void,
        ),
        ("Unique", MutExtractor, Present),
    ] {
        check_read(
            ty,
            Some((kind, "Shape", &[("Circle", circle), ("Square", Present)])),
        );
    }
}

// Property: a type that is no partial value reads as none, the record and the enum included.
#[test]
fn a_whole_value_is_no_partial_one() {
    for ty in ["Person<u8>", "Shape", "Bare", "Never", "Vec<Empty>", "u8"] {
        check_read(ty, None);
    }
}

// Property: the builder of a struct without fields and the extractor of an enum without variants
//   read back without a member, and with the struct's own arguments. The extractor reads as one
//   that owns its payloads, whether it borrows the enum or not.
#[test]
fn a_partial_value_without_members_reads_back() {
    use PartialKind::{Builder, Extractor};
    for (ty, kind, target) in [
        ("<Bare as HasBuilder>::Builder", Builder, "Bare"),
        ("<Unit as HasBuilder>::Builder", Builder, "Unit"),
        ("<Row<3> as HasBuilder>::Builder", Builder, "Row<3>"),
        ("<Never as HasExtractor>::Extractor", Extractor, "Never"),
        (
            "<Never as HasExtractorRef>::ExtractorRef<'static>",
            Extractor,
            "Never",
        ),
    ] {
        check_read(ty, Some((kind, target, &[])));
    }
}

// Property: a type of the program's own is no partial value for having a name like one.
#[test]
fn a_name_alone_makes_no_partial_value() {
    for ty in ["__PartialNote", "__PartialMemo"] {
        check_read(ty, None);
    }
}
