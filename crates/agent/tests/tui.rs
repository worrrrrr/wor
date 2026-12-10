use std::sync::{Arc, Mutex, mpsc};
use std::thread;

use wor_agent::permission::Approver;
use wor_agent::tui::{ControlEvent, PendingApprover, diff_preview};

#[test]
fn approval_round_trip_allow_and_deny() {
    let (events, rx) = mpsc::channel();
    let pending = Arc::new(Mutex::new(None));
    let approver = PendingApprover::new(events, pending.clone());
    let handle = thread::spawn(move || approver.approve("write_file", "a.txt\nx"));

    match rx.recv().unwrap() {
        ControlEvent::Approval { tool, .. } => assert_eq!(tool, "write_file"),
        _ => panic!("expected approval"),
    }
    pending.lock().unwrap().take().unwrap().send(true).unwrap();
    assert!(handle.join().unwrap());

    let (events, rx) = mpsc::channel();
    let pending = Arc::new(Mutex::new(None));
    let approver = PendingApprover::new(events, pending.clone());
    let handle = thread::spawn(move || approver.approve("run_command", "ls"));
    let _ = rx.recv().unwrap();
    pending.lock().unwrap().take().unwrap().send(false).unwrap();
    assert!(!handle.join().unwrap());
}

#[test]
fn diff_preview_renders_old_and_new_sides() {
    let diff = diff_preview("apply_patch", "a.py\nreturn a - b\n---\nreturn a + b").unwrap();
    assert!(diff.contains("a.py"));
    assert!(diff.contains("- return a - b"));
    assert!(diff.contains("+ return a + b"));
    assert!(diff_preview("read_file", "a.py").is_none());
}
