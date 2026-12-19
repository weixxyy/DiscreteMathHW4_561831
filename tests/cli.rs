use std::process::{Command, Output};

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_dm4"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn solve_file() {
    let out = invoke(&["solve", "data/field.cnf"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("16 36  SAT\nv 1 -2 3 -4"));
}
#[test]
fn bad_commands_fail() {
    for args in [["task", "11"], ["solve", "missing-file.cnf"]] {
        let out = invoke(&args);
        assert!(!out.status.success());
        assert!(!out.stderr.is_empty());
    }
}
#[test]
fn export_preserves_user_files() {
    let dir = std::env::temp_dir().join(format!(
        "dm4-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let args = ["export", dir.to_str().unwrap()];
    assert!(invoke(&args).status.success());
    let file = dir.join("field.cnf");
    std::fs::write(&file, "keep").unwrap();
    assert!(!invoke(&args).status.success());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "keep");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn demo_matches_readme_transcript() {
    let out = invoke(&["demo"]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"),
        include_str!("../docs/demo.txt").replace("\r\n", "\n")
    );
}
