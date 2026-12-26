//! Recognizing the text of a bound or a type as an instance of one with parameters.

use cargo_cgp_rewrite::{split_generics, split_top_level};

/// Whether `bound`, as in `ShowAs<u8>: IsProviderFor<ShowerComponent, App, u8>`, is an instance of
/// `general`, as in `ShowAs<T>: IsProviderFor<ShowerComponent, C, T>`, where `params` are the names
/// `T` and `C`. Both are the compiler's text.
///
/// Postcondition: the two are the same text once each parameter stands for one text of its own in
/// all of its places. Two rules soften this. Lifetimes are not compared. The compiler leaves out a
/// last argument that is its parameter's default, so a parameter there may be missing in `bound`.
/// The text does not say what the default is, so the answer is `false` when the same parameter is
/// written in another place.
///
/// A parameter counts as the argument of a type or a trait, in a tuple, and behind a reference. In
/// a type of another form, such as an array, a function, or a trait object, it stands for itself
/// alone, and a lifetime does too. So the answer is `false` for an instance that has another text
/// there.
pub fn is_instance_of_bound(bound: &str, general: &str, params: &[String]) -> bool {
    let (Some((ty, trait_ref)), Some((general_ty, general_trait))) =
        (bound.split_once(": "), general.split_once(": "))
    else {
        return false;
    };
    let mut matcher = Matcher {
        params,
        given: Vec::new(),
    };
    matcher.takes(general_ty, ty) && matcher.takes(general_trait, trait_ref)
}

/// Whether the type `ty`, as in `App<u8>`, is an instance of `general`, as in `App<T>`, where
/// `params` are the names of the parameters, such as `T`. Both are the compiler's text, and they
/// compare as the types of [`is_instance_of_bound`] do.
pub fn is_instance_of_type(ty: &str, general: &str, params: &[String]) -> bool {
    let mut matcher = Matcher {
        params,
        given: Vec::new(),
    };
    matcher.takes(general, ty)
}

/// The text of an argument that the compiler leaves out. Only a parameter takes it.
const OMITTED: &str = "";

/// What each parameter stands for, as the comparison goes on.
struct Matcher<'a> {
    /// The names of the parameters.
    params: &'a [String],
    /// Each parameter met so far, with its text.
    given: Vec<(&'a str, &'a str)>,
}

impl<'a> Matcher<'a> {
    /// Whether `text` is an instance of `general`, with what the parameters stand for already.
    fn takes(&mut self, general: &'a str, text: &'a str) -> bool {
        let (general, text) = (general.trim(), text.trim());
        if is_lifetime(general) && is_lifetime(text) {
            return true;
        }
        if self.is_param(general) {
            let mut given = self.given.iter();
            return match given.find(|(param, _)| *param == general) {
                Some((_, earlier)) => *earlier == text,
                None => {
                    self.given.push((general, text));
                    true
                }
            };
        }
        if let (Some(general), Some(text)) = (general.strip_prefix('&'), text.strip_prefix('&')) {
            let (general, text) = (without_lifetime(general), without_lifetime(text));
            return match (general.strip_prefix("mut "), text.strip_prefix("mut ")) {
                (Some(general), Some(text)) => self.takes(general, text),
                (None, None) => self.takes(general, text),
                _ => false,
            };
        }
        if let (Some(general), Some(text)) = (tuple_items(general), tuple_items(text)) {
            return general.len() == text.len() && self.takes_each(&general, &text);
        }
        let Some((general_path, general_args)) = split_generics(general) else {
            return general == text;
        };
        let general_args = split_top_level(general_args);
        let (path, args) = match split_generics(text) {
            Some((path, args)) => (path, split_top_level(args)),
            None => (text, Vec::new()),
        };
        path == general_path
            && args.len() <= general_args.len()
            && self.takes_each(&general_args, &args)
            && general_args[args.len()..]
                .iter()
                .all(|omitted| self.takes(omitted, OMITTED))
    }

    /// Whether each of `texts` is an instance of the one of `generals` at its place.
    fn takes_each(&mut self, generals: &[&'a str], texts: &[&'a str]) -> bool {
        let mut pairs = generals.iter().zip(texts);
        pairs.all(|(general, text)| self.takes(general, text))
    }

    /// Whether `text` is the name of a parameter.
    fn is_param(&self, text: &str) -> bool {
        self.params.iter().any(|param| param == text)
    }
}

/// Whether `text` is a lifetime, as `'a`, and not a character, as the `'a'` that a `Symbol!` holds.
fn is_lifetime(text: &str) -> bool {
    text.strip_prefix('\'')
        .is_some_and(|name| !name.ends_with('\''))
}

/// The items of the tuple `text`, or `None` for another type.
fn tuple_items(text: &str) -> Option<Vec<&str>> {
    let items = text.strip_prefix('(')?.strip_suffix(')')?;
    Some(split_top_level(items))
}

/// The text behind a reference's `&`, without its lifetime.
fn without_lifetime(text: &str) -> &str {
    match text
        .strip_prefix('\'')
        .and_then(|rest| rest.split_once(' '))
    {
        Some((_, ty)) => ty,
        None => text,
    }
}
