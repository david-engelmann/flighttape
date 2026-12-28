//! `flighttape` records, validates, digests, screens, compares, slices, and rolls up
//! canonical AI agent session tapes (`tape_version` `"1.0"`).
//!
//! Identity across the Retrospective Line rests on Canonical Form 1 (`FT-26`): UTF-16 code-unit
//! key ordering, ECMAScript shortest round-trip IEEE-754 floats, arbitrary-precision integers up
//! to 4,300 digits, and lowercase SHA-256 digests ([`tape_digest`]).
//!
//! # Library Overview
//!
//! - **Parsing & Values**: [`parse`], [`Value`], [`Text`], [`ParseError`]
//! - **Canonical Identity**: [`canonical_bytes`], [`tape_digest`], [`DigestError`]
//! - **Validation & Duration**: [`validate_tape`], [`tape_duration`]
//! - **Conversion & Screening**: [`convert_file`], [`convert_lines`], [`screen_tape`]
//! - **Comparison, Slicing & Rollups**: [`compare_tapes`], [`slice_tape`], [`rollup_report`], [`render_tape`]
//! - **Stdio MCP Server**: [`mcp::run_mcp_stdio`], [`mcp::serve_io`]
//!
//! ```text
//! let tape = flighttape::parse(&raw_json)?;
//! let defects = flighttape::validate_tape(&tape);
//! assert!(defects.is_empty());
//! let sha256 = flighttape::tape_digest(&tape)?;
//! ```

pub mod cli;
pub mod compare;
pub mod convert;
pub mod dumps;
pub mod export_html;
#[doc(hidden)]
pub mod helptext;
pub mod identity;
pub mod json;
pub mod mcp;
pub mod outcome;
pub mod play;
pub mod printable;
#[doc(hidden)]
pub mod pyrepr;
pub mod rollup;
pub mod screen;
pub mod slice;
pub mod timeparse;
pub mod validate;
pub mod value;

pub use compare::compare_tapes;
pub use convert::{
    classify_tool, convert_bytes_with, convert_file, convert_file_with, convert_lines,
    detect_harness, paths_in, redact_text, sanitize, ConvertOptions, Harness,
};
pub use dumps::{dumps_indent, dumps_sorted};
pub use export_html::render_tape_html;
pub use identity::{canonical_bytes, tape_digest, DigestError};
pub use json::{parse, ParseError};
pub use outcome::determine_outcome;
pub use play::render_tape;
pub use rollup::rollup_report;
pub use screen::screen_tape;
pub use slice::{slice_tape, Bound, SliceError};
pub use validate::{tape_duration, validate_tape};
pub use value::{Text, Value};

/// The tape format version this crate speaks (`"1.0"`).
pub const TAPE_VERSION: &str = "1.0";

/// Execute the `flighttape` command-line interface on a dedicated 512 MiB stack thread
/// and return the process exit code (`0`, `1`, or `2`).
pub fn run_cli() -> i32 {
    let child = std::thread::Builder::new()
        .stack_size(512 * 1024 * 1024)
        .spawn(crate::cli::run_cli)
        .expect("the CLI thread starts");
    child.join().unwrap_or(1)
}
