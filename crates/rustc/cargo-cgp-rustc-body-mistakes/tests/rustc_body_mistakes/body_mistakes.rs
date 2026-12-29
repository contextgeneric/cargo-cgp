//! The questions on a body that handles errors or logs, answered by the compiler's context.

use cargo_cgp_body_mistakes::{
    BodySite, CanCheckFormatting as _, CanCheckLogValue as _, CanListErrorCalls as _,
    CanListLogCalls as _, CanListQuestionMarks as _, CanListRaisedSources as _,
    CanNameLifetimes as _, CanReadMatchedError as _, CanReadReturnedError as _,
    CanReadWrittenAlias as _, CanRecognizeErrorTrait as _, ErrorCallKind, WrittenAlias,
};
use cargo_cgp_facts::CanNameItem as _;
use cargo_cgp_rustc_testing::{definition_of, last_place_of};
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{Ty, TypeVisitableExt as _};
use rustc_span::def_id::DefId;
use rustc_span::{BytePos, Span};

use crate::rustc_body_mistakes::support::{ReaderCx, trait_named, with_items, with_subject};

/// The function of `site`, whether it is an item of a trait's impl, and whether a closure is
/// between.
fn site_of<'tcx>(cx: ReaderCx<'tcx>, site: BodySite<ReaderCx<'tcx>>) -> (String, bool, bool) {
    let function = cx.item_name(site.function);
    (function, site.impl_did.is_some(), site.in_closure)
}

/// The text of `ty` with each type by its own name.
fn text(ty: Ty<'_>) -> String {
    with_forced_trimmed_paths!(ty.to_string())
}

/// The last byte of the last `text` in `source`, where rustc puts the caret for a `?`.
fn end_of(cx: ReaderCx<'_>, source: &str, text: &str) -> Span {
    let whole = last_place_of(cx.tcx, source, text);
    whole.with_lo(whole.hi() - BytePos(1))
}

/// Functions with a `?`.
const ASKING: &str = "
    use core::num::ParseIntError;
    type Port = Result<u16, ParseIntError>;
    pub fn free(raw: &str) -> Port { Ok(raw.parse::<u16>()/*a*/?) }
    pub trait Load {
        fn load(&self, raw: &str) -> Port;
        fn given(&self, raw: &str) -> Port { Ok(raw.parse::<u16>()/*b*/?) }
    }
    impl Load for u8 {
        fn load(&self, raw: &str) -> Port {
            let run = || -> Port { Ok(raw.parse::<u16>()/*c*/?) };
            fn nested(raw: &str) -> Port { Ok(raw.parse::<u16>()/*d*/?) }
            Ok(raw.parse::<u16>()/*e*/? + run()? + nested(raw)?)
        }
    }
    pub async fn later(raw: &str) -> Port { Ok(raw.parse::<u16>()/*f*/?) }
    pub async fn blocks(raw: &str) -> Port {
        let block = async { Port::Ok(raw.parse::<u16>()/*n*/?) };
        let run = async |raw: &str| -> Port { Ok(raw.parse::<u16>()/*o*/?) };
        Ok(block.await? + run(raw).await?)
    }
    pub fn chained(raw: Result<Port, ParseIntError>) -> Port { Ok(raw/*g*/?/*h*/?) }
    pub fn unread(raw: &str) -> Port { let parse = |raw: &str| raw.parse::<u16>(); Ok(parse(raw)/*i*/?) }
    pub fn optional(raw: Option<u16>) -> Option<u16> { Some(raw/*j*/?) }
    pub fn lent() -> Result<u16, &'static str> { Ok(Err::<u16, &'static str>(\"none\")/*k*/?) }
    pub const LATE: fn(&str) -> Port = |raw: &str| Ok(raw.parse::<u16>()/*l*/?);
    macro_rules! asked { ($raw:expr, $ty:ty) => { $raw.parse::<$ty>()/*m*/? }; }
    pub fn by_macro(raw: &str) -> Result<(u16, f64), Box<dyn core::error::Error>> {
        Ok((asked!(raw, u16), asked!(raw, f64)))
    }";

// Property: a `?` is found at its own place, with the function around it through a closure and an
//   `async` block, whether one of these is between, which the body of an `async` function is not,
//   and the impl that has that function. Its error is given when its operand reads as a `Result`,
//   without its lifetimes.
// Concern: the `?`s of a chain share their start, and one contains the other.
// Handled: the caret is the last byte of the one that it is about.
#[test]
fn a_question_mark_is_found_at_its_end() {
    let error = Some("ParseIntError");
    with_items(ASKING, |cx, source| {
        for (mark, function, in_impl, in_closure, error) in [
            ("/*a*/?", "free", false, false, error),
            ("/*b*/?", "given", false, false, error),
            ("/*c*/?", "load", true, true, error),
            ("/*d*/?", "nested", false, false, error),
            ("/*e*/?", "load", true, false, error),
            ("/*f*/?", "later", false, false, error),
            ("/*n*/?", "blocks", false, true, error),
            ("/*o*/?", "blocks", false, true, error),
            ("/*g*/?", "chained", false, false, error),
            ("/*h*/?", "chained", false, false, error),
            ("/*i*/?", "unread", false, false, None),
            ("/*j*/?", "optional", false, false, None),
            ("/*k*/?", "lent", false, false, Some("&str")),
            ("/*l*/?", "LATE", false, true, error),
        ] {
            let found = cx.question_marks_at(end_of(cx, source, mark));
            let [found] = found.as_slice() else {
                panic!("one `?` is at `{mark}`: {found:?}");
            };
            let site = (function.to_owned(), in_impl, in_closure);
            assert_eq!(site_of(cx, found.site), site, "`{mark}`");
            assert_eq!(found.error.map(text).as_deref(), error, "`{mark}`");
        }
        let elsewhere = last_place_of(cx.tcx, source, "raw.parse::<u16>()/*a*/");
        assert_eq!(cx.question_marks_at(elsewhere), []);
    });
}

// Property: the `?`s that one macro writes share a place, and all of them are listed there, in the
//   order of the body.
#[test]
fn the_question_marks_of_one_macro_are_all_listed() {
    with_items(ASKING, |cx, source| {
        let found = cx.question_marks_at(end_of(cx, source, "/*m*/?"));
        let errors: Vec<_> = found.iter().map(|mark| mark.error.map(text)).collect();
        let expected = ["ParseIntError", "ParseFloatError"].map(|error| Some(error.to_owned()));
        assert_eq!(errors, expected);
    });
}

/// Calls of the traits that raise and wrap errors, by hand and by the magic methods.
const RAISING: &str = "
    use core::num::{ParseFloatError, ParseIntError};
    pub trait HasFault { type Error; }
    pub trait CanRaiseFault<S>: HasFault { fn raise_error(source: S) -> <Self as HasFault>::Error; }
    pub trait Work<S> {
        fn free(raw: Result<u16, ParseIntError>) -> Result<u16, S>;
        fn closure(raw: Result<u16, ParseIntError>) -> Result<u16, S>;
        fn typed(raw: Result<u16, ParseIntError>) -> Result<u16, S>;
        fn wrapped(raw: Result<u16, S>) -> Result<u16, S>;
        fn unmatched(raw: ParseIntError) -> S;
        fn in_match(raw: Option<u16>, error: ParseIntError) -> Result<u16, S>;
        fn in_arm(outer: Result<u16, String>, raw: Result<u16, ParseIntError>) -> Result<u16, S>;
        fn wrapped_raise(raw: Result<u16, ParseIntError>) -> Result<u16, S>;
    }
    impl<C: CanRaiseError<ParseIntError> + CanWrapError<u8>> Work<C::Error> for C {
        fn free(raw: Result<u16, ParseIntError>) -> Result<u16, C::Error> {
            match raw { Ok(raw) => Ok(raw), Err(e) => Err(<C as CanRaiseError<_>>::raise_error(/*a*/e)) }
        }
        fn closure(raw: Result<u16, ParseIntError>) -> Result<u16, C::Error> {
            raw.map_err(|e| <C as CanRaiseError<_>>::raise_error(/*b*/e))
        }
        fn typed(raw: Result<u16, ParseIntError>) -> Result<u16, C::Error> {
            match raw { Ok(raw) => Ok(raw), Err(e) => Err(<C as CanRaiseError<ParseIntError>>::raise_error(/*c*/e)) }
        }
        fn wrapped(raw: Result<u16, C::Error>) -> Result<u16, C::Error> {
            match raw { Ok(raw) => Ok(raw), Err(e) => Err(<C as CanWrapError<u8>>::wrap_error(/*d*/e, 1)) }
        }
        fn unmatched(raw: ParseIntError) -> C::Error { C::raise_error(/*e*/raw) }
        fn in_match(raw: Option<u16>, error: ParseIntError) -> Result<u16, C::Error> {
            match raw { Some(raw) => Ok(raw), None => Err(<C as CanRaiseError<_>>::raise_error(/*f*/error)) }
        }
        fn in_arm(outer: Result<u16, String>, raw: Result<u16, ParseIntError>) -> Result<u16, C::Error> {
            match outer {
                Ok(_) => match raw { Ok(raw) => Ok(raw), Err(e) => Err(<C as CanRaiseError<_>>::raise_error(/*k*/e)) },
                Err(_) => Ok(0),
            }
        }
        fn wrapped_raise(raw: Result<u16, ParseIntError>) -> Result<u16, C::Error> {
            match raw {
                Ok(raw) => Ok(raw),
                Err(e) => Err(<C as CanWrapError<u8>>::wrap_error(<C as CanRaiseError<_>>::raise_error(/*l*/e), 1)),
            }
        }
    }
    macro_rules! raised {
        ($raw:expr) => {
            match $raw { Ok(raw) => Ok(raw), Err(e) => Err(<C as CanRaiseError<_>>::raise_error(/*j*/e)) }
        };
    }
    pub trait Twice<S> {
        fn earlier(raw: Result<u16, ParseIntError>) -> Result<u16, S>;
        fn later(raw: Result<f64, ParseFloatError>) -> Result<f64, S>;
    }
    impl<C: CanRaiseError<ParseIntError> + CanRaiseError<ParseFloatError>> Twice<C::Error> for C {
        fn earlier(raw: Result<u16, ParseIntError>) -> Result<u16, C::Error> { raised!(raw) }
        fn later(raw: Result<f64, ParseFloatError>) -> Result<f64, C::Error> { raised!(raw) }
    }
    pub fn own<C: CanRaiseFault<u8>>() -> <C as HasFault>::Error {
        <C as CanRaiseFault<_>>::raise_error(/*g*/1_u8)
    }
    #[cgp_fn]
    #[handle_error(ParseIntError, ParseFloatError)]
    pub fn magic(&self, raw: &str) -> Result<f64, Error> {
        let level = raw.parse::<u16>()/*h*/.raise_error()?;
        let scale = raw.parse::<f64>()/*i*/.raise_error()?;
        Ok(scale + f64::from(level))
    }";

/// The calls that overlap the last `text`: the kind, the function, whether it is in an impl, and
/// whether a closure is between, with the error of the `match` around each.
type FoundCall = (ErrorCallKind, String, bool, bool, Option<String>);
fn calls_at(cx: ReaderCx<'_>, source: &str, text_at: &str) -> Vec<FoundCall> {
    let found = cx.error_calls_at(last_place_of(cx.tcx, source, text_at));
    found
        .into_iter()
        .map(|call| {
            let (function, in_impl, in_closure) = site_of(cx, call.site);
            let error = cx.matched_error(call.call).map(text);
            (call.kind, function, in_impl, in_closure, error)
        })
        .collect()
}

// Property: a call counts when it goes through one of CGP's own traits by a qualified path, as a
//   raise when its source is written as `_`, and as a wrap. Its error is read from the `match` that
//   binds it, when that takes a `Result` apart that can be read, as one that holds the abstract
//   error cannot. Another `match` around the call does not count.
// Concern: a program's own trait with a function of the name is no such trait.
// Handled: the trait is compared with its crate.
#[test]
fn a_call_is_found_by_the_trait_of_its_path() {
    use ErrorCallKind::{UntypedRaise, Wrap};
    let error = Some("ParseIntError".to_owned());
    with_items(RAISING, |cx, source| {
        for (at, expected) in [
            ("/*a*/", Some((UntypedRaise, "free", false, error.clone()))),
            ("/*b*/", Some((UntypedRaise, "closure", true, None))),
            ("/*c*/", None),
            ("/*d*/", Some((Wrap, "wrapped", false, None))),
            ("/*e*/", None),
            ("/*f*/", Some((UntypedRaise, "in_match", false, None))),
            ("/*g*/", None),
            (
                "/*k*/",
                Some((UntypedRaise, "in_arm", false, error.clone())),
            ),
        ] {
            let expected = expected.map(|(kind, function, in_closure, error)| {
                (kind, function.to_owned(), true, in_closure, error)
            });
            let expected: Vec<FoundCall> = expected.into_iter().collect();
            assert_eq!(calls_at(cx, source, at), expected, "`{at}`");
        }
    });
}

// Property: a raise inside a wrap has the error of the `match`, and the wrap around it, which takes
//   what the raise gives, has none.
#[test]
fn a_wrapped_raise_has_the_error() {
    with_items(RAISING, |cx, source| {
        let found: Vec<_> = calls_at(cx, source, "/*l*/")
            .into_iter()
            .map(|(kind, _, _, _, error)| (kind, error))
            .collect();
        let expected = [
            (ErrorCallKind::Wrap, None),
            (
                ErrorCallKind::UntypedRaiseAndWrap,
                Some("ParseIntError".to_owned()),
            ),
        ];
        assert_eq!(found, expected);
    });
}

// Property: the calls that one macro writes share a place, and all of them are listed there, in the
//   order of the bodies. Each has the error of the `match` in its own body.
#[test]
fn the_calls_of_one_macro_are_all_listed() {
    with_items(RAISING, |cx, source| {
        let expected = [("earlier", "ParseIntError"), ("later", "ParseFloatError")];
        let expected = expected.map(|(function, error)| {
            let kind = ErrorCallKind::UntypedRaise;
            (
                kind,
                function.to_owned(),
                true,
                false,
                Some(error.to_owned()),
            )
        });
        assert_eq!(calls_at(cx, source, "/*j*/"), expected);
    });
}

// Property: a magic method's call stands at its name, and its `match` is the one that the macro
//   writes for its own receiver.
#[test]
fn a_magic_method_reads_its_own_receiver() {
    with_items(RAISING, |cx, source| {
        for (at, error) in [("/*h*/", "ParseIntError"), ("/*i*/", "ParseFloatError")] {
            let whole = last_place_of(cx.tcx, source, &format!("{at}.raise_error"));
            let name = whole.with_lo(whole.hi() - BytePos(11));
            let found = cx.error_calls_at(name);
            let shortest = found.iter().min_by_key(|call| call.length);
            let call = shortest.expect("the macro writes the call at the name");
            assert_eq!(call.kind, ErrorCallKind::UntypedRaise);
            assert_eq!(site_of(cx, call.site), ("magic".to_owned(), true, false));
            let read = cx.matched_error(call.call).map(text);
            assert_eq!(read.as_deref(), Some(error), "`{at}`");
        }
    });
}

// Property: the error that a function returns is the second type of its `Result`, also through an
//   alias or an associated type, and that of the future's `Result` for an `async` function. It
//   stays an associated type where the function writes one, also where a bound fixes it. There is
//   none for another type. The error has no lifetimes.
// Concern: a constant can hold a `?` too, and the compiler panics when it is asked for the
//   signature of one.
// Handled: a definition without a signature has no such error, whatever its type is.
#[test]
fn a_function_returns_the_error_of_its_result() {
    let items = "
        pub type Port<E> = Result<u16, E>;
        pub trait Give { type Given; }
        impl Give for u8 { type Given = Result<u16, u8>; }
        pub fn plain() -> Result<u16, String> { Ok(1) }
        pub fn aliased() -> Port<bool> { Ok(1) }
        pub fn abstracted<C: HasErrorType>() -> Result<u16, C::Error> { Ok(1) }
        impl<E> Give for Option<E> { type Given = Result<u16, E>; }
        pub fn projected() -> <u8 as Give>::Given { Ok(1) }
        pub fn over<C: HasErrorType>() -> <Option<C::Error> as Give>::Given { Ok(1) }
        pub fn pinned<C: HasErrorType<Error = String>>() -> Result<u16, C::Error> { Ok(1) }
        pub fn open<C: Give>(given: C::Given) -> C::Given { given }
        pub fn lent<'a>(raw: &'a str) -> Result<u16, &'a str> { Err(raw) }
        pub fn kept<'a>(raw: &'a str) -> Result<u16, &'a str> where 'a: 'a { Err(raw) }
        pub fn optional() -> Option<u16> { None }
        pub async fn later(raw: &str) -> Result<u16, &str> { Err(raw) }
        pub async fn later_optional() -> Option<u16> { None }
        pub fn future() -> impl Future<Output = Result<u16, u8>> { async { Ok(1) } }
        pub fn nothing() {}
        pub const PORT: Port<u8> = Ok(1);
        pub static SHARED: Port<u8> = Ok(1);";
    with_items(items, |cx, _| {
        for (function, expected) in [
            ("plain", Some("String")),
            ("aliased", Some("bool")),
            ("abstracted", Some("<C as HasErrorType>::Error")),
            ("projected", Some("u8")),
            ("over", Some("<C as HasErrorType>::Error")),
            ("pinned", Some("<C as HasErrorType>::Error")),
            ("open", None),
            ("later", Some("&str")),
            ("later_optional", None),
            ("future", None),
            ("optional", None),
            ("nothing", None),
            ("PORT", None),
            ("SHARED", None),
        ] {
            let error = cx.returned_error(definition_of(cx.tcx, function)).map(text);
            assert_eq!(error.as_deref(), expected, "`{function}`");
        }
        for function in ["lent", "kept", "later"] {
            let error = cx.returned_error(definition_of(cx.tcx, function));
            let error = error.expect("it returns a `Result`");
            // The trimmed printing leaves the lifetime of a reference out.
            assert_eq!(error.to_string(), "&str", "`{function}`");
        }
    });
}

/// The impl of the one trait `trait_name` of the program.
fn impl_of(cx: ReaderCx<'_>, trait_name: &str) -> DefId {
    let trait_did = trait_named(cx.tcx, trait_name);
    let mut impls = cx.tcx.all_impls(trait_did);
    let found = impls.next().expect("the trait has an impl");
    assert_eq!(impls.next(), None);
    found
}

// Property: the sources are those of the impl's own bounds by the one asked for of CGP's two
//   traits, one for each bound. A supertrait's is not listed, and an associated type stays one.
//   Every lifetime is erased, one that the bound ranges over included.
#[test]
fn an_impl_raises_the_sources_of_its_own_bounds() {
    let items = "
        use core::str::FromStr;
        pub trait CanLoad: CanRaiseError<u64> {}
        pub trait Work<O> {}
        impl<'a, C, O> Work<O> for (&'a C, O)
        where
            C: CanRaiseError<String> + CanRaiseErrorWithContext<&'a str> + CanLoad + Clone,
            C: CanRaiseError<<u16 as FromStr>::Err> + CanWrapError<bool>,
            O: CanRaiseError<String> + for<'b> CanRaiseError<&'b u8>,
        {}";
    with_items(items, |cx, _| {
        for (with_context, expected) in [
            (true, vec!["&str"]),
            (
                false,
                vec!["String", "<u16 as FromStr>::Err", "String", "&u8"],
            ),
        ] {
            let found = cx.raised_sources(impl_of(cx, "Work"), with_context);
            assert!(found.iter().all(|source| !source.has_escaping_bound_vars()));
            let found: Vec<String> = found.into_iter().map(text).collect();
            assert_eq!(found, expected, "{with_context}");
        }
    });
}

// Property: only CGP's own `HasErrorType` is the trait of the abstract error.
#[test]
fn the_trait_of_the_abstract_error_is_known_by_its_crate() {
    let items = "pub mod own { pub trait HasErrorType { type Error; } }";
    with_items(items, |cx, _| {
        let own = definition_of(cx.tcx, "own::HasErrorType");
        assert!(!cx.is_error_type_trait(own));
        assert!(!cx.is_error_type_trait(trait_named(cx.tcx, "CanWrapErrorWithContext")));
        let of_cgp = cx.tcx.all_traits_including_private().find(|&trait_did| {
            trait_did != own && cx.tcx.item_name(trait_did).as_str() == "HasErrorType"
        });
        assert!(cx.is_error_type_trait(of_cgp.expect("the program uses CGP")));
    });
}

/// Functions that log.
const LOGGING: &str = "
    use cgp::core::log::LogValue;
    #[cgp_type] pub trait HasUserType { type User; }
    #[cgp_fn]
    #[handle_log]
    pub fn fields<T: LogValue>(&self, count: &&u32, item: T, #[implicit] size: u8) {
        /*a*/log_info!(count = count, item = item, r#type = 1_u64, size = size; \"fields\");
    }
    #[cgp_fn]
    #[handle_log]
    #[use_type(HasUserType.User)]
    #[uses(HasUserType<User: LogValue>)]
    pub fn typed(&self, user: &User) {
        /*b*/log_warn!(user = user; \"typed\");
    }
    #[cgp_fn]
    #[handle_log]
    pub fn inside(&self, count: u32) {
        let run = |count: u16| { /*c*/log_info!(count = count; \"closure\"); };
        run(1);
        let make = |count: u32| count;
        /*d*/log_info!(made = make(count); \"unread\");
        /*e*/log_info!(\"none\");
    }
    macro_rules! two_calls {
        ($name:ident) => {
            #[cgp_fn]
            #[handle_log]
            pub fn $name(&self, id: u8, user: &'static str) {
                /*f*/log_info!(id = id; \"first\");
                /*g*/log_info!(user = user, id = id; \"second\");
            }
        };
    }
    two_calls!(greet);
    two_calls!(welcome);
    macro_rules! repeated {
        ($($name:ident: $ty:ty,)*) => {
            $(#[cgp_fn] #[handle_log] pub fn $name(&self, value: &$ty) { /*j*/log_info!($name = value; \"one\"); })*
        };
    }
    repeated!(port: u16, rate: f64,);
    #[cgp_fn]
    #[handle_log]
    pub fn short(&self, first: u8, second: u8, last: u8) {
        /*i*/log_info!(?first, second = %second, last = last; \"short\");
    }
    pub trait HasItem { type Item; }
    impl<T> HasItem for Vec<T> { type Item = T; }
    #[cgp_fn]
    #[handle_log]
    #[use_type(HasUserType.User)]
    #[uses(HasUserType<User: LogValue>)]
    pub fn stands(&self, item: &<Vec<u8> as HasItem>::Item, list: &cgp::core::log::LogOption<<Vec<u8> as HasItem>::Item>, user: &<Vec<User> as HasItem>::Item) {
        /*k*/log_info!(item = item, list = list, user = user; \"stands\");
    }
    #[cgp_fn]
    #[handle_log]
    #[use_type(HasUserType.{User = u8})]
    pub fn pinned(&self, user: &User) { /*l*/log_info!(user = user; \"pinned\"); }
    #[doc(hidden)]
    pub mod private { pub struct Account; }
    impl core::fmt::Display for private::Account {
        fn fmt(&self, _: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { Ok(()) }
    }
    impl LogValue for private::Account {
        fn log_value(&self) -> cgp::core::log::LogPrimitive<'_> { cgp::core::log::LogPrimitive::Absent }
    }
    #[cgp_fn]
    #[handle_log]
    #[use_type(HasUserType.{User = private::Account})]
    pub fn from_hidden(&self, user: &User) { /*s*/log_info!(user = user; \"from_hidden\"); }
    #[cgp_fn]
    #[handle_log]
    pub fn open<I: Iterator<Item: LogValue>>(&self, item: &I::Item) { /*m*/log_info!(item = item; \"open\"); }
    #[cgp_module]
    #[handle_log]
    #[use_type(HasUserType.User)]
    pub mod shop {
        use super::HasUserType;
        pub struct Plain { pub id: u8 }
        pub struct Held { pub user: User }
        pub fn own(&self, plain: &Plain, held: &Held) {
            /*n*/log_info!(plain = plain, held = held; \"own\");
        }
    }
    impl core::fmt::Display for shop::Plain {
        fn fmt(&self, _: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { Ok(()) }
    }
    impl<U> core::fmt::Display for shop::shop_types::Held<U> {
        fn fmt(&self, _: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { Ok(()) }
    }
    impl LogValue for shop::Plain {
        fn log_value(&self) -> cgp::core::log::LogPrimitive<'_> { cgp::core::log::LogPrimitive::Absent }
    }
    impl<U> LogValue for shop::shop_types::Held<U> {
        fn log_value(&self) -> cgp::core::log::LogPrimitive<'_> { cgp::core::log::LogPrimitive::Absent }
    }
    pub struct Pair<A, B>(pub A, pub B);
    pub struct Named<'a, A> { pub left: A, pub right: &'a str }
    #[cgp_fn]
    #[handle_log]
    #[use_type(HasUserType.User)]
    #[uses(HasUserType<User: LogValue>)]
    pub fn parts(
        &self,
        (a, .., b, c): (u8, u16, u32, &u64),
        &(d, _): &(i8, u8),
        Pair(e, (f, _)): &Pair<User, (i16, u8)>,
        Named { right: g, left, .. }: Named<'_, i32>,
        h @ _: i64,
    ) {
        /*o*/log_info!(a = a, b = b, c = c, d = d, e = e, f = f, g = g, left = left, h = h; \"parts\");
    }
    #[async_trait]
    #[cgp_fn]
    #[handle_log]
    pub async fn later(&self, (first, _): (&u8, u16), last: u32) {
        /*p*/log_info!(first = first, last = last; \"later\");
    }
    pub enum Only { One(u8) }
    #[cgp_fn]
    #[handle_log]
    pub fn unread(&self, Only::One(id): Only, pairs: &[(u8, u16)]) {
        let run = |(port, _): (u16, u8)| { /*q*/log_info!(port = port; \"closure\"); };
        run((1, 2));
        for (item, _) in pairs { /*r*/log_info!(id = id, item = item; \"unread\"); }
    }
    pub fn by_hand(count: &u32) { let _ = count as &dyn LogValue; }
    #[cgp_fn]
    #[handle_log]
    pub fn lent(&self, text: core::fmt::Arguments<'_>, nick: cgp::core::log::LogOption<&str>, raw: &str) {
        let copy = format_args!(\"{raw}\");
        /*h*/log_info!(text = text, nick = nick, copy = copy; \"lent\");
    }";

/// Where rustc puts the caret for a field of the log call after the last `text`: at the `!` of the
/// call. When a macro of the program writes the call, the place is in what its `nth` use wrote.
fn caret_of(cx: ReaderCx<'_>, source: &str, text: &str, nth: usize) -> Span {
    let log_macros = ["log_info!", "log_warn!"].map(|name| format!("{text}{name}"));
    let written = log_macros.iter().find(|written| source.contains(*written));
    let written = written.expect("a log call follows the text");
    let bang = end_of(cx, source, written);
    let mut uses: Vec<Span> = Vec::new();
    for expr in cargo_cgp_rustc_bodies::local_body_exprs(cx.tcx) {
        let place = expr.span.source_callsite();
        if (expr.span.lo(), expr.span.hi()) == (bang.lo(), bang.hi())
            && uses.iter().all(|other| other.source_callsite() != place)
        {
            uses.push(expr.span);
        }
    }
    uses[nth]
}

/// The key of each field with its type.
type FoundFields = Vec<(String, Option<String>)>;

/// The calls at the caret of the log call after `text`: the function of each, whether a closure is
/// between, and the fields.
fn log_calls(
    cx: ReaderCx<'_>,
    source: &str,
    text: &str,
    nth: usize,
) -> Vec<(String, bool, FoundFields)> {
    let calls = cx.log_calls_at(caret_of(cx, source, text, nth));
    let calls = calls.into_iter().map(|call| {
        let (function, in_impl, in_closure) = site_of(cx, call.site);
        assert!(in_impl, "`{text}`");
        let fields = call.fields.into_iter();
        let fields = fields.map(|field| (field.key, field.ty.map(self::text)));
        (function, in_closure, fields.collect())
    });
    calls.collect()
}

/// The fields as [`log_calls`] gives them.
fn fields(list: &[(&str, Option<&str>)]) -> FoundFields {
    let owned = |(key, ty): &(&str, Option<&str>)| ((*key).to_owned(), ty.map(str::to_owned));
    list.iter().map(owned).collect()
}

// Property: the log call at the caret has its fields by their keys, with the type that the function
//   writes for a parameter or for the part of one that a pattern takes, without references, and
//   with none for a value that cannot be read, as what a closure's pattern or that of an enum
//   takes. An associated type reads as the type that it stands for, also inside another type, and
//   stays where the bounds leave it open, and where it stands for the inner struct of a
//   `#[cgp_module]`. A field with a shorthand is left out, and the others keep their keys.
// Concern: the module around that struct is hidden, and a program can hide a module of its own.
// Handled: only a module with the name that the macro gives counts.
#[test]
fn a_log_call_has_its_fields_and_their_keys() {
    with_items(LOGGING, |cx, source| {
        for (at, function, in_closure, expected) in [
            (
                "/*a*/",
                "fields",
                false,
                fields(&[
                    ("count", Some("u32")),
                    ("item", Some("T")),
                    ("type", Some("u64")),
                    ("size", Some("u8")),
                ]),
            ),
            (
                "/*b*/",
                "typed",
                false,
                fields(&[("user", Some("<__Context__ as HasUserType>::User"))]),
            ),
            ("/*c*/", "inside", true, fields(&[("count", Some("u16"))])),
            ("/*d*/", "inside", false, fields(&[("made", None)])),
            ("/*e*/", "inside", false, fields(&[])),
            ("/*i*/", "short", false, fields(&[("last", Some("u8"))])),
            (
                "/*k*/",
                "stands",
                false,
                fields(&[
                    ("item", Some("u8")),
                    ("list", Some("LogOption<u8>")),
                    ("user", Some("<__Context__ as HasUserType>::User")),
                ]),
            ),
            ("/*l*/", "pinned", false, fields(&[("user", Some("u8"))])),
            (
                "/*s*/",
                "from_hidden",
                false,
                fields(&[("user", Some("Account"))]),
            ),
            (
                "/*n*/",
                "own",
                false,
                fields(&[
                    ("plain", Some("Plain")),
                    ("held", Some("<__Context__ as Shop>::Held")),
                ]),
            ),
            (
                "/*o*/",
                "parts",
                false,
                fields(&[
                    ("a", Some("u8")),
                    ("b", Some("u32")),
                    ("c", Some("u64")),
                    ("d", Some("i8")),
                    ("e", Some("<__Context__ as HasUserType>::User")),
                    ("f", Some("i16")),
                    ("g", Some("str")),
                    ("left", Some("i32")),
                    ("h", Some("i64")),
                ]),
            ),
            (
                "/*p*/",
                "later",
                false,
                fields(&[("first", Some("u8")), ("last", Some("u32"))]),
            ),
            ("/*q*/", "unread", true, fields(&[("port", None)])),
            (
                "/*r*/",
                "unread",
                false,
                fields(&[("id", None), ("item", None)]),
            ),
            (
                "/*m*/",
                "open",
                false,
                fields(&[("item", Some("<I as Iterator>::Item"))]),
            ),
        ] {
            let expected = vec![(function.to_owned(), in_closure, expected)];
            assert_eq!(log_calls(cx, source, at, 0), expected, "`{at}`");
        }
        let by_hand = last_place_of(cx.tcx, source, "count as &dyn LogValue");
        assert_eq!(cx.log_calls_at(by_hand), []);
    });
}

// Property: a value is the variable of its key exactly when it is a variable, a constant, or a
//   static that has the key for a name, a reference to one, or what one refers to. A raw key is
//   compared by its name.
// Concern: `*held` can be the value inside a guard, and the shorthand would log the guard.
// Handled: only the dereference of a reference counts.
#[test]
fn a_value_is_the_variable_of_its_key_by_its_name() {
    let items = "
        #[derive(Clone, Copy)]
        pub struct User { pub id: u8 }
        pub fn make() -> u8 { 1 }
        pub const LIMIT: u8 = 1;
        pub static COUNT: u8 = 1;
        pub mod other { pub const LIMIT: u8 = 1; }
        #[cgp_fn]
        #[handle_log]
        pub fn values(&self, id: u8, user: User, #[implicit] size: u8, r#type: u8) {
            let count = 1_u8;
            /*a*/log_info!(
                id = id, size = size, count = count, by_ref = &count, id2 = &id, r#type = r#type,
                name = id, made = make(), user = user.id, count2 = count;
                \"values\"
            );
            /*b*/log_info!(id = &&id, count = id; \"others\");
        }
        #[cgp_fn]
        #[handle_log]
        pub fn places(&self, lent: &u8, twice: &&u8, held: Box<u8>, inside: &Box<u8>) {
            /*c*/log_info!(
                lent = *lent, twice = **twice, again = *lent, held = *held, inside = **inside;
                \"dereferenced\"
            );
            /*d*/log_info!(lent = &*lent, LIMIT = LIMIT, COUNT = COUNT; \"more\");
            /*e*/log_info!(LIMIT = other::LIMIT, MAX = LIMIT, COUNT = &COUNT; \"paths\");
        }
    ";
    with_items(items, |cx, source| {
        for (at, expected) in [
            ("/*a*/", &["id", "size", "count", "type"][..]),
            ("/*b*/", &["id"]),
            ("/*c*/", &["lent", "twice"]),
            ("/*d*/", &["lent", "LIMIT", "COUNT"]),
            ("/*e*/", &["COUNT"]),
        ] {
            let calls = cx.log_calls_at(caret_of(cx, source, at, 0));
            let [call] = calls.as_slice() else {
                panic!("one call is there: {calls:?}");
            };
            let found = call.fields.iter().filter(|field| field.is_variable_of_key);
            let found: Vec<&str> = found.map(|field| &*field.key).collect();
            assert_eq!(found, expected, "`{at}`");
        }
    });
}

// Property: two calls that a macro of the program writes stand apart, and so do the calls of two
//   uses of it. Those that one use repeats at one place are all listed there, in the order of the
//   bodies.
#[test]
fn the_calls_of_a_macro_are_told_apart_by_their_place() {
    with_items(LOGGING, |cx, source| {
        let one = |function: &str, list: &[(&str, Option<&str>)]| {
            (function.to_owned(), false, fields(list))
        };
        for (nth, function) in [(0, "greet"), (1, "welcome")] {
            let first = one(function, &[("id", Some("u8"))]);
            assert_eq!(log_calls(cx, source, "/*f*/", nth), [first]);
            let second = one(function, &[("user", Some("str")), ("id", Some("u8"))]);
            assert_eq!(log_calls(cx, source, "/*g*/", nth), [second]);
        }
        let repeated = [
            one("port", &[("port", Some("u16"))]),
            one("rate", &[("rate", Some("f64"))]),
        ];
        assert_eq!(log_calls(cx, source, "/*j*/", 0), repeated);
    });
}

// Property: the type of a field holds no lifetime of its function, also when a parameter's type has
//   one inside it.
// Concern: such a type would break the precondition of `is_log_value`, on which the compiler
//   panics.
// Handled: the lifetimes that the signature binds are erased with the others, so each type can be
//   checked.
#[test]
fn a_field_type_holds_no_lifetime_of_its_function() {
    with_items(LOGGING, |cx, source| {
        let calls = cx.log_calls_at(caret_of(cx, source, "/*h*/", 0));
        let [call] = calls.as_slice() else {
            panic!("one call is there: {calls:?}");
        };
        let mut found = Vec::new();
        for field in &call.fields {
            let ty = field.ty.expect("the type is read");
            assert!(!ty.has_escaping_bound_vars(), "{ty}");
            assert!(cx.is_log_value(ty, call.site.function), "{ty}");
            found.push(text(ty));
        }
        assert_eq!(found, ["Arguments<'_>", "LogOption<&str>", "Arguments<'_>"]);
    });
}

// Property: a type can be logged by an impl, or by a bound of the function or of the impl around
//   it, and not by a bound of another function.
#[test]
fn a_type_can_be_logged_where_a_bound_says_so() {
    let items = "
        use cgp::core::log::LogValue;
        pub struct User;
        pub trait Show<T> { fn show<U: LogValue>(&self, item: &T, other: &U); fn hide<V>(&self, item: &V); }
        impl<T: LogValue> Show<T> for u8 {
            fn show<U: LogValue>(&self, _item: &T, _other: &U) {}
            fn hide<V>(&self, _item: &V) {}
        }";
    with_items(items, |cx, _| {
        let of = impl_of(cx, "Show");
        let functions: Vec<DefId> = cx.tcx.associated_item_def_ids(of).to_vec();
        let [show, hide] = functions[..] else {
            panic!("the impl has two functions");
        };
        let input = |function: DefId, at: usize| {
            let inputs = cx.tcx.fn_sig(function).instantiate_identity();
            let ty = inputs.skip_norm_wip().inputs().skip_binder()[at];
            cx.tcx.erase_and_anonymize_regions(ty.peel_refs())
        };
        assert!(cx.is_log_value(input(show, 1), show), "the impl's bound");
        assert!(cx.is_log_value(input(show, 2), show), "its own bound");
        assert!(!cx.is_log_value(input(hide, 1), hide), "no bound");
        assert!(cx.is_log_value(cx.tcx.types.u32, hide), "an impl");
        let user = cx.tcx.type_of(definition_of(cx.tcx, "User"));
        let user = user.instantiate_identity().skip_norm_wip();
        assert!(!cx.is_log_value(user, show), "neither");
    });
}

// Property: a type implements each formatting trait by its impls alone.
#[test]
fn a_type_is_formatted_by_its_impls() {
    let items = "#[derive(Debug)] pub struct Shown; pub struct Hidden;";
    for (alias, debug, display) in [
        ("Subject = u8", true, true),
        ("Subject = Shown", true, false),
        ("Subject = Hidden", false, false),
        ("Subject = core::fmt::Arguments<'static>", true, true),
        ("Subject = Option<Hidden>", false, false),
        ("Subject<T> = T", false, false),
        ("Subject<T> = Vec<T>", false, false),
    ] {
        with_subject(items, alias, |cx, ty, _| {
            assert_eq!(cx.implements_debug(ty), debug, "`{alias}`");
            assert_eq!(cx.implements_display(ty), display, "`{alias}`");
        });
    }
}

// Property: an associated type is read with its trait and the type that it is of, whatever it
//   stands for, and a hidden type is told from it. Any other type names itself, also an alias of
//   the program and a type with an associated type inside.
#[test]
fn a_type_is_read_as_the_program_writes_it() {
    let items = "pub type Port = u16; pub fn hidden() -> impl Copy { 1_u8 }";
    for (alias, expected) in [
        (
            "Subject<C> = <C as HasErrorType>::Error",
            Some(("Error", "HasErrorType", "C")),
        ),
        (
            "Subject = <Vec<u8> as IntoIterator>::Item",
            Some(("Item", "IntoIterator", "Vec<u8>")),
        ),
        ("Subject<C> = Vec<<C as HasErrorType>::Error>", None),
        ("Subject<C> = C", None),
        ("Subject = Port", None),
    ] {
        with_subject(items, alias, |cx, ty, _| {
            let found = cx.written_alias(ty).map(|written| match written {
                WrittenAlias::<ReaderCx<'_>>::Associated {
                    item,
                    trait_did,
                    self_ty,
                } => (cx.item_name(item), cx.item_name(trait_did), text(self_ty)),
                WrittenAlias::<ReaderCx<'_>>::Other => panic!("`{alias}` hides no type"),
            });
            let expected = expected.map(|(item, of, ty)| {
                let own = str::to_owned;
                (own(item), own(of), own(ty))
            });
            assert_eq!(found, expected, "`{alias}`");
        });
    }
    with_items(items, |cx, _| {
        let output = cx.tcx.fn_sig(definition_of(cx.tcx, "hidden"));
        let output = output.instantiate_identity().skip_norm_wip().output();
        let found = cx.written_alias(output.skip_binder());
        assert!(matches!(found, Some(WrittenAlias::<ReaderCx<'_>>::Other)));
    });
}

// Property: each lifetime that was erased from a type has a name of its own, in the order of the
//   type, apart from that of a trait object. A type without one is left.
// Concern: a function pointer binds lifetimes itself.
// Handled: only an erased one is named.
#[test]
fn the_erased_lifetimes_of_a_type_are_named() {
    let items = "pub struct Two<'a, 'b>(pub &'a str, pub &'b str);";
    for (alias, expected) in [
        ("Subject<'a> = &'a str", Some((vec!["'a"], "&'a str"))),
        ("Subject = &'static str", Some((vec!["'a"], "&'a str"))),
        (
            "Subject<'x> = Two<'x, 'x>",
            Some((vec!["'a", "'b"], "Two<'a, 'b>")),
        ),
        (
            "Subject<'x> = Option<Vec<&'x u8>>",
            Some((vec!["'a"], "std::option::Option<std::vec::Vec<&'a u8>>")),
        ),
        ("Subject = Box<dyn core::fmt::Debug>", None),
        ("Subject = fn(&u8) -> &u8", None),
        ("Subject = String", None),
    ] {
        with_subject(items, alias, |cx, ty, _| {
            let erased = cx.tcx.erase_and_anonymize_regions(ty);
            let found = cx.with_named_lifetimes(erased);
            let found = found.map(|(names, ty)| (names, ty.to_string()));
            let expected = expected.map(|(names, ty)| {
                (
                    names.into_iter().map(str::to_owned).collect(),
                    ty.to_owned(),
                )
            });
            assert_eq!(found, expected, "`{alias}`");
        });
    }
}

// Property: a function takes the context when it has a receiver, also in a provider, where
//   `#[cgp_impl]` renames it, and not when its first parameter is another one.
#[test]
fn a_function_with_a_receiver_takes_the_context() {
    let items = "
        use core::num::ParseIntError;
        type Port = Result<u16, ParseIntError>;
        #[cgp_component(PortParser)]
        pub trait CanParsePort {
            fn with(&self, raw: &str) -> Port;
            fn without(raw: &str) -> Port;
        }
        #[cgp_impl(new Ask)]
        impl PortParser {
            fn with(&self, raw: &str) -> Port { Ok(raw.parse::<u16>()/*a*/?) }
            fn without(raw: &str) -> Port { Ok(raw.parse::<u16>()/*b*/?) }
        }
        #[cgp_impl(new AskNamed)]
        impl<Context> PortParser for Context {
            fn with(&self, raw: &str) -> Port { Ok(raw.parse::<u16>()/*c*/?) }
            fn without(raw: &str) -> Port { Ok(raw.parse::<u16>()/*d*/?) }
        }
        #[cgp_fn]
        pub fn receiver(&self, raw: &str) -> Port { Ok(raw.parse::<u16>()/*e*/?) }
        #[cgp_fn]
        pub fn free(raw: &str) -> Port { Ok(raw.parse::<u16>()/*f*/?) }";
    with_items(items, |cx, source| {
        for (mark, expected) in [
            ("/*a*/?", true),
            ("/*b*/?", false),
            ("/*c*/?", true),
            ("/*d*/?", false),
            ("/*e*/?", true),
            ("/*f*/?", false),
        ] {
            let found = cx.question_marks_at(end_of(cx, source, mark));
            assert_eq!(found[0].site.takes_context, expected, "`{mark}`");
        }
    });
}
