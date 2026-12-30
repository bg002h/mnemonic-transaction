//! `mt_cli::repair::set_argv_warned`: a program that uses the library and has
//! printed the history steps itself says so, and a refusal from `run` then
//! leaves them out. The flag is process-wide and cannot be cleared, so this
//! file is its own test binary and holds one test.

use mt_cli::repair::{RepairIo, RepairRequest, StdoutFacts, run, set_argv_warned};

/// A refusal that carries the history steps: a `--separator` long enough to
/// be a typed secret. It is refused before any input is read.
fn refusal() -> String {
    let mut req = RepairRequest::new("mnemonic repair");
    req.group_size = Some(5);
    req.separator = "q".repeat(40);
    let mut input: &[u8] = b"";
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let facts = StdoutFacts {
        is_terminal: false,
        closed_at_start: false,
        read_only: false,
    };
    let outcome = run(
        req,
        &mut RepairIo::new(&mut input, &mut out, &mut err, facts),
    );
    assert_eq!(outcome.code, 64);
    assert!(out.is_empty());
    String::from_utf8(err).unwrap()
}

#[test]
fn set_argv_warned_leaves_the_history_steps_out_of_a_refusal() {
    const STEPS: &str = "YOUR SHELL MAY HAVE KEPT THIS COMMAND";
    const LEAD: &str = "mt does not print that value back";

    let before = refusal();
    assert!(before.starts_with("mnemonic repair: REFUSED"), "{before}");
    assert_eq!(before.matches(STEPS).count(), 1, "{before}");
    assert!(before.contains(LEAD), "{before}");

    set_argv_warned();

    let after = refusal();
    assert!(!after.contains(STEPS), "{after}");
    assert!(!after.contains(LEAD), "{after}");
    // Nothing else of the refusal changes.
    assert!(before.starts_with(&after), "{before}\n---\n{after}");
}
