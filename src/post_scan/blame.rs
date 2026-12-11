use crate::domain::{Blame, Report};
use crate::git;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub fn attach(result: &mut Report) {
    let root = result.root().to_path_buf();
    let files: Vec<(PathBuf, Vec<usize>)> = result
        .files()
        .map(|(path, items)| (root.join(path), items.iter().map(|i| i.line).collect()))
        .collect();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let chunk = files.len().div_ceil(threads).max(1);

    let blamed: HashMap<&Path, HashMap<usize, Blame>> = std::thread::scope(|scope| {
        let workers: Vec<_> = files
            .chunks(chunk)
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|(path, lines)| (path.as_path(), git::blame_file(path, lines)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("blame thread panicked"))
            .collect()
    });

    for (path, item) in result.items_mut() {
        let blame = blamed
            .get(root.join(path).as_path())
            .and_then(|lines| lines.get(&item.line));
        item.blame = Some(blame.cloned().unwrap_or_default());
    }
}
