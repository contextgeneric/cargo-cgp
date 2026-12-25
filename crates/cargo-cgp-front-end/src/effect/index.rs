//! Reading the crates.io index.

use cgp::prelude::*;

use crate::config::TOOL_VERSION;
use crate::update::sparse_index_path;

/// Reading a crate's entry in the registry's index.
#[cgp_component(IndexFetcher)]
#[use_type(HasErrorType.Error)]
pub trait CanFetchIndex {
    /// The sparse-index entry of `crate_name`: one JSON object per line, one per published version.
    fn fetch_index(&self, crate_name: &str) -> Result<String, Error>;
}

/// Reads the entry from crates.io over HTTP.
#[cgp_impl(new FetchCratesIoIndex)]
#[handle_error]
impl IndexFetcher {
    fn fetch_index(&self, crate_name: &str) -> Result<String, Error> {
        let url = format!("https://index.crates.io/{}", sparse_index_path(crate_name));
        let user_agent = format!("cargo-cgp/{TOOL_VERSION}");

        ureq::get(url.as_str())
            .header("User-Agent", &user_agent)
            .call()
            .raise_and_wrap_error::<ureq::Error>("failed to query the crates.io index at {url}")?
            .body_mut()
            .read_to_string()
            .raise_and_wrap_error::<ureq::Error>("failed to read the crates.io index response")
    }
}
