//! Reading what a diagnostic prints beyond its place, code, and main message, as the detail that
//! breaks the last tie in the canonical order.
//!
//! Each part has a function of its own, and [`detail`] puts the parts in their order.

use rustc_errors::{CodeSuggestion, DiagInner, DiagMessage, MultiSpan, Suggestions};
use rustc_span::Span;
use rustc_span::source_map::SourceMap;

use crate::order::{macro_calls, place};

/// The content of `diag` beyond its primary span, code, and main message, in a fixed order and
/// with every span read within its file: each span label, each child with its level, messages,
/// and primary span, each suggestion with its message and edits, the message arguments sorted by
/// name, and then the parts added after those, so they break only a tie the earlier parts leave:
/// the level, the lint, each child's span labels, each suggestion's style and applicability, every
/// part of the main message with its style, each child message's style, each suggestion's variants
/// apart, the emission site and long-type file rustc can print, and the macro calls behind every
/// span but the primary one.
///
/// Postcondition (assumed from what rustc's human and JSON emitters print): two diagnostics with
/// the same primary span, code, main message, and calls behind that span, whose results are equal,
/// print the same.
pub fn detail(diag: &DiagInner, source_map: &SourceMap) -> Vec<String> {
    let suggestions = suggestions_of(diag);
    let mut parts = labels("label", &diag.span, source_map);
    parts.extend(children(diag, source_map));
    parts.extend(edits(suggestions, source_map));
    parts.extend(arguments(diag));
    parts.push(format!("level {:?}", diag.level()));
    parts.push(format!("lint {:?}", diag.is_lint));
    parts.extend(child_labels(diag, source_map));
    parts.extend(suggestion_styles(suggestions));
    parts.extend(main_message(diag));
    parts.extend(child_styles(diag));
    parts.extend(suggestion_variants(suggestions));
    parts.push(format!("emitted at {:?}", diag.emitted_at));
    parts.push(format!("long type {:?}", diag.long_ty_path));
    parts.extend(calls_behind_other_spans(diag, suggestions, source_map));
    parts
}

/// The suggestions that `diag` prints: none when they are disabled.
fn suggestions_of(diag: &DiagInner) -> &[CodeSuggestion] {
    match &diag.suggestions {
        Suggestions::Enabled(suggestions) => suggestions,
        Suggestions::Sealed(suggestions) => suggestions,
        Suggestions::Disabled => &[],
    }
}

/// Each label of `span`, with whether it is the primary one, its place, and its text, after `name`.
fn labels(name: &str, span: &MultiSpan, source_map: &SourceMap) -> Vec<String> {
    span.span_labels()
        .iter()
        .map(|label| {
            format!(
                "{name} {} {} {}",
                label.is_primary,
                place_text(label.span, source_map),
                label.label.as_ref().map_or("", message_text)
            )
        })
        .collect()
}

/// Each child with its level, the place of its primary span, and its messages.
fn children(diag: &DiagInner, source_map: &SourceMap) -> Vec<String> {
    diag.children
        .iter()
        .map(|child| {
            let messages: Vec<&str> = child
                .messages
                .iter()
                .map(|(message, _)| message_text(message))
                .collect();
            let span = child
                .span
                .primary_span()
                .map_or_else(|| "-".to_owned(), |span| place_text(span, source_map));
            format!("child {:?} {span} {}", child.level, messages.join("\n"))
        })
        .collect()
}

/// Each suggestion with its message, and the place and the text of each of its edits.
fn edits(suggestions: &[CodeSuggestion], source_map: &SourceMap) -> Vec<String> {
    suggestions
        .iter()
        .map(|suggestion| {
            let edits: Vec<String> = suggestion
                .substitutions
                .iter()
                .flat_map(|substitution| &substitution.parts)
                .map(|part| format!("{} {}", place_text(part.span, source_map), part.snippet))
                .collect();
            format!(
                "suggestion {} {}",
                message_text(&suggestion.msg),
                edits.join("\n")
            )
        })
        .collect()
}

/// The arguments of the message, sorted by name.
fn arguments(diag: &DiagInner) -> Vec<String> {
    let mut args: Vec<String> = diag
        .args
        .iter()
        .map(|(name, value)| format!("arg {name} {value:?}"))
        .collect();
    args.sort();
    args
}

/// The labels of each child's span, with the child's index.
fn child_labels(diag: &DiagInner, source_map: &SourceMap) -> Vec<String> {
    diag.children
        .iter()
        .enumerate()
        .flat_map(|(index, child)| labels(&format!("child {index} label"), &child.span, source_map))
        .collect()
}

/// The style and the applicability of each suggestion.
fn suggestion_styles(suggestions: &[CodeSuggestion]) -> Vec<String> {
    suggestions
        .iter()
        .enumerate()
        .map(|(index, suggestion)| {
            format!(
                "suggestion {index} {:?} {:?}",
                suggestion.style, suggestion.applicability
            )
        })
        .collect()
}

/// Every part of the main message with its style.
fn main_message(diag: &DiagInner) -> Vec<String> {
    diag.messages
        .iter()
        .enumerate()
        .map(|(index, (message, style))| {
            format!("message {index} {style:?} {}", message_text(message))
        })
        .collect()
}

/// The styles of each child's messages.
fn child_styles(diag: &DiagInner) -> Vec<String> {
    diag.children
        .iter()
        .enumerate()
        .map(|(index, child)| {
            let styles: Vec<String> = child
                .messages
                .iter()
                .map(|(_, style)| format!("{style:?}"))
                .collect();
            format!("child {index} styles {}", styles.join(" "))
        })
        .collect()
}

/// How many edits each variant of a suggestion has, which tells where one variant ends.
fn suggestion_variants(suggestions: &[CodeSuggestion]) -> Vec<String> {
    suggestions
        .iter()
        .enumerate()
        .map(|(index, suggestion)| {
            let variants: Vec<String> = suggestion
                .substitutions
                .iter()
                .map(|substitution| substitution.parts.len().to_string())
                .collect();
            format!("suggestion {index} variants {}", variants.join(" "))
        })
        .collect()
}

/// The macro calls behind each label, each label of a child, and each edit, in this order.
fn calls_behind_other_spans(
    diag: &DiagInner,
    suggestions: &[CodeSuggestion],
    source_map: &SourceMap,
) -> Vec<String> {
    let labels = diag.span.span_labels().into_iter();
    let child_labels = diag
        .children
        .iter()
        .flat_map(|child| child.span.span_labels());
    let edits = suggestions
        .iter()
        .flat_map(|suggestion| &suggestion.substitutions)
        .flat_map(|substitution| &substitution.parts)
        .map(|part| part.span);
    labels
        .chain(child_labels)
        .map(|label| label.span)
        .chain(edits)
        .map(|span| {
            let calls: Vec<String> = macro_calls(span, source_map)
                .iter()
                .map(|call| format!("{}:{}-{}", call.file, call.range.lo, call.range.hi))
                .collect();
            format!("calls {}", calls.join(" "))
        })
        .collect()
}

/// The place of `span` as a string, or `-` for a dummy span.
fn place_text(span: Span, source_map: &SourceMap) -> String {
    if span.is_dummy() {
        return "-".to_owned();
    }
    let place = place(span, source_map);
    format!("{}:{}-{}", place.file, place.range.lo, place.range.hi)
}

/// A message's text, whichever form it takes.
fn message_text(message: &DiagMessage) -> &str {
    match message {
        DiagMessage::Str(text) | DiagMessage::Inline(text) => text,
    }
}
