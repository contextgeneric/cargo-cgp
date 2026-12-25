//! Reading the crates.io index.

use anyhow::Context;
use cgp::prelude::*;

use crate::config::TOOL_VERSION;
use crate::update::sparse_index_path;

/// Reading a crate's entry in the registry's index.
#[cgp_component(IndexFetcher)]
pub trait CanFetchIndex {
    /// The sparse-index entry of `crate_name`: one JSON object per line, one per published version.
    fn fetch_index(&self, crate_name: &str) -> anyhow::Result<String>;
}

/// Reads the entry from crates.io over HTTP.
#[cgp_impl(new FetchCratesIoIndex)]
impl IndexFetcher {
    fn fetch_index(&self, crate_name: &str) -> anyhow::Result<String> {
        let url = format!("https://index.crates.io/{}", sparse_index_path(crate_name));
        let user_agent = format!("cargo-cgp/{TOOL_VERSION}");

        ureq::get(url.as_str())
            .header("User-Agent", &user_agent)
            .call()
            .with_context(|| format!("failed to query the crates.io index at {url}"))?
            .body_mut()
            .read_to_string()
            .context("failed to read the crates.io index response")
    }
}
