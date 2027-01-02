//! Setting aside the parts of an expansion that `syn` or the printer does not know; see
//! `cgp-knowledge-base/cargo-cgp/implementation/expand-command.md`.

use proc_macro2::{Delimiter, Group, Span, TokenStream, TokenTree};
use quote::{format_ident, quote_spanned};
use syn::parse::{ParseStream, Parser};
use syn::visit_mut::VisitMut;
use syn::{Attribute, File, Item, Lit, Macro, MetaList};

/// An expansion that parsed, with the parts that had to be set aside for it.
pub struct KnownSource {
    /// The parsed source, with a placeholder in each block that was set aside.
    pub file: File,
    /// What stood in the block of each placeholder, as the compiler printed it.
    hidden: Vec<String>,
}

impl KnownSource {
    /// `printed`, the text of the file, with the hidden parts in place of their placeholders.
    pub fn restore(&self, printed: &str) -> String {
        let parts = self.hidden.iter().enumerate();
        parts.fold(printed.to_owned(), |text, (index, part)| {
            text.replace(&format!("{PLACEHOLDER}!({index});"), part)
        })
    }
}

/// Parse `source`, and set aside the contents of the innermost braces around each place that
/// cannot be parsed or printed. `None` when such a place stands in no braces, or when `source`
/// is no list of tokens.
///
/// Postcondition: the file holds no node that `syn` keeps as bare tokens, on which the printer
/// panics.
pub fn parse_known(source: &str) -> Option<KnownSource> {
    let mut file = File {
        shebang: None,
        attrs: Vec::new(),
        items: Vec::new(),
    };
    let mut hidden = Vec::new();
    let mut tokens = source.parse().ok()?;

    // Each round replaces the contents of braces that hold no placeholder alone, so the braces with
    // other contents grow fewer, and the loop ends. An item that parsed is not parsed again.
    while let Some(stop) = parse_items(tokens, &mut file) {
        let place = stop.unknown.byte_range().start;
        tokens = set_aside(stop.rest, place, source, &mut hidden)?;
    }
    Some(KnownSource { file, hidden })
}

/// Where the parsing of a list of items stopped.
struct Stop {
    /// The tokens from the item on that holds the unknown syntax.
    rest: TokenStream,
    /// The place of the unknown syntax.
    unknown: Span,
}

/// Add the items of `tokens` to `file`, up to the first one that cannot be parsed or printed.
fn parse_items(tokens: TokenStream, file: &mut File) -> Option<Stop> {
    let (attrs_before, items_before) = (file.attrs.len(), file.items.len());
    let mut stop = None;
    let items = |input: ParseStream<'_>| {
        file.attrs.extend(input.call(Attribute::parse_inner)?);
        while !input.is_empty() {
            let rest = input.fork();
            let unknown = match input.parse::<Item>() {
                Ok(mut item) => match first_unprintable(&mut item) {
                    None => {
                        file.items.push(item);
                        continue;
                    }
                    Some(place) => place,
                },
                Err(error) => error.span(),
            };
            let rest = rest.parse()?;
            stop = Some(Stop { rest, unknown });
            // The parser wants every token to be read.
            input.parse::<TokenStream>()?;
        }
        Ok(())
    };
    let result = items.parse2(tokens.clone());

    let Err(error) = result else {
        return stop;
    };
    // `syn` reports tokens that an item left over in some delimiters only now. Where that item is
    // the one that failed, or one after it, the stop is right. Otherwise an item that was added
    // lacks those tokens, so the round starts again at them.
    let unknown = error.span();
    if let Some(stop) = stop
        && let Some(first) = stop.rest.clone().into_iter().next()
        && unknown.byte_range().start >= first.span().byte_range().start
    {
        return Some(stop);
    }
    file.attrs.truncate(attrs_before);
    file.items.truncate(items_before);
    Some(Stop {
        rest: tokens,
        unknown,
    })
}

/// The name of the macro that a placeholder calls, which no program has.
const PLACEHOLDER: &str = "__cargo_cgp_unknown_syntax__";

/// `tokens` with a placeholder in the innermost braces around `place` that hold more than one. The
/// text in those braces goes from `source` to the end of `hidden`, without the space around it.
fn set_aside(
    tokens: TokenStream,
    place: usize,
    source: &str,
    hidden: &mut Vec<String>,
) -> Option<TokenStream> {
    let mut found = false;
    let tokens = tokens
        .into_iter()
        .map(|token| match token {
            TokenTree::Group(group) if !found && holds(&group, place) => {
                let contents = set_aside(group.stream(), place, source, hidden)
                    .or_else(|| hide_contents(&group, source, hidden));
                found = contents.is_some();
                let contents = contents.unwrap_or_else(|| group.stream());
                let mut changed = Group::new(group.delimiter(), contents);
                changed.set_span(group.span());
                TokenTree::Group(changed)
            }
            other => other,
        })
        .collect();
    found.then_some(tokens)
}

/// Whether `place` is between the delimiters of `group`. An error at the end of its contents is
/// reported at the closing one.
fn holds(group: &Group, place: usize) -> bool {
    let after_open = group.span_open().byte_range().end;
    (after_open..=group.span_close().byte_range().start).contains(&place)
}

/// The placeholder for the contents of `group`, whose text goes to the end of `hidden`. `None` when
/// `group` is no braces, or when it holds a placeholder already.
///
/// The placeholder is a macro call, which can stand as a statement and as an item of a module, an
/// impl, a trait, or an `extern` block. Its place is the closing brace, so an error at it leads to
/// the braces around these.
fn hide_contents(group: &Group, source: &str, hidden: &mut Vec<String>) -> Option<TokenStream> {
    let first = group.stream().into_iter().next();
    let is_hidden = first.is_some_and(|token| token.to_string() == PLACEHOLDER);
    if group.delimiter() != Delimiter::Brace || is_hidden {
        return None;
    }
    let (open, close) = (group.span_open(), group.span_close());
    let name = format_ident!("{PLACEHOLDER}", span = close);
    let index = proc_macro2::Literal::usize_unsuffixed(hidden.len());
    let contents = &source[open.byte_range().end..close.byte_range().start];
    hidden.push(contents.trim().to_owned());
    Some(quote_spanned!(close=> #name!(#index);))
}

/// The place of the first node in `item` that `syn` parsed as bare tokens, since it knows no
/// structure for them.
fn first_unprintable(item: &mut Item) -> Option<Span> {
    let mut search = FindBareTokens { found: None };
    search.visit_item_mut(item);
    search.found
}

/// The search for a node of bare tokens. The visits of `syn` reach the tokens of such a node by
/// [`visit_token_stream_mut`](VisitMut::visit_token_stream_mut).
struct FindBareTokens {
    found: Option<Span>,
}

impl VisitMut for FindBareTokens {
    fn visit_token_stream_mut(&mut self, tokens: &mut TokenStream) {
        if self.found.is_none() {
            self.found = tokens.clone().into_iter().next().map(|token| token.span());
        }
    }

    // The arguments of a macro, of an attribute, and of a literal are tokens too, which the printer
    // knows.
    fn visit_macro_mut(&mut self, _call: &mut Macro) {}

    fn visit_meta_list_mut(&mut self, _list: &mut MetaList) {}

    fn visit_lit_mut(&mut self, _literal: &mut Lit) {}
}
