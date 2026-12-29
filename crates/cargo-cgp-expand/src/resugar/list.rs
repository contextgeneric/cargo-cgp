//! Resugaring `Product!` and `Sum!`, and the `Struct!` and `Enum!` shapes a list of `Field` cells
//! folds to; see `cgp-knowledge-base/cargo-cgp/implementation/resugaring.md`.

use cargo_cgp_item_names::{CONS_TYPE, EITHER_TYPE, FIELD_TYPE, INDEX_TYPE, NIL_TYPE, VOID_TYPE};
use cargo_cgp_shape::shape_name;
use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::punctuated::Punctuated;
use syn::visit_mut::{self, VisitMut};
use syn::{Expr, ExprLit, GenericArgument, Lit, Macro, MacroDelimiter, Token, Type};

use crate::resugar::parts::{Delimiter, is_terminator, macro_type, type_args};
use crate::resugar::symbol::symbol_macro_name;

/// The `Product!`/`Sum!` pass. Runs after [`Paths`](super::Paths), which consumes the `Nil` that
/// terminates a path, a `Nil` this pass would otherwise read as an empty list.
pub struct Lists;

impl VisitMut for Lists {
    fn visit_type_mut(&mut self, ty: &mut Type) {
        // **Outermost-first.** A spine is right-nested, so its tail is a spine too: folding the
        // innermost cell first, as an ordinary visitor would, replaces that tail
        // with a macro call, and the enclosing cells then no longer match, leaving a two-element
        // list as `Cons<A, Product![B]>`. So a cell is folded before the recursion, and the
        // recursion runs over its collected elements instead.
        if let Some(folded) = self.fold_spine(ty) {
            *ty = folded;
            return;
        }

        visit_mut::visit_type_mut(self, ty);
    }
}

impl Lists {
    /// Fold `ty` if it is a product or sum spine, resugaring inside each element first so a nested
    /// list, or a field's list-typed value, folds in turn.
    fn fold_spine(&mut self, ty: &Type) -> Option<Type> {
        if let Some(elements) = self.spine(ty, CONS_TYPE, NIL_TYPE) {
            return Some(
                struct_shape(&elements).unwrap_or_else(|| list_macro("Product", &elements)),
            );
        }
        if let Some(elements) = self.spine(ty, EITHER_TYPE, VOID_TYPE) {
            return Some(enum_shape(&elements).unwrap_or_else(|| list_macro("Sum", &elements)));
        }
        None
    }

    /// The elements of a spine, each already resugared.
    fn spine(&mut self, ty: &Type, cell: &str, terminator: &str) -> Option<Vec<Type>> {
        let mut elements = spine_elements(ty, cell, terminator)?;
        for element in &mut elements {
            self.visit_type_mut(element);
        }
        Some(elements)
    }
}

/// Build the `Product![A, B]` / `Sum![A, B]` call a spine becomes.
fn list_macro(name: &str, elements: &[Type]) -> Type {
    let body: TokenStream = quote!(#(#elements),*);
    macro_type(name, Delimiter::Bracket, body)
}

/// The tag of a `Field` cell: a field or variant name, or a tuple position.
enum Tag {
    Name(Ident),
    Index(usize),
}

/// The `Struct!` a product of `Field` cells becomes, or `None` when it has no exact spelling.
///
/// Every tag a writable name gives `Struct! { a: A }`. Every tag an `Index`, counting up from 0,
/// gives `Struct!(A, B)`, also for one cell. A list that mixes the tags or skips a position has no
/// spelling.
fn struct_shape(elements: &[Type]) -> Option<Type> {
    let cells = field_cells(elements)?;

    let named = cells
        .iter()
        .map(|(tag, value)| match tag {
            Tag::Name(name) => Some(quote!(#name: #value)),
            Tag::Index(_) => None,
        })
        .collect::<Option<Vec<_>>>();
    if let Some(fields) = named {
        return Some(macro_type("Struct", Delimiter::Brace, quote!(#(#fields),*)));
    }

    let positional = cells
        .iter()
        .enumerate()
        .map(|(position, (tag, value))| match tag {
            Tag::Index(index) if *index == position => Some(value),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    Some(macro_type(
        "Struct",
        Delimiter::Paren,
        quote!(#(#positional),*),
    ))
}

/// The `Enum!` a sum of named `Field` cells becomes, or `None` when it has no exact spelling.
///
/// Each variant takes the shortest of its equivalent spellings: a `Nil` payload is a unit variant,
/// a payload already folded to `Struct! { … }` or `Struct!(A, B)` lends the variant its braces or
/// parentheses, and any other payload is the single field of `V(T)`. So is `Struct!(T)`, since the
/// payload of `V(T)` is the bare `T` and not a list.
fn enum_shape(elements: &[Type]) -> Option<Type> {
    let variants = field_cells(elements)?
        .into_iter()
        .map(|(tag, payload)| {
            let Tag::Name(name) = tag else {
                return None;
            };
            Some(variant(&name, &payload))
        })
        .collect::<Option<Vec<_>>>()?;

    Some(macro_type("Enum", Delimiter::Brace, quote!(#(#variants),*)))
}

/// One `Enum!` variant, spelled from its payload.
fn variant(name: &Ident, payload: &Type) -> TokenStream {
    if is_terminator(payload, NIL_TYPE) {
        return quote!(#name);
    }

    if let Type::Macro(shape) = payload
        && shape.mac.path.is_ident("Struct")
    {
        let body = &shape.mac.tokens;
        match shape.mac.delimiter {
            MacroDelimiter::Brace(_) => return quote!(#name { #body }),
            MacroDelimiter::Paren(_) if has_several_types(&shape.mac) => {
                return quote!(#name(#body));
            }
            MacroDelimiter::Paren(_) | MacroDelimiter::Bracket(_) => {}
        }
    }

    quote!(#name(#payload))
}

/// Whether `shape`, a `Struct!(…)` call, holds more than one type.
fn has_several_types(shape: &Macro) -> bool {
    let types = shape.parse_body_with(Punctuated::<Type, Token![,]>::parse_terminated);
    types.is_ok_and(|types| types.len() > 1)
}

/// Interpret every element as a `Field<Tag, Value>` cell whose tag is a writable `Symbol!` name or
/// an `Index<N>` position, or `None` if any element is not such a cell.
fn field_cells(elements: &[Type]) -> Option<Vec<(Tag, Type)>> {
    elements
        .iter()
        .map(|element| {
            let args = type_args(element, FIELD_TYPE)?;
            let [GenericArgument::Type(tag), GenericArgument::Type(value)] = args.as_slice() else {
                return None;
            };
            let tag = if let Some(name) = symbol_macro_name(tag) {
                Tag::Name(syn::parse_str(&shape_name(&name)?).ok()?)
            } else {
                Tag::Index(index_tag(tag)?)
            };
            Some((tag, value.clone()))
        })
        .collect()
}

/// The `N` of an `Index<N>` tag written as a plain decimal literal.
fn index_tag(tag: &Type) -> Option<usize> {
    let args = type_args(tag, INDEX_TYPE)?;
    let [
        GenericArgument::Const(Expr::Lit(ExprLit {
            lit: Lit::Int(index),
            ..
        })),
    ] = args.as_slice()
    else {
        return None;
    };
    if !index.suffix().is_empty() {
        return None;
    }
    index.base10_parse().ok()
}

/// Collect the head types of a `Cell<Head, Tail>` spine closed by `Terminator`, or `None` when `ty`
/// is not such a spine; a fold needs a first cell and a closed list.
fn spine_elements(ty: &Type, cell: &str, terminator: &str) -> Option<Vec<Type>> {
    let mut elements = Vec::new();
    let mut current = ty.clone();

    loop {
        let args = type_args(&current, cell)?;
        let [GenericArgument::Type(head), GenericArgument::Type(tail)] = args.as_slice() else {
            return None;
        };

        elements.push(head.clone());

        if is_terminator(tail, terminator) {
            return Some(elements);
        }
        current = tail.clone();
    }
}
