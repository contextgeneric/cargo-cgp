//! Naming a component in the attribute of a provider's impl, over the source text.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_item_names::CGP_IMPL_MACRO;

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
    /// The attribute is above the impl: a `#[cgp_provider]`, whose impl names its provider after
    /// `for`, or a `#[cgp_impl(new $provider)]` in a macro of the program, whose provider is an
    /// argument of the macro's call.
    AboveImpl {
        /// The file up to the impl.
        before: String,
    },
}

/// The attribute in `source`, naming `component`, in the spelling that the program gave the macro.
/// `None` when no attribute opens before the provider that one has to hold.
///
/// An attribute that holds its provider keeps its text up to there, and the component follows:
/// `#[cgp_impl(new GreetHello: GreeterComponent)]`. A `#[cgp_impl]` above the impl takes it at the
/// end of its argument in the same way. A provider attribute above the impl takes the component as
/// its argument: `#[cgp_provider(GreeterComponent)]`. The one above is the last before the impl
/// whose path ends in `cgp_impl` or `provider`, with nothing but attributes and comments between
/// the two. `#[cgp_provider]` stands for it when there is none, such as for an impl whose own
/// attribute is inside a `cfg_attr`.
///
/// Postcondition: the text is neither from an attribute of an earlier item nor from one in a `//`
/// comment, as long as neither a raw string with a quote or a backslash in it nor the character
/// `'"'` stands in an attribute between.
pub fn attribute_naming(source: &AttributeSource, component: &str) -> Option<String> {
    let before = match source {
        AttributeSource::HoldsProvider { before, provider } => {
            let opening = &before[before.rfind("#[")?..];
            return Some(format!("{opening}{provider}: {component})]"));
        }
        AttributeSource::AboveImpl { before } => before,
    };
    let named = before.rmatch_indices("#[").find_map(|(start, _)| {
        if is_in_line_comment(&before[..start]) || !leads_to_the_end(&before[start..]) {
            return None;
        }
        name_in_attribute(&before[start + 2..], component)
    });
    Some(named.unwrap_or_else(|| format!("#[cgp_provider({component})]")))
}

/// The attribute that opens before `attribute`, naming `component`. `None` for an attribute of
/// another macro.
fn name_in_attribute(attribute: &str, component: &str) -> Option<String> {
    let macro_path = attribute.split(['(', ']']).next()?.trim();
    if macro_path.ends_with(CGP_IMPL_MACRO) {
        let end = attribute[..closing_bracket(attribute)?].rfind(')')?;
        return Some(format!("#[{}: {component})]", &attribute[..end]));
    }
    macro_path
        .ends_with("provider")
        .then(|| format!("#[{macro_path}({component})]"))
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
/// a quote or a backslash in it can therefore be misread, and so can the character `'"'`. A comment
/// inside another gives `false` for an attribute that does belong to the item.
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
/// string do not count. The quote of the character `'"'` reads as the start of one.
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
