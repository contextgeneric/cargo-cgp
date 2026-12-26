//! Naming a component in the attribute of a provider's impl, over the source text.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

/// The source that the attribute of a provider's impl is found in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttributeSource {
    /// The attribute holds the provider, as `#[cgp_impl(new GreetHello)]` does.
    HoldsProvider {
        /// The file up to the provider.
        before: String,
        /// The provider.
        provider: String,
    },
    /// The impl names its provider after `for`, under an attribute such as `#[cgp_provider]`.
    AboveImpl {
        /// The file up to the impl.
        before: String,
    },
}

/// Where the component goes in the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributePlace {
    /// Right after the provider that the attribute holds.
    AfterProvider,
    /// This many bytes before the impl.
    BeforeImpl(u32),
}

/// The attribute of a provider's impl, with its component named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeNaming {
    /// The attribute as a help writes it.
    pub text: String,
    /// The edit that names the component, as its place and the text that goes there, when the
    /// search found an attribute that takes it.
    pub insertion: Option<(AttributePlace, String)>,
}

/// The attribute in `source`, naming `component`, in the spelling that the program gave the macro.
/// `None` when no attribute opens before the provider that one has to hold.
///
/// An attribute that holds its provider keeps its text up to there, and the component follows:
/// `#[cgp_impl(new GreetHello: GreeterComponent)]`. The attribute of another impl takes the
/// component as its argument: `#[cgp_provider(GreeterComponent)]`. It is the last one before the
/// impl whose path ends in `provider`, with nothing but attributes and comments between the two.
/// `#[cgp_provider]` stands in the text, without an edit, when there is none, such as for an impl
/// whose own attribute is inside a `cfg_attr`.
///
/// Postcondition: neither an attribute of an earlier item nor one in a `//` comment is edited, as
/// long as no raw string with a quote or a backslash in it stands in an attribute between.
pub fn attribute_naming(source: &AttributeSource, component: &str) -> Option<AttributeNaming> {
    let before = match source {
        AttributeSource::HoldsProvider { before, provider } => {
            let opening = &before[before.rfind("#[")?..];
            return Some(AttributeNaming {
                text: format!("{opening}{provider}: {component})]"),
                insertion: Some((AttributePlace::AfterProvider, format!(": {component}"))),
            });
        }
        AttributeSource::AboveImpl { before } => before,
    };
    let found = before.rmatch_indices("#[").find_map(|(start, _)| {
        if is_in_line_comment(&before[..start]) || !leads_to_the_end(&before[start..]) {
            return None;
        }
        let attribute = &before[start + 2..];
        let path = attribute.split(['(', ']']).next()?;
        let macro_path = path.trim();
        macro_path
            .ends_with("provider")
            .then_some((start + 2 + path.len(), macro_path))
    });
    let macro_path = found.map_or("cgp_provider", |(_, macro_path)| macro_path);
    let insertion = found.and_then(|(path_end, _)| {
        let after = &before[path_end..];
        let (offset, text) = if after.starts_with(']') {
            (path_end, format!("({component})"))
        } else if let Some(inside) = after.strip_prefix('(')
            && inside.split(')').next()?.trim().is_empty()
        {
            (path_end + 1, component.to_owned())
        } else {
            return None;
        };
        let back = u32::try_from(before.len() - offset).ok()?;
        Some((AttributePlace::BeforeImpl(back), text))
    });
    Some(AttributeNaming {
        text: format!("#[{macro_path}({component})]"),
        insertion,
    })
}

/// Whether what follows `before` on its line is in a `//` comment. A `//` inside a string counts as
/// one too.
fn is_in_line_comment(before: &str) -> bool {
    let line = before.rsplit('\n').next().unwrap_or(before);
    line.contains("//")
}

/// Whether `text`, which starts at a `#[`, holds only attributes and comments up to its end, and
/// so belongs to the item that follows it.
///
/// Strings are read as ordinary ones, and a block comment ends at the first `*/`. A raw string with
/// a quote or a backslash in it can therefore be misread, and a comment inside another gives
/// `false` for an attribute that does belong to the item.
fn leads_to_the_end(text: &str) -> bool {
    let mut rest = text;
    // Invariant: only whole attributes and comments stand between the start of `text` and `rest`.
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            return true;
        }
        if rest.starts_with("//") {
            rest = rest.split_once('\n').map_or("", |(_, after)| after);
        } else if let Some(comment) = rest.strip_prefix("/*") {
            rest = comment.split_once("*/").map_or("", |(_, after)| after);
        } else if let Some(attribute) = rest.strip_prefix("#[")
            && let Some(end) = closing_bracket(attribute)
        {
            rest = &attribute[end + 1..];
        } else {
            return false;
        }
    }
}

/// The place in `text` of the `]` that closes a bracket opened before it. The brackets inside a
/// string do not count.
fn closing_bracket(text: &str) -> Option<usize> {
    let mut depth = 1;
    let mut in_string = false;
    let mut chars = text.char_indices();
    while let Some((place, c)) = chars.next() {
        match c {
            '"' => in_string = !in_string,
            // An escaped quote does not end the string.
            '\\' if in_string => {
                chars.next();
            }
            _ if in_string => {}
            '[' => depth += 1,
            ']' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some(place);
        }
    }
    None
}
