use crate::assert_cli_snapshot;
use crate::support::Project;

#[test]
fn default_command_is_tree_scan() {
    assert_cli_snapshot!(Project::sample().run(&[]));
}

#[test]
fn tree() {
    assert_cli_snapshot!(Project::sample().run(&["scan", "--format", "tree"]));
}

#[test]
fn tree_group_by_tag() {
    assert_cli_snapshot!(Project::sample().run(&["scan", "--group-by-tag"]));
}

#[test]
fn flat() {
    assert_cli_snapshot!(Project::sample().run(&["scan", "--format", "flat"]));
}

#[test]
fn flat_sorted_by_priority() {
    assert_cli_snapshot!(
        Project::sample().run(&["scan", "--format", "flat", "--sort", "priority"])
    );
}

#[test]
fn json() {
    assert_cli_snapshot!(Project::sample().run(&["scan", "--format", "json"]));
}

#[test]
fn sarif() {
    assert_cli_snapshot!(Project::sample().run(&["scan", "--format", "sarif"]));
}

#[test]
fn quiet_tree() {
    assert_cli_snapshot!(Project::sample().run(&["scan", "--quiet"]));
}

#[test]
fn quiet_with_no_matches_prints_nothing() {
    assert_cli_snapshot!(
        Project::new()
            .file("a.rs", "fn main() {}\n")
            .run(&["scan", "-q"])
    );
}

#[test]
fn no_matches() {
    assert_cli_snapshot!(Project::new().file("a.rs", "fn main() {}\n").run(&["scan"]));
}

#[test]
fn stats_text() {
    assert_cli_snapshot!(Project::sample().run(&["stats"]));
}

#[test]
fn stats_json() {
    assert_cli_snapshot!(Project::sample().run(&["stats", "--format", "json"]));
}

#[test]
fn scan_single_file() {
    assert_cli_snapshot!(Project::sample().run(&["scan", "src/main.rs", "--format", "flat"]));
}

#[test]
fn non_utf8_and_binary_files() {
    let project = Project::new()
        .file("ok.rs", "// TODO: visible\n")
        .file("latin1.txt", "");
    std::fs::write(project.join("latin1.txt"), b"// TODO: caf\xe9\n").unwrap();
    std::fs::write(project.join("blob.bin"), b"\x00\x01// TODO: in binary\n").unwrap();
    assert_cli_snapshot!(project.run(&["scan", "--format", "flat"]));
}

#[test]
fn force_color_and_no_color_flag() {
    let project = Project::new().file("a.rs", "// FIXME: colored\n");
    let mut colored = project.cmd();
    colored.env_remove("NO_COLOR").env("FORCE_COLOR", "1");
    let mut plain = project.cmd();
    plain
        .env_remove("NO_COLOR")
        .env("FORCE_COLOR", "1")
        .arg("--no-color");
    let colored = project.render(colored.args(["scan", "--format", "flat"]));
    let plain = project.render(plain.args(["scan", "--format", "flat"]));
    assert_cli_snapshot!(format!("{colored}=== --no-color\n{plain}").replace('\x1b', "\\e"));
}
