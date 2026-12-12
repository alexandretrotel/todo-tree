use crate::assert_cli_snapshot;
use crate::support::Project;

#[test]
fn local_json_config() {
    let project = Project::sample().file(".todorc.json", r#"{"tags": ["HACK"], "format": "json"}"#);
    assert_cli_snapshot!(project.run(&["scan"]));
}

#[test]
fn parent_config_is_found() {
    let project = Project::sample().file(".todorc.json", r#"{"tags": ["FIXME"]}"#);
    let mut cmd = project.cmd();
    cmd.current_dir(project.join("src")).args(["scan", "."]);
    let output = cmd.output().unwrap();
    assert_cli_snapshot!(String::from_utf8_lossy(&output.stdout));
}

#[test]
fn explicit_config_flag() {
    let project = Project::sample()
        .file(".todorc.json", r#"{"tags": ["FIXME"]}"#)
        .file("other.json", r#"{"tags": ["NOTE"]}"#);
    assert_cli_snapshot!(project.run(&["scan", "--config", "other.json"]));
}

#[test]
fn args_override_file() {
    let project = Project::sample().file(".todorc.json", r#"{"tags": ["FIXME"]}"#);
    assert_cli_snapshot!(project.run(&["scan", "--tags", "NOTE"]));
}

#[test]
fn exclude_lists_append_file_and_args() {
    let project = Project::sample().file(".todorc.json", r#"{"exclude": ["scripts/**"]}"#);
    assert_cli_snapshot!(project.run(&["scan", "--exclude", "src/lib.rs"]));
}

#[test]
fn walk_and_match_keys() {
    let project = Project::new()
        .file(
            ".hidden/a.rs",
            "// TODO: in a hidden directory
",
        )
        .file(
            "b.rs",
            "// FIXME without colon
",
        )
        .file(
            ".todorc.json",
            r#"{"hidden": true, "optional_colon": true}"#,
        );
    assert_cli_snapshot!(project.run(&["scan"]));
}

#[test]
fn custom_pattern() {
    let project = Project::new()
        .file("a.txt", "TODO first\n  FIXME: second\n")
        .file(
            ".todorc.json",
            r#"{"custom_pattern": "(^|\\s)($TAGS)(?:\\(([^)]+)\\))?:?\\s*(.*)$"}"#,
        );
    assert_cli_snapshot!(project.run(&["scan"]));
}

#[test]
fn init_creates_json_config() {
    let project = Project::new();
    let output = project.run(&["init"]);
    assert_cli_snapshot!(format!(
        "{output}=== .todorc.json\n{}",
        project.read(".todorc.json")
    ));
}

#[test]
fn init_refuses_to_overwrite_without_force() {
    let project = Project::new().file(".todorc.json", "{}");
    assert_cli_snapshot!(project.run(&["init"]));
}

#[test]
fn init_force_overwrites() {
    let project = Project::new().file(".todorc.json", "{}");
    let output = project.run(&["init", "--force", "-q"]);
    assert_cli_snapshot!(format!(
        "{output}=== .todorc.json\n{}",
        project.read(".todorc.json")
    ));
}
