use foldercheck::{Config, Level, check};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn touch(root: &Path, files: &[&str]) {
    for file in files {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }
}

fn config(yaml: &str) -> Config {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("c.yml");
    fs::write(&path, yaml).unwrap();
    Config::load(&path).unwrap()
}

#[test]
fn counts_direct_files_per_folder_and_rule() {
    let dir = tempfile::tempdir().unwrap();
    touch(
        dir.path(),
        &[
            "src/a.rs",
            "src/b.rs",
            "src/c.rs",
            "src/x.md",
            "src/sub/d.rs",
        ],
    );
    let c =
        config("rules:\n  - pattern: '**/*.rs'\n    warn: 1\n    error: 2\n    message: split\n");
    let v = check(dir.path(), &c).unwrap();
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].folder, PathBuf::from("src"));
    assert_eq!((v[0].count, v[0].limit, v[0].level), (3, 2, Level::Error));
    assert_eq!(v[0].message.as_deref(), Some("split"));
}

#[test]
fn warn_only_first_rule_wins_and_exclude() {
    let dir = tempfile::tempdir().unwrap();
    touch(
        dir.path(),
        &[
            "a_test.rs",
            "b_test.rs",
            "c.rs",
            "d.rs",
            "gen/e.rs",
            "gen/f.rs",
        ],
    );
    let yaml = "rules:\n  - pattern: '**/*_test.rs'\n    error: 5\n  - pattern: '**/*.rs'\n    warn: 1\nexclude: ['gen/**']\n";
    let v = check(dir.path(), &config(yaml)).unwrap();
    assert_eq!(v.len(), 1);
    assert_eq!(
        (v[0].folder.to_str(), v[0].count, v[0].level),
        (Some("."), 2, Level::Warn)
    );
}

#[test]
fn respects_gitignore() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), &["target/a", "target/b", "target/c"]);
    fs::write(dir.path().join(".gitignore"), "target\n").unwrap();
    assert!(
        check(dir.path(), &Config::single("**/*", 1))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn rejects_rule_without_limits() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("c.yml");
    fs::write(&path, "rules:\n  - pattern: '**/*'\n").unwrap();
    assert!(Config::load(&path).is_err());
}

#[test]
fn binary_exit_codes() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), &["a.rs", "b.rs", "c.rs"]);
    let run = |extra: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_foldercheck"))
            .arg(dir.path())
            .args(extra)
            .output()
            .unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap())
    };
    let (ok, stdout) = run(&["--max", "2", "--pattern", "**/*.rs"]);
    assert!(!ok);
    assert!(
        stdout.contains("error: ./ has 3 files matching `**/*.rs` (max 2)"),
        "{stdout}"
    );
    assert!(run(&["--max", "3"]).0);
    let yaml = "rules:\n  - pattern: '**/*.rs'\n    warn: 1\n";
    fs::write(dir.path().join("foldercheck.yml"), yaml).unwrap();
    assert!(run(&[]).0);
}
