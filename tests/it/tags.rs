use crate::assert_cli_snapshot;
use crate::support::Project;

#[test]
fn list() {
    assert_cli_snapshot!(Project::new().run(&["tags"]));
}

#[test]
fn list_json() {
    assert_cli_snapshot!(Project::new().run(&["tags", "--format", "json"]));
}

#[test]
fn add_writes_local_config() {
    let project = Project::new().file(".todorc.json", r#"{"tags": ["TODO"]}"#);
    let output = project.run(&["tags", "--add", "security"]);
    assert_cli_snapshot!(format!(
        "{output}=== .todorc.json\n{}",
        project.read(".todorc.json")
    ));
}

#[test]
fn add_existing_tag() {
    let project = Project::new().file(".todorc.json", r#"{"tags": ["TODO"]}"#);
    assert_cli_snapshot!(project.run(&["tags", "--add", "todo"]));
}

#[test]
fn remove_tag() {
    let project = Project::new().file(".todorc.json", r#"{"tags": ["TODO", "FIXME"]}"#);
    let output = project.run(&["tags", "--remove", "fixme"]);
    assert_cli_snapshot!(format!(
        "{output}=== .todorc.json\n{}",
        project.read(".todorc.json")
    ));
}

#[test]
fn remove_unknown_tag_suggests() {
    let project = Project::new().file(".todorc.json", r#"{"tags": ["TODO", "FIXME"]}"#);
    assert_cli_snapshot!(project.run(&["tags", "--remove", "fixm"]));
}

#[test]
fn reset() {
    let project = Project::new().file(".todorc.json", r#"{"tags": ["ONLY"]}"#);
    let output = project.run(&["tags", "--reset", "-q"]);
    assert_cli_snapshot!(format!(
        "{output}=== .todorc.json\n{}",
        project.read(".todorc.json")
    ));
}

#[test]
fn add_does_not_persist_env_or_parent_config() {
    let project = Project::new()
        .file(
            ".todorc.json",
            r#"{"tags": ["TODO"], "exclude": ["vendor/**"]}"#,
        )
        .file("sub/keep.txt", "");
    let mut cmd = project.cmd();
    cmd.current_dir(project.join("sub"))
        .env("TODO_TREE_FORMAT", "flat")
        .args(["tags", "--add", "SECURITY"]);
    cmd.output().unwrap();
    let sub = std::fs::read_to_string(project.join("sub/.todorc.json"))
        .unwrap_or_else(|_| "<missing>".into());
    assert_cli_snapshot!(format!(
        "=== .todorc.json\n{}\n=== sub/.todorc.json\n{sub}",
        project.read(".todorc.json")
    ));
}
