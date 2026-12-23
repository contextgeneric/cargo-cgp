//! Tests for the text rewrite of a diagnostic that the typed resolver declined.

use std::collections::HashMap;

use cargo_cgp_driver::emitter::RewriteDiagnostic as _;
use cargo_cgp_error_processing::{ComponentNameMap, ComponentTraitNames};
use cgp::prelude::*;
use rustc_errors::{DiagInner, DiagMessage, Level, MultiSpan, Style, Subdiag, Sublevel};
use rustc_span::create_default_session_globals_then;

/// A context that holds a name map, as the emitter's contexts do.
#[derive(HasField)]
struct NamesCx {
    names: ComponentNameMap,
}

/// The names behind one component marker.
fn greeter_names() -> HashMap<String, ComponentTraitNames> {
    HashMap::from([(
        "GreeterComponent".to_owned(),
        ComponentTraitNames {
            consumer: "CanGreet".to_owned(),
            provider: "Greeter".to_owned(),
            params: 0,
        },
    )])
}

const HEADER: &str =
    "the trait bound `GreetHello: IsProviderFor<GreeterComponent, App>` is not satisfied";
const NOTE: &str = "required for `App` to implement `CanUseComponent<GreeterComponent>`";
const REWRITTEN_NOTE: &str =
    "required for the context `App` to implement the consumer trait `CanGreet`";

/// Whether the rewrite changes an error with the message `main` and the notes `children`, and the
/// text of each of its messages afterwards, the main one first.
fn rewritten(main: &str, children: &[&str]) -> (bool, Vec<String>) {
    create_default_session_globals_then(|| {
        let mut diag = DiagInner::new(Level::Error, main.to_owned());
        for child in children {
            diag.children.push(Subdiag {
                level: Sublevel::Note,
                messages: vec![(DiagMessage::Str((*child).to_owned().into()), Style::NoStyle)],
                span: MultiSpan::new(),
            });
        }
        let cx = NamesCx {
            names: ComponentNameMap::new(greeter_names),
        };
        let changed = cx.rewrite_diagnostic(&mut diag);
        let messages = diag
            .messages
            .iter()
            .chain(diag.children.iter().flat_map(|child| &child.messages));
        let texts = messages.map(|(message, _)| match message {
            DiagMessage::Str(text) => text.to_string(),
            other => panic!("a plain message became {other:?}"),
        });
        (changed, texts.collect())
    })
}

// Property: for all declined diagnostics, a provider's trait-bound header takes a code as the main
//   message and stays as it is on a child, which takes the obligation note's form alone.
#[test]
fn a_child_never_takes_the_coded_header() {
    let (changed, texts) = rewritten(HEADER, &[NOTE, HEADER]);
    assert!(changed, "the main message and the note are rewritten");
    assert_eq!(
        texts,
        [
            "[CGP-E002] the provider trait `Greeter` with context `App` is not implemented for provider `GreetHello`",
            REWRITTEN_NOTE,
            HEADER,
        ],
    );
}

// Property: the rewrite reports a change exactly when it changes the main message or a child.
#[test]
fn a_change_in_a_child_alone_is_reported() {
    let other = "mismatched types";
    assert_eq!(
        rewritten(other, &[NOTE, other]),
        (
            true,
            vec![
                other.to_owned(),
                REWRITTEN_NOTE.to_owned(),
                other.to_owned()
            ]
        ),
        "a changed child, before one that stays",
    );
    assert_eq!(
        rewritten(other, &[other]),
        (false, vec![other.to_owned(), other.to_owned()]),
        "no wiring message",
    );
}
