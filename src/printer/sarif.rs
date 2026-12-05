//! SARIF 2.1.0 rendering, for GitHub code scanning and other static
//! analysis viewers.

use super::options::PrintOptions;
use super::utils::format_path;
use crate::core::{ScanResult, TodoPriority};
use serde_sarif::sarif::{
    ArtifactLocation, Location, Message, MultiformatMessageString, PhysicalLocation, Region,
    ReportingConfiguration, ReportingDescriptor, Result as SarifResult, ResultLevel, Run,
    SCHEMA_URL, Sarif, Tool, ToolComponent,
};
use std::collections::{BTreeMap, BTreeSet};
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

fn sarif_log(result: &ScanResult, options: &PrintOptions) -> Sarif {
    let mut tags = BTreeSet::new();
    let mut results = Vec::new();

    for (path, items) in result.sorted_files() {
        let uri = encode_uri(&format_path(path, options).replace('\\', "/"));
        for item in items {
            tags.insert(item.tag.clone());
            let region = Region::builder()
                .start_line(item.line as i64)
                .start_column(item.column as i64)
                .build();
            let location = Location::builder()
                .physical_location(
                    PhysicalLocation::builder()
                        .artifact_location(ArtifactLocation::builder().uri(uri.clone()).build())
                        .region(region)
                        .build(),
                )
                .build();
            let fingerprints = BTreeMap::from([(
                "todoTree/v1".to_string(),
                fingerprint(&uri, &item.tag, &item.message),
            )]);
            results.push(
                SarifResult::builder()
                    .rule_id(item.tag.clone())
                    .level(level(item.priority))
                    .message(
                        Message::builder()
                            .text(format!("{}: {}", item.tag, item.message))
                            .build(),
                    )
                    .locations(vec![location])
                    .partial_fingerprints(fingerprints)
                    .build(),
            );
        }
    }

    let rules: Vec<ReportingDescriptor> = tags
        .iter()
        .map(|tag| {
            let level = serde_json::to_value(level(TodoPriority::from_tag(tag)))
                .unwrap_or(serde_json::Value::Null);
            ReportingDescriptor::builder()
                .id(tag.clone())
                .name(tag.clone())
                .short_description(
                    MultiformatMessageString::builder()
                        .text(format!("{tag} comment"))
                        .build(),
                )
                .default_configuration(ReportingConfiguration::builder().level(level).build())
                .build()
        })
        .collect();

    let driver = ToolComponent::builder()
        .name("todo-tree")
        .version(env!("CARGO_PKG_VERSION"))
        .information_uri("https://github.com/alexandretrotel/todo-tree")
        .rules(rules)
        .build();

    Sarif::builder()
        .schema(SCHEMA_URL)
        .version(serde_json::json!("2.1.0"))
        .runs(vec![
            Run::builder()
                .tool(Tool::builder().driver(driver).build())
                .results(results)
                .build(),
        ])
        .build()
}

fn level(priority: TodoPriority) -> ResultLevel {
    match priority {
        TodoPriority::Critical => ResultLevel::Error,
        TodoPriority::High => ResultLevel::Warning,
        TodoPriority::Medium | TodoPriority::Low => ResultLevel::Note,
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

        let log = serde_json::to_value(sarif_log(&result, &options)).unwrap();
        let run = &log["runs"][0];
        assert_eq!(log["version"], "2.1.0");
        assert_eq!(run["tool"]["driver"]["rules"][0]["id"], "FIXME");
        let res = &run["results"][0];
        assert_eq!(res["ruleId"], "FIXME");
        assert_eq!(res["level"], "error");
        assert_eq!(
            res["partialFingerprints"]["todoTree/v1"]
                .as_str()
                .unwrap()
                .len(),
            16
        );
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
