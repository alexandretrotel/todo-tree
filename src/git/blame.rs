use super::run;
use crate::domain::{Blame, Report, UnixTime};
use crate::fs::dir_of;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub fn attach_blame(result: &mut Report) {
    let files: Vec<(PathBuf, Vec<usize>)> = result
        .files()
        .map(|(path, items)| {
            let lines = items.iter().map(|i| i.line).collect();
            (result.root().join(path), lines)
        })
        .collect();
    let threads = std::thread::available_parallelism().map_or(4, std::num::NonZero::get);
    let chunk = files.len().div_ceil(threads).max(1);

    let blames: Vec<Blame> = std::thread::scope(|scope| {
        let workers: Vec<_> = files
            .chunks(chunk)
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .flat_map(|(path, lines)| blame_file(path, lines))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("blame thread panicked"))
            .collect()
    });

    for ((_, item), blame) in result.items_mut().zip(blames) {
        item.blame = Some(blame);
    }
}

fn blame_file(file: &Path, lines: &[usize]) -> Vec<Blame> {
    let blamed = file
        .file_name()
        .and_then(|name| {
            let ranges: Vec<String> = lines.iter().map(|l| format!("-L{l},{l}")).collect();
            let name = name.to_string_lossy();
            let mut args = vec!["blame", "--line-porcelain"];
            args.extend(ranges.iter().map(String::as_str));
            args.extend(["--", &name]);
            run(dir_of(file), &args).ok()
        })
        .map(|out| parse_line_porcelain(&out))
        .unwrap_or_default();
    lines
        .iter()
        .map(|line| blamed.get(line).cloned().unwrap_or_default())
        .collect()
}

fn parse_line_porcelain(out: &str) -> HashMap<usize, Blame> {
    let mut result = HashMap::new();
    let mut current: Option<(usize, Blame)> = None;
    for line in out.lines() {
        if line.starts_with('\t') {
            result.extend(current.take());
        } else if let Some((_, blame)) = &mut current {
            if blame.commit.is_none() {
                continue;
            }
            if let Some(author) = line.strip_prefix("author ") {
                blame.author = Some(author.to_string());
            } else if let Some(time) = line.strip_prefix("author-time ") {
                blame.timestamp = time.parse().ok().map(UnixTime);
            }
        } else {
            let mut fields = line.split(' ');
            let sha = fields.next().unwrap_or_default();
            let line = fields.nth(1).and_then(|n| n.parse().ok()).unwrap_or(0);
            let commit = sha.bytes().any(|b| b != b'0').then(|| sha.to_string());
            current = Some((
                line,
                Blame {
                    commit,
                    ..Blame::default()
                },
            ));
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_line_porcelain_reads_author_and_time() {
        let sha = "a".repeat(40);
        let zero = "0".repeat(40);
        let out = format!(
            "{sha} 1 1 1\nauthor Alice\nauthor-mail <a@example.com>\nauthor-time 1700000000\n\t// TODO: x\n\
{zero} 5 5 1\nauthor Not Committed Yet\nauthor-time 1800000000\n\t// TODO: y\n\
{sha} 2 9\nauthor Alice\nauthor-time 1700000000\n\t// TODO: z\n"
        );
        let blame = parse_line_porcelain(&out);
        assert_eq!(blame[&1].commit.as_deref(), Some(sha.as_str()));
        assert_eq!(blame[&1].author.as_deref(), Some("Alice"));
        assert_eq!(blame[&1].timestamp, Some(UnixTime(1_700_000_000)));
        assert_eq!(blame[&5], Blame::default());
        assert_eq!(blame[&9].author.as_deref(), Some("Alice"));
    }
}
