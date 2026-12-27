//! A panic leaves a crash report and a complete log. The panic hook belongs to the whole
//! process, so the crash happens in a second one: this same program, running `child`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use backup::logging::{self, context};
use serde_json::Value;
use uuid::Uuid;

const CHILD: &str = "BACKUP_TEST_CRASH";

#[test]
fn child() {
    if env::var_os(CHILD).is_none() {
        return;
    }
    let _logging = logging::start("test");
    let _in_raid = context::enter_raid(Uuid::nil());
    context::set_step(42);
    context::set_graphics("a card".into());
    for number in 0..100 {
        tracing::info!(event = "counted", number, tenth = number as f32 / 10.0);
    }
    panic!("on purpose");
}

fn only_file(directory: &Path) -> PathBuf {
    let files: Vec<_> = fs::read_dir(directory)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(files.len(), 1, "{files:?}");
    files[0].clone()
}

#[test]
fn a_panic_leaves_a_report_and_the_whole_log() {
    let state = env::temp_dir().join(format!("backup-crash-{}", Uuid::new_v4()));
    let output = Command::new(env::current_exe().unwrap())
        .args(["--exact", "child"])
        .env(CHILD, "1")
        .env("XDG_STATE_HOME", &state)
        .output()
        .unwrap();
    assert!(!output.status.success());

    let log = fs::read_to_string(only_file(&state.join("backup/logs"))).unwrap();
    let lines: Vec<Value> = log
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 101);
    assert_eq!(lines[99]["number"], 99);
    assert_eq!(lines[99]["tenth"], 9.9);
    for line in &lines {
        for field in ["ts", "level", "service", "version", "session_id", "event"] {
            assert!(line[field].is_string(), "no {field} in {line}");
        }
        assert_eq!(line["raid_id"], Uuid::nil().to_string());
        assert_eq!(line["step"], 42);
    }
    assert_eq!(lines[100]["event"], "panicked");
    assert_eq!(lines[100]["message"], "on purpose");

    let report = only_file(&state.join("backup/crashes"));
    let crash = fs::read(report.join("crash.json")).unwrap();
    let crash: Value = serde_json::from_slice(&crash).unwrap();
    assert_eq!(crash["message"], "on purpose");
    assert_eq!(crash["graphics_card"], "a card");
    assert!(crash["location"].as_str().unwrap().contains("crash.rs"));
    let trace = fs::read_to_string(report.join("backtrace.txt")).unwrap();
    assert!(trace.contains("child"), "{trace}");
    assert_eq!(fs::read_to_string(report.join("log.jsonl")).unwrap(), log);
    fs::remove_dir_all(state).unwrap();
}
