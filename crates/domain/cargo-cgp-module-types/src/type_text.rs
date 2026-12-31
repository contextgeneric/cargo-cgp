//! Reading the types of modules in a type as the compiler prints it.

use crate::ModuleType;

/// A place in a printed type that stands for a module's type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mention<'a> {
    /// The associated type of the module's trait, as `<C as Tags<u8>>::Tagged<u32>`.
    Projection {
        /// The type that the trait is asked of, `C`.
        context: &'a str,
        /// The arguments of the trait, `<u8>`, or an empty text.
        trait_args: &'a str,
        /// The arguments of the associated type, `<u32>`, or an empty text.
        args: &'a str,
    },
    /// The inner item, as `tags_types::Tagged<<C as HasUnitType>::Unit, u8, u32>`.
    Inner {
        /// The arguments of the item with their brackets, or an empty text.
        args: &'a str,
    },
}

/// A printed type, with each place that stands for a module's type taken out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadType<'a> {
    /// The text between the places, so one more than the places.
    pub between: Vec<&'a str>,
    /// Each place, with the position of its type in the list.
    pub mentions: Vec<(usize, Mention<'a>)>,
}

/// Take the places that stand for one of `types` out of `text`. A place inside the arguments of
/// another one is not read.
///
/// Postcondition: the places and the texts between them give `text` back, in turn.
pub fn read_type<'a>(text: &'a str, types: &[ModuleType]) -> ReadType<'a> {
    let mut read = ReadType {
        between: Vec::new(),
        mentions: Vec::new(),
    };
    let mut from = 0;
    let mut at = 0;
    // Invariant: `text[..from]` is read, and no place begins between `from` and `at`.
    while let Some(next) = text[at..].chars().next() {
        let starts_name = !text[..at].ends_with(is_name_char);
        let found = types.iter().enumerate().find_map(|(index, ty)| {
            let (mention, len) = projection_at(&text[at..], ty)
                .or_else(|| starts_name.then(|| inner_at(&text[at..], ty)).flatten())?;
            Some((index, mention, len))
        });
        match found {
            Some((index, mention, len)) => {
                read.between.push(&text[from..at]);
                read.mentions.push((index, mention));
                at += len;
                from = at;
            }
            None => at += next.len_utf8(),
        }
    }
    read.between.push(&text[from..]);
    read
}

/// The associated type of `ty` that `text` begins with, and its length.
fn projection_at<'a>(text: &'a str, ty: &ModuleType) -> Option<(Mention<'a>, usize)> {
    let qualified = arguments_at(text);
    let inner = qualified.strip_prefix('<')?.strip_suffix('>')?;
    let (context, trait_ref) = split_at_as(inner)?;
    let trait_args = trait_ref.strip_prefix(ty.trait_path.as_str())?;
    if arguments_at(trait_args) != trait_args {
        return None;
    }
    let rest = text[qualified.len()..].strip_prefix("::")?;
    let rest = rest.strip_prefix(ty.name.as_str())?;
    if rest.starts_with(is_name_char) {
        return None;
    }
    let args = arguments_at(rest);
    let len = text.len() - rest.len() + args.len();
    Some((
        Mention::Projection {
            context,
            trait_args,
            args,
        },
        len,
    ))
}

/// The inner item of `ty` that `text` begins with, and its length.
fn inner_at<'a>(text: &'a str, ty: &ModuleType) -> Option<(Mention<'a>, usize)> {
    let rest = text.strip_prefix(ty.inner_path.as_str())?;
    if rest.starts_with(is_name_char) || rest.starts_with("::") {
        return None;
    }
    let args = arguments_at(rest);
    Some((Mention::Inner { args }, ty.inner_path.len() + args.len()))
}

/// The two sides of the ` as ` in `inner` that stands in no brackets.
fn split_at_as(inner: &str) -> Option<(&str, &str)> {
    let mut candidates = inner.match_indices(" as ");
    let (at, separator) = candidates.find(|&(at, _)| {
        let brackets = |open, close| {
            let count = |c| inner[..at].matches(c).count();
            count(open) == count(close)
        };
        // An arrow of a function type closes no bracket.
        let arrows = inner[..at].matches("->").count();
        let angles = inner[..at].matches('<').count() + arrows == inner[..at].matches('>').count();
        angles && brackets('(', ')') && brackets('[', ']')
    })?;
    Some((&inner[..at], &inner[at + separator.len()..]))
}

/// The arguments in angle brackets that `text` begins with, the brackets included, or an empty text
/// when it begins with none or does not close them.
fn arguments_at(text: &str) -> &str {
    if !text.starts_with('<') {
        return "";
    }
    let mut depth = 0usize;
    let mut before = ' ';
    for (at, c) in text.char_indices() {
        match c {
            '<' => depth += 1,
            '>' if before != '-' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return &text[..=at];
        }
        before = c;
    }
    ""
}

/// Whether `c` can be part of a name.
pub fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Whether `text` has `name` as a whole name.
pub fn has_name(text: &str, name: &str) -> bool {
    text.split(|c| !is_name_char(c)).any(|word| word == name)
}

/// The type that each qualified path in `text` is asked of: `C` for `<C as HasUnitType>::Unit`.
pub fn qualifying_types(text: &str) -> Vec<&str> {
    let openings = text.match_indices('<');
    openings
        .filter_map(|(at, _)| {
            let inner = arguments_at(&text[at..])
                .strip_prefix('<')?
                .strip_suffix('>')?;
            Some(split_at_as(inner)?.0)
        })
        .collect()
}
