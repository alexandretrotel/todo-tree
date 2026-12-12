use crate::domain::{Priority, Report};
use crate::render::PrintOptions;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::{self, Write};
use std::path::Path;

const SCHEMA_URL: &str = "https://schemastore.azurewebsites.net/schemas/json/sarif-2.1.0.json";

pub fn write<W: Write>(writer: &mut W, result: &Report, options: &PrintOptions) -> io::Result<()> {
    super::write_json(writer, &sarif_log(result, options))
}

fn sarif_log(result: &Report, options: &PrintOptions) -> Value {
    let mut tags = BTreeSet::new();
    let mut results = Vec::new();

    for (path, items) in result.files() {
        let uri = encode_uri(&repo_relative(result.root(), path, options).replace('\\', "/"));
        for item in items {
            tags.insert(item.tag.as_str());
            results.push(json!({
                "ruleId": item.tag,
                "level": level(Priority::from_tag(&item.tag)),
                "message": { "text": format!("{}: {}", item.tag, item.message) },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": uri },
                        "region": { "startLine": item.line, "startColumn": item.column },
                    },
                }],
                "partialFingerprints": {
                    "todoTree/v1": fingerprint(&uri, &item.tag, &item.message),
                },
            }));
        }
    }

    let rules: Vec<Value> = tags
        .into_iter()
        .map(|tag| {
            json!({
                "id": tag,
                "name": tag,
                "shortDescription": { "text": format!("{tag} comment") },
                "defaultConfiguration": { "level": level(Priority::from_tag(tag)) },
            })
        })
        .collect();

    json!({
        "$schema": SCHEMA_URL,
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": "todo-tree",
                    "version": env!("CARGO_PKG_VERSION"),
                    "informationUri": "https://github.com/alexandretrotel/todo-tree",
                    "rules": rules,
                },
            },
            "results": results,
        }],
    })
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
    let bytes = uri.bytes().chain([0]).chain(tag.bytes()).chain([0]);
    for byte in bytes.chain(message.bytes()) {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn level(priority: Priority) -> &'static str {
    match priority {
        Priority::Critical => "error",
        Priority::High => "warning",
        Priority::Medium | Priority::Low => "note",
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

        let log = sarif_log(&result, &options);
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
