//! Git integration: which lines changed since a ref, and who last touched a
//! line. Shells out to the `git` binary so behavior matches the user's git
//! configuration exactly.

use crate::core::{Blame, ScanResult};
use color_eyre::eyre::{Result, WrapErr, eyre};
use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Lines added per file, keyed by absolute path.
pub type AddedLines = HashMap<PathBuf, Vec<RangeInclusive<usize>>>;

fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "core.quotePath=false"])
        .args(args)
        .output()
        .wrap_err("Failed to run git. Is it installed and on PATH?")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(eyre!("git {} failed: {}", args.join(" "), stderr.trim()));
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The directory git commands should run in for `path` (its parent if
/// `path` is a file).
fn work_dir(path: &Path) -> &Path {
    if path.is_file() {
        path.parent().unwrap_or(path)
    } else {
        path
    }
}

/// The root of the git repository containing `path`, if any.
pub fn toplevel(path: &Path) -> Option<PathBuf> {
    let out = git(work_dir(path), &["rev-parse", "--show-toplevel"]).ok()?;
    PathBuf::from(out.trim()).canonicalize().ok()
}

/// Lines added since the merge-base of `since` and `HEAD`, including
/// uncommitted changes and untracked files (counted as entirely added).
pub fn added_lines(path: &Path, since: &str) -> Result<AddedLines> {
    let dir = work_dir(path);
    let root = toplevel(path).ok_or_else(|| {
        eyre!(
            "--since requires a git repository, but {} is not inside one",
            path.display()
        )
    })?;

    let base = git(dir, &["merge-base", since, "HEAD"])
        .wrap_err_with(|| format!("Could not find a common ancestor of '{since}' and HEAD. Check that the ref exists (in CI, fetch it with enough history)."))?;
    let base = base.trim();

    let diff = git(
        dir,
        &[
            "diff",
            "-U0",
            "--no-color",
            "--no-ext-diff",
            "-M",
            base,
            "--",
        ],
    )?;
    let mut added = parse_unified_diff(&diff, &root);

    let untracked = git(&root, &["ls-files", "--others", "--exclude-standard", "-z"])?;
    for file in untracked.split('\0').filter(|f| !f.is_empty()) {
        added.insert(root.join(file), std::iter::once(1..=usize::MAX).collect());
    }

    Ok(added)
}

/// Parses `git diff -U0` output into added line ranges per file.
fn parse_unified_diff(diff: &str, root: &Path) -> AddedLines {
    let mut added: AddedLines = HashMap::new();
    let mut current: Option<PathBuf> = None;

    for line in diff.lines() {
        if let Some(target) = line.strip_prefix("+++ ") {
            let target = target.strip_suffix('\t').unwrap_or(target);
            current = if target == "/dev/null" {
                None
            } else {
                let target = unquote(target);
                let target = target.strip_prefix("b/").unwrap_or(&target);
                Some(root.join(target))
            };
        } else if let Some(hunk) = line.strip_prefix("@@ ")
            && let Some(file) = &current
            && let Some(range) = parse_hunk_added(hunk)
        {
            added.entry(file.clone()).or_default().push(range);
        }
    }

    added
}

/// Extracts the added line range from a hunk header body like
/// `-12,3 +14,5 @@ fn main()`; `None` if the hunk adds no lines.
fn parse_hunk_added(hunk: &str) -> Option<RangeInclusive<usize>> {
    let plus = hunk.split_whitespace().find(|part| part.starts_with('+'))?;
    let mut parts = plus[1..].splitn(2, ',');
    let start: usize = parts.next()?.parse().ok()?;
    let count: usize = match parts.next() {
        Some(count) => count.parse().ok()?,
        None => 1,
    };

    if count == 0 {
        None
    } else {
        Some(start..=start + count - 1)
    }
}

/// Undoes git's C-style quoting of unusual path names (`"a\tb"`).
fn unquote(path: &str) -> String {
    let Some(inner) = path.strip_prefix('"').and_then(|p| p.strip_suffix('"')) else {
        return path.to_string();
    };

    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

/// Whether `line` of `file` falls within `added`.
pub fn is_added(added: &AddedLines, file: &Path, line: usize) -> bool {
    added
        .get(file)
        .is_some_and(|ranges| ranges.iter().any(|r| r.contains(&line)))
}

/// Attaches [`Blame`] info to every item in `result`, blaming files in
/// parallel.
pub fn blame_result(result: &mut ScanResult) {
    let files: Vec<(PathBuf, Vec<usize>)> = result
        .files_map
        .iter()
        .map(|(path, items)| (path.clone(), items.iter().map(|i| i.line).collect()))
        .collect();

    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .min(files.len().max(1));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let blamed = std::sync::Mutex::new(HashMap::new());

    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let idx = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((path, lines)) = files.get(idx) else {
                        break;
                    };
                    let info = blame(path, lines);
                    blamed
                        .lock()
                        .expect("blame results lock poisoned")
                        .insert(path.clone(), info);
                }
            });
        }
    });

    let blamed = blamed.into_inner().expect("blame results lock poisoned");
    for (path, items) in result.files_map.iter_mut() {
        if let Some(info) = blamed.get(path) {
            for item in items {
                item.blame = info.get(&item.line).cloned();
            }
        }
    }
}

/// Blames `lines` of `file`, returning who last changed each one. Lines
/// that aren't committed yet (or files git doesn't track) map to
/// [`Blame::uncommitted`].
pub fn blame(file: &Path, lines: &[usize]) -> HashMap<usize, Blame> {
    let mut result: HashMap<usize, Blame> = lines
        .iter()
        .map(|&line| (line, Blame::uncommitted()))
        .collect();

    if lines.is_empty() {
        return result;
    }

    let Some(name) = file.file_name() else {
        return result;
    };
    let ranges: Vec<String> = lines.iter().map(|l| format!("-L{l},{l}")).collect();
    let mut args: Vec<&str> = vec!["blame", "--porcelain"];
    args.extend(ranges.iter().map(String::as_str));
    args.push("--");
    let name = name.to_string_lossy();
    args.push(&name);

    if let Ok(out) = git(work_dir(file), &args) {
        result.extend(parse_porcelain_blame(&out));
    }

    result
}

/// Parses `git blame --porcelain` output into per-line blame info.
fn parse_porcelain_blame(out: &str) -> HashMap<usize, Blame> {
    let mut commits: HashMap<String, (Option<String>, Option<i64>)> = HashMap::new();
    let mut result = HashMap::new();
    let mut current: Option<(String, usize)> = None;

    for line in out.lines() {
        if line.starts_with('\t') {
            if let Some((sha, final_line)) = current.take() {
                let (author, time) = commits.get(&sha).cloned().unwrap_or_default();
                let committed = !sha.bytes().all(|b| b == b'0');
                result.insert(
                    final_line,
                    if committed {
                        Blame {
                            commit: Some(sha),
                            author,
                            timestamp: time,
                        }
                    } else {
                        Blame::uncommitted()
                    },
                );
            }
            continue;
        }

        let mut parts = line.split(' ');
        let first = parts.next().unwrap_or_default();
        if first.len() == 40 && first.bytes().all(|b| b.is_ascii_hexdigit()) {
            let final_line = parts.nth(1).and_then(|n| n.parse().ok()).unwrap_or(0);
            commits.entry(first.to_string()).or_default();
            current = Some((first.to_string(), final_line));
        } else if let Some((sha, _)) = &current {
            let entry = commits.entry(sha.clone()).or_default();
            if let Some(author) = line.strip_prefix("author ") {
                entry.0 = Some(author.to_string());
            } else if let Some(time) = line.strip_prefix("author-time ") {
                entry.1 = time.parse().ok();
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hunk_added_handles_counts() {
        assert_eq!(parse_hunk_added("-1,2 +3,4 @@"), Some(3..=6));
        assert_eq!(parse_hunk_added("-1 +7 @@"), Some(7..=7));
        assert_eq!(parse_hunk_added("-5,2 +4,0 @@"), None);
    }

    #[test]
    fn parse_unified_diff_collects_ranges_per_file() {
        let diff = "diff --git a/src/a.rs b/src/a.rs\n\
--- a/src/a.rs\n\
+++ b/src/a.rs\n\
@@ -1,0 +2,2 @@\n\
+// TODO: one\n\
+// TODO: two\n\
diff --git a/old.rs b/old.rs\n\
--- a/old.rs\n\
+++ /dev/null\n\
@@ -1 +0,0 @@\n\
-gone\n";
        let added = parse_unified_diff(diff, Path::new("/repo"));
        assert_eq!(added.len(), 1);
        assert!(is_added(&added, Path::new("/repo/src/a.rs"), 3));
        assert!(!is_added(&added, Path::new("/repo/src/a.rs"), 4));
    }

    #[test]
    fn parse_unified_diff_strips_tab_after_names_with_spaces() {
        let diff = "--- /dev/null\n+++ b/src/a b/c.rs\t\n@@ -0,0 +1 @@\n+// BUG: x\n";
        let added = parse_unified_diff(diff, Path::new("/repo"));
        assert!(is_added(&added, Path::new("/repo/src/a b/c.rs"), 1));
    }

    #[test]
    fn unquote_handles_escapes() {
        assert_eq!(unquote("\"b/a\\tb.rs\""), "b/a\tb.rs");
        assert_eq!(unquote("b/plain.rs"), "b/plain.rs");
    }

    #[test]
    fn parse_porcelain_blame_reads_author_and_time() {
        let sha = "a".repeat(40);
        let zero = "0".repeat(40);
        let out = format!(
            "{sha} 1 1 1\nauthor Alice\nauthor-time 1700000000\n\t// TODO: x\n\
{zero} 5 5 1\nauthor Not Committed Yet\nauthor-time 1800000000\n\t// TODO: y\n\
{sha} 2 9 1\n\t// TODO: z\n"
        );
        let blame = parse_porcelain_blame(&out);
        assert_eq!(blame[&1].author.as_deref(), Some("Alice"));
        assert_eq!(blame[&1].timestamp, Some(1_700_000_000));
        assert_eq!(blame[&5], Blame::uncommitted());
        assert_eq!(blame[&9].author.as_deref(), Some("Alice"));
    }
}
