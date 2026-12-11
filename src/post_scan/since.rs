use crate::domain::Report;
use crate::error::{Error, Result};
use crate::utils::git;
use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

pub fn retain_changed(result: &mut Report, since: &str) -> Result<()> {
    let root = result.root().to_path_buf();
    let changed = changed_lines(&git::repo_root(&root)?, since)?;
    result.retain(|path, item| changed.contains(&root.join(path), item.line));
    Ok(())
}

fn changed_lines(root: &Path, since: &str) -> Result<ChangedLines> {
    let untracked = git::run(root, &["ls-files", "--others", "--exclude-standard", "-z"])?;
    let diff = git::run(
        root,
        &[
            "diff",
            "--merge-base",
            since,
            "-U0",
            "--no-color",
            "--no-ext-diff",
            "-M",
            "--no-prefix",
            "--",
        ],
    )
    .map_err(|source| Error::GitMergeBaseNotFound {
        reference: since.to_string(),
        source: Box::new(source),
    })?;

    let mut changed = parse_unified_diff(&diff, root);
    for file in untracked.split('\0').filter(|f| !f.is_empty()) {
        changed.add(root.join(file), 1..=usize::MAX);
    }
    Ok(changed)
}

#[derive(Debug, Default)]
struct ChangedLines(HashMap<PathBuf, Vec<RangeInclusive<usize>>>);

impl ChangedLines {
    fn contains(&self, file: &Path, line: usize) -> bool {
        self.0
            .get(file)
            .is_some_and(|ranges| ranges.iter().any(|r| r.contains(&line)))
    }

    fn add(&mut self, file: PathBuf, lines: RangeInclusive<usize>) {
        self.0.entry(file).or_default().push(lines);
    }
}

fn parse_unified_diff(diff: &str, root: &Path) -> ChangedLines {
    let mut changed = ChangedLines::default();
    let mut file = None;
    for line in diff.lines() {
        if let Some(target) = line.strip_prefix("+++ ") {
            let target = target.strip_suffix('\t').unwrap_or(target);
            file = (target != "/dev/null").then(|| root.join(unquote(target)));
        } else if let Some(hunk) = line.strip_prefix("@@ ")
            && let Some(file) = &file
            && let Some(range) = changed_range(hunk)
        {
            changed.add(file.clone(), range);
        }
    }
    changed
}

fn unquote(path: &str) -> String {
    let Some(inner) = path.strip_prefix('"').and_then(|p| p.strip_suffix('"')) else {
        return path.to_string();
    };
    let mut out = String::with_capacity(inner.len());
    let mut escaped = false;
    for c in inner.chars() {
        match (escaped, c) {
            (true, 't') => out.push('\t'),
            (true, 'n') => out.push('\n'),
            (false, '\\') => {
                escaped = true;
                continue;
            }
            (_, c) => out.push(c),
        }
        escaped = false;
    }
    out
}

fn changed_range(hunk: &str) -> Option<RangeInclusive<usize>> {
    let (_, new) = hunk.split_once(" +")?;
    let new = new.split(' ').next()?;
    let (start, count) = new.split_once(',').unwrap_or((new, "1"));
    let (start, count): (usize, usize) = (start.parse().ok()?, count.parse().ok()?);
    (count > 0).then(|| start..=start + count - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_range_handles_counts() {
        assert_eq!(changed_range("-1,2 +3,4 @@"), Some(3..=6));
        assert_eq!(changed_range("-1 +7 @@ fn a() {}"), Some(7..=7));
        assert_eq!(changed_range("-5,2 +4,0 @@"), None);
    }

    #[test]
    fn parse_unified_diff_collects_ranges_per_file() {
        let diff = "diff --git src/a.rs src/a.rs\n\
--- src/a.rs\n\
+++ src/a.rs\n\
@@ -1,0 +2,2 @@\n\
+// TODO: one\n\
+// TODO: two\n\
diff --git old.rs old.rs\n\
--- old.rs\n\
+++ /dev/null\n\
@@ -1 +0,0 @@\n\
-gone\n";
        let changed = parse_unified_diff(diff, Path::new("/repo"));
        assert!(!changed.contains(Path::new("/repo/old.rs"), 1));
        assert!(changed.contains(Path::new("/repo/src/a.rs"), 3));
        assert!(!changed.contains(Path::new("/repo/src/a.rs"), 4));
    }

    #[test]
    fn parse_unified_diff_strips_tab_after_names_with_spaces() {
        let diff = "--- /dev/null\n+++ src/a b/c.rs\t\n@@ -0,0 +1 @@\n+// BUG: x\n";
        let changed = parse_unified_diff(diff, Path::new("/repo"));
        assert!(changed.contains(Path::new("/repo/src/a b/c.rs"), 1));
    }

    #[test]
    fn unquote_handles_escapes() {
        assert_eq!(unquote("\"a\\tb\\\\c\\\"d.rs\""), "a\tb\\c\"d.rs");
        assert_eq!(unquote("plain.rs"), "plain.rs");
    }
}
