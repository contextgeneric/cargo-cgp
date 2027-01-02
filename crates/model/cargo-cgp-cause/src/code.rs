//! The codes of the steps of a dependency chain. See `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E101`: a step through a context's consumer trait impl,
/// `consumer trait impl \`Trait\` for context \`Ctx\``.
pub const DEP_CONSUMER_TRAIT_IMPL: &str = "CGP-E101";

/// `CGP-E102`: a step through a provider trait impl,
/// `provider trait impl \`Trait\` with context \`Ctx\` for provider \`Provider\``.
pub const DEP_PROVIDER_TRAIT_IMPL: &str = "CGP-E102";

/// `CGP-E103`: a step through a namespace or `open` redirect,
/// `redirect lookup to \`@…\` in \`Table\``.
pub const DEP_REDIRECT_LOOKUP: &str = "CGP-E103";

/// `CGP-E104`: a step through any other trait, `trait impl \`Trait\` for \`Type\`` (a user's
/// blanket trait, a getter, or an ordinary bound restated as an impl).
pub const DEP_TRAIT_IMPL: &str = "CGP-E104";

/// `CGP-E105`: a step of a dispatch walk into one variant of an enum, worded as the dispatch of the
/// method to that variant. `#[derive_dispatch]` and `#[cgp_auto_dispatch]` generate the walk.
pub const DEP_DISPATCH_STEP: &str = "CGP-E105";
