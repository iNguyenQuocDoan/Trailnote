//! Several `trailnote` processes, as when more than one agent works on a project.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

fn trailnote(home: &Path, project: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_trailnote"));
    command.env("TRAILNOTE_HOME", home).current_dir(project).args(args).stdout(Stdio::null());
    command
}

fn run(command: &mut Command) {
    let output = command.output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

/// The command where no lock file can be made: every platform's temp folder is missing.
fn without_lock(mut command: Command, dir: &Path) -> String {
    let missing = dir.join("missing");
    let output = command.env("TMPDIR", &missing).env("TMP", &missing).env("TEMP", &missing).output().unwrap();
    assert!(!output.status.success(), "written without a lock");
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn changes_by_several_processes_are_all_kept() {
    let dir = tempfile::tempdir().unwrap();
    let (home, project) = (dir.path().join("home"), dir.path().join("p"));
    fs::create_dir(&project).unwrap();
    run(&mut trailnote(&home, &project, &["init", "--for", "code"]));
    let tags: Vec<String> = (0..12).map(|n| format!("tag{n}")).collect();
    let started: Vec<_> = tags
        .iter()
        .map(|tag| trailnote(&home, &project, &["tag", "STATUS", "--add", tag]).spawn().unwrap())
        .collect();
    for mut process in started {
        assert!(process.wait().unwrap().success());
    }
    let note = fs::read_to_string(project.join(".memory/STATUS.md")).unwrap();
    let index = fs::read_to_string(project.join(".memory/INDEX.md")).unwrap();
    for tag in &tags {
        assert!(note.contains(tag.as_str()), "{tag} is lost: {note}");
        assert!(index.contains(tag.as_str()), "{tag} is not in the index: {index}");
    }
}

#[test]
fn a_status_is_set_listed_and_checked() {
    let dir = tempfile::tempdir().unwrap();
    let (home, project) = (dir.path().join("home"), dir.path().join("p"));
    fs::create_dir_all(project.join(".memory")).unwrap();
    let note = project.join(".memory/a.md");
    fs::write(&note, "# A\n").unwrap();
    let said = |args: &[&str]| {
        let output = trailnote(&home, &project, args).stdout(Stdio::piped()).output().unwrap();
        (output.status.success(), String::from_utf8(output.stdout).unwrap())
    };
    let line = "a.md  A  (status: outdated; verified: 2026-12-21)\n".to_string();
    assert_eq!(said(&["tag", "a", "--status", "outdated", "--verified", "2026-12-21"]), (true, line.clone()));
    assert_eq!(said(&["list"]), (true, line));
    assert_eq!(said(&["check"]), (true, "no problems\n".into()));
    for wrong in [["--status", "old"], ["--verified", "today"]] {
        assert!(!said(&["tag", "a", wrong[0], wrong[1]]).0, "{wrong:?}");
    }
    assert_eq!(said(&["tag", "a", "--status", "active", "--verified="]), (true, "a.md  A\n".into()));
    assert_eq!(fs::read_to_string(&note).unwrap(), "# A\n");
}

#[test]
fn without_a_lock_nothing_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let (home, project) = (dir.path().join("home"), dir.path().join("p"));
    fs::create_dir(&project).unwrap();

    let err = without_lock(trailnote(&home, &project, &["init", "--for", "code"]), dir.path());
    assert!(err.contains("trailnote.lock"), "{err}");
    assert!(!project.join(".memory").exists(), "a half-made project would get no starter notes next time");

    run(&mut trailnote(&home, &project, &["init", "--for", "code"]));
    let memory = project.join(".memory");
    let before = (fs::read_to_string(memory.join("STATUS.md")).unwrap(), fs::read_dir(&memory).unwrap().count());
    let source = dir.path().join("new.md");
    fs::write(&source, "# New\n").unwrap();
    for args in [vec!["tag", "STATUS", "--add", "x"], vec!["import", source.to_str().unwrap()]] {
        let err = without_lock(trailnote(&home, &project, &args), dir.path());
        assert!(err.contains("trailnote.lock"), "{args:?}: {err}");
    }
    let after = (fs::read_to_string(memory.join("STATUS.md")).unwrap(), fs::read_dir(&memory).unwrap().count());
    assert_eq!(before, after);
}
