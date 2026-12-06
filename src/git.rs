use crate::error::{Error, Result};
use crate::model::{Blame, ScanResult, UnixTime};
use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, Default)]
pub struct AddedLines(HashMap<PathBuf, Vec<RangeInclusive<usize>>>);

impl AddedLines {
    pub fn contains(&self, file: &Path, line: usize) -> bool {
        self.0
            .get(file)
            .is_some_and(|ranges| ranges.iter().any(|r| r.contains(&line)))
    }

    fn add(&mut self, file: PathBuf, lines: RangeInclusive<usize>) {
        self.0.entry(file).or_default().push(lines);
    }
}

fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "core.quotePath=false"])
        .args(args)
        .output()
        .map_err(Error::GitUnavailable)?;

    if !output.status.success() {
        return Err(Error::Git {
            command: args.join(" "),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn work_dir(path: &Path) -> &Path {
    if path.is_file() {
        path.parent().unwrap_or(path)
    } else {
        path
    }
}

pub fn toplevel(path: &Path) -> Option<PathBuf> {
    let out = git(work_dir(path), &["rev-parse", "--show-toplevel"]).ok()?;
    PathBuf::from(out.trim()).canonicalize().ok()
}

pub fn added_lines(path: &Path, since: &str) -> Result<AddedLines> {
    let dir = work_dir(path);
    let root = toplevel(path).ok_or_else(|| Error::NotARepository {
        path: path.to_path_buf(),
    })?;

    let base = git(dir, &["merge-base", since, "HEAD"]).map_err(|source| Error::NoMergeBase {
        reference: since.to_string(),
        source: Box::new(source),
    })?;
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
        added.add(root.join(file), 1..=usize::MAX);
    }

    Ok(added)
}

fn parse_unified_diff(diff: &str, root: &Path) -> AddedLines {
    let mut added = AddedLines::default();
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
            added.add(file.clone(), range);
        }
    }

    added
}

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

pub fn blame_result(result: &mut ScanResult) {
    let files: Vec<(PathBuf, Vec<usize>)> = result
        .files()
        .into_iter()
        .map(|(path, items)| (path.to_path_buf(), items.iter().map(|i| i.line).collect()))
        .collect();

    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .min(files.len().max(1));
    let next = AtomicUsize::new(0);
    let blamed: HashMap<&Path, HashMap<usize, Blame>> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    while let Some((path, lines)) = files.get(next.fetch_add(1, Ordering::Relaxed))
                    {
                        done.push((path.as_path(), blame(path, lines)));
                    }
                    done
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("blame thread panicked"))
            .collect()
    });

    for (path, item) in result.items_mut() {
        if let Some(info) = blamed.get(path) {
            item.blame = info.get(&item.line).cloned();
        }
    }
}

fn blame(file: &Path, lines: &[usize]) -> HashMap<usize, Blame> {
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

fn parse_porcelain_blame(out: &str) -> HashMap<usize, Blame> {
    let mut commits: HashMap<String, (Option<String>, Option<UnixTime>)> = HashMap::new();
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
                entry.1 = time.parse().ok().map(UnixTime);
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
        assert!(!added.contains(Path::new("/repo/old.rs"), 1));
        assert!(added.contains(Path::new("/repo/src/a.rs"), 3));
        assert!(!added.contains(Path::new("/repo/src/a.rs"), 4));
    }

    #[test]
    fn parse_unified_diff_strips_tab_after_names_with_spaces() {
        let diff = "--- /dev/null\n+++ b/src/a b/c.rs\t\n@@ -0,0 +1 @@\n+// BUG: x\n";
        let added = parse_unified_diff(diff, Path::new("/repo"));
        assert!(added.contains(Path::new("/repo/src/a b/c.rs"), 1));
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
        assert_eq!(blame[&1].timestamp, Some(UnixTime(1_700_000_000)));
        assert_eq!(blame[&5], Blame::uncommitted());
        assert_eq!(blame[&9].author.as_deref(), Some("Alice"));
    }
}
