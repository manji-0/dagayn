//! Post-processing passes over the stored graph: bare-name resolution,
//! endpoint demotion, manifest and native-binding bridges, Terraform
//! references, Rust `impl` members of types declared in another file,
//! calls across a Worker request, and TESTED_BY synchronisation. Each is an
//! `impl GraphStore` block the Python pipeline (and dagayn-postproc) calls
//! after parsing.

mod bare_names;
mod endpoints;
mod external_calls;
mod impl_members;
mod manifest;
mod native_bindings;
mod reexports;
mod request_boundary;
mod returned;
mod rewrites;
mod scip_overlay;
mod terraform;
mod terraform_bridges;
mod tested_by;

pub use bare_names::{language_family, same_language_family};
pub use scip_overlay::{ScipIndexInput, ScipOverlayStats};
pub(crate) use tested_by::sync_tested_by_with_calls;

#[cfg(test)]
mod tests;
