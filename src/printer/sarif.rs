//! SARIF 2.1.0 rendering, for GitHub code scanning and other static
//! analysis viewers.

use super::options::PrintOptions;
use super::utils::format_path;
use crate::core::{ScanResult, TodoPriority};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::io::{self, Write};

/// Renders `result` as a SARIF 2.1.0 log with one rule per tag. Paths are
/// formatted with `options`, so `options.base_path` should be the
/// repository root for code scanning to place results correctly.
pub fn print_sarif<W: Write>(
    writer: &mut W,
    result: &ScanResult,
    options: &PrintOptions,
) -> io::Result<()> {
    let log = sarif_log(result, options);
    let text = serde_json::to_string_pretty(&log).map_err(io::Error::other)?;
    writeln!(writer, "{text}")
}

fn sarif_log(result: &ScanResult, options: &PrintOptions) -> Value {
    let mut tags = BTreeSet::new();
    let mut results = Vec::new();

    for (path, items) in result.sorted_files() {
        let uri = encode_uri(&format_path(path, options).replace('\\', "/"));
        for item in items {
            tags.insert(item.tag.clone());
            results.push(json!({
                "ruleId": item.tag,
                "level": level(item.priority),
                "message": { "text": format!("{}: {}", item.tag, item.message) },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": uri },
                        "region": { "startLine": item.line, "startColumn": item.column }
                    }
                }],
                "partialFingerprints": {
                    "todoTree/v1": fingerprint(&uri, &item.tag, &item.message)
                }
            }));
        }
    }

    let rules: Vec<Value> = tags
        .iter()
        .map(|tag| {
            json!({
                "id": tag,
                "name": tag,
                "shortDescription": { "text": format!("{tag} comment") },
                "defaultConfiguration": { "level": level(TodoPriority::from_tag(tag)) }
            })
        })
        .collect();

    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": "todo-tree",
                    "version": env!("CARGO_PKG_VERSION"),
                    "informationUri": "https://github.com/alexandretrotel/todo-tree",
                    "rules": rules
                }
            },
            "results": results
        }]
    })
}

fn level(priority: TodoPriority) -> &'static str {
    match priority {
        TodoPriority::Critical => "error",
        TodoPriority::High => "warning",
        TodoPriority::Medium | TodoPriority::Low => "note",
    }
}

/// Percent-encodes the characters that can't appear literally in a URI
/// path reference.
fn encode_uri(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// A stable FNV-1a hash of the item's identity, independent of its line,
/// so code scanning keeps tracking an item when surrounding lines move.
fn fingerprint(uri: &str, tag: &str, message: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in [uri, tag, message].join("\0").bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::TodoItem;
    use std::path::PathBuf;

    #[test]
    fn sarif_log_has_rules_results_and_relative_uris() {
        let mut result = ScanResult::new(PathBuf::from("/repo"));
        result.add_file(
            PathBuf::from("/repo/src/my file.rs"),
            vec![TodoItem {
                tag: "FIXME".to_string(),
                message: "broken".to_string(),
                line: 3,
                column: 5,
                line_content: None,
                author: None,
                priority: TodoPriority::from_tag("FIXME"),
                blame: None,
            }],
        );
        let options = PrintOptions {
            base_path: Some(PathBuf::from("/repo")),
            ..PrintOptions::default()
        };

        let log = sarif_log(&result, &options);
        let run = &log["runs"][0];
        assert_eq!(log["version"], "2.1.0");
        assert_eq!(run["tool"]["driver"]["rules"][0]["id"], "FIXME");
        let res = &run["results"][0];
        assert_eq!(res["ruleId"], "FIXME");
        assert_eq!(res["level"], level(TodoPriority::from_tag("FIXME")));
        let loc = &res["locations"][0]["physicalLocation"];
        assert_eq!(loc["artifactLocation"]["uri"], "src/my%20file.rs");
        assert_eq!(loc["region"]["startLine"], 3);
    }

    #[test]
    fn fingerprint_ignores_line_and_is_stable() {
        assert_eq!(
            fingerprint("a.rs", "TODO", "x"),
            fingerprint("a.rs", "TODO", "x")
        );
        assert_ne!(
            fingerprint("a.rs", "TODO", "x"),
            fingerprint("a.rs", "TODO", "y")
        );
    }
}
