use crate::assert_cli_snapshot;
use crate::support::Project;

fn repo() -> Project {
    let project = Project::sample();
    project.init_repo();
    project
}

#[test]
fn since_reports_changed_and_untracked_lines() {
    let project = repo();
    project.git(&["checkout", "-qb", "feature"]);
    let project = project
        .file("src/main.rs", "fn main() {}\n// TODO: wire up args\n// FIXME(ana): crash on empty input\n// BUG: new on branch\n")
        .file("new.rs", "// TODO: untracked file\n");
    assert_cli_snapshot!(project.run(&["scan", "--format", "flat", "--since", "main"]));
}

#[test]
fn since_unknown_ref() {
    assert_cli_snapshot!(repo().run(&["scan", "--since", "nope"]));
}

#[test]
fn baseline_hides_known_items() {
    let project = Project::sample();
    let baseline = project
        .cmd()
        .args(["scan", "--format", "json"])
        .output()
        .unwrap()
        .stdout;
    std::fs::write(project.join("baseline.json"), baseline).unwrap();
    let project = project.file("src/lib.rs", "// HACK: temporary workaround\npub fn f() {}\n// NOTE: keep in sync with docs\n// TODO: added later\n");
    assert_cli_snapshot!(project.run(&["scan", "--format", "flat", "--baseline", "baseline.json"]));
}

#[test]
fn blame_json() {
    let project = repo().file("src/lib.rs", "// HACK: temporary workaround\npub fn f() {}\n// NOTE: keep in sync with docs\n// TODO: uncommitted\n");
    assert_cli_snapshot!(project.run(&["scan", "--format", "json", "--blame"]));
}

#[test]
fn blame_flat_sorted_by_age() {
    let project = repo().file("src/lib.rs", "// HACK: temporary workaround\npub fn f() {}\n// NOTE: keep in sync with docs\n// TODO: uncommitted\n");
    assert_cli_snapshot!(project.run(&["scan", "--format", "flat", "--sort", "age"]));
}

#[test]
fn sarif_paths_are_repo_relative() {
    let project = repo();
    assert_cli_snapshot!(project.run(&["scan", "src", "--format", "sarif"]));
}
