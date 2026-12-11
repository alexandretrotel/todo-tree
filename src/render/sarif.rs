use crate::domain::{Priority, Report};
use crate::render::PrintOptions;
use serde_sarif::sarif::{
    ArtifactLocation, Location, Message, MultiformatMessageString, PhysicalLocation, Region,
    ReportingConfiguration, ReportingDescriptor, Result as SarifResult, ResultLevel, Run,
    SCHEMA_URL, Sarif, Tool, ToolComponent,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::{self, Write};
use std::path::Path;

pub fn write<W: Write>(writer: &mut W, result: &Report, options: &PrintOptions) -> io::Result<()> {
    let log = sarif_log(result, options);
    let text = serde_json::to_string_pretty(&log).map_err(io::Error::other)?;
    writeln!(writer, "{text}")
}

fn sarif_log(result: &Report, options: &PrintOptions) -> Sarif {
    let mut tags = BTreeSet::new();
    let mut results = Vec::new();

    for (path, items) in result.files() {
        let uri = encode_uri(&repo_relative(result.root(), path, options).replace('\\', "/"));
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
            let level = serde_json::to_value(level(Priority::from_tag(tag)))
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

fn repo_relative(root: &Path, path: &Path, options: &PrintOptions) -> String {
    let absolute = root.join(path);
    options
        .repo_root
        .as_deref()
        .and_then(|repo| absolute.strip_prefix(repo).ok())
        .unwrap_or(path)
        .display()
        .to_string()
}

fn encode_uri(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => {
                out.push(byte as char);
            }
            _ => {
                let _ = write!(out, "%{byte:02X}");
            }
        }
    }
    out
}

fn fingerprint(uri: &str, tag: &str, message: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in [uri, tag, message].join("\0").bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn level(priority: Priority) -> ResultLevel {
    match priority {
        Priority::Critical => ResultLevel::Error,
        Priority::High => ResultLevel::Warning,
        Priority::Medium | Priority::Low => ResultLevel::Note,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Item;
    use std::path::PathBuf;

    #[test]
    fn sarif_log_has_rules_results_and_relative_uris() {
        let mut result = Report::new(PathBuf::from("/repo/src"));
        result.add_file(
            PathBuf::from("my file.rs"),
            vec![Item {
                message: "broken".to_string(),
                column: 5,
                ..crate::domain::item("FIXME", 3)
            }],
        );
        let options = PrintOptions {
            repo_root: Some(PathBuf::from("/repo")),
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
