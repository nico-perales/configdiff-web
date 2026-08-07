//! WebAssembly bindings for configdiff — runs the diff in the browser.

use configdiff::{DiffOptions, Format};
use wasm_bindgen::prelude::*;

// Diffs two documents and returns the result as a JSON string (the same shape as
// the CLI's `--output json`). Formats are "auto", "json", "toml", "yaml", "ini",
// or "env". On a parse error, returns `{"error": "..."}`.
#[wasm_bindgen]
pub fn diff_json(
    old: &str,
    new: &str,
    old_fmt: &str,
    new_fmt: &str,
    loose_numbers: bool,
) -> String {
    let opts = DiffOptions::default().numbers_loose(loose_numbers);
    match configdiff::diff_str(old, new, parse_fmt(old_fmt), parse_fmt(new_fmt), &opts) {
        Ok(diff) => configdiff::render::json::render(&diff, false),
        Err(e) => serde_json::json!({ "error": e.to_string() }).to_string(),
    }
}

fn parse_fmt(s: &str) -> Option<Format> {
    match s {
        "" | "auto" => None,
        other => other.parse().ok(),
    }
}
