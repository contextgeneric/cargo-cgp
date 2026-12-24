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
/// impl whose path ends in `provider`, and `#[cgp_provider]` stands in the text when there is none.
///
/// The search reads the text alone, so it takes one of an earlier impl, or one in a comment, when
/// the impl's own is written in another form, such as inside a `cfg_attr`.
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
