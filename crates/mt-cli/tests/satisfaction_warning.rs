//! mt-repair-verify-satisfaction-check: `repair` and `verify` run `encode`'s
//! satisfaction guard too, as a warning. Exit codes and stdout do not change.

use assert_cmd::Command;

mod common;
use common::exit::{NO, OK};
use common::hex_to_bytes;

fn mt() -> Command {
    let mut c = Command::cargo_bin("mt").unwrap();
    c.env("PATH", "/nonexistent");
    c
}

/// A signature by its shape, with the hash type byte `flag`.
fn der(flag: u8) -> Vec<u8> {
    let mut s = vec![0x30, 68, 2, 32];
    s.extend([0x11u8; 32]);
    s.extend([2, 32]);
    s.extend([0x22u8; 32]);
    s.push(flag);
    s
}

/// A one-input transaction with this witness.
fn spend(witness: &[Vec<u8>]) -> Vec<u8> {
    bitcoin::consensus::serialize(&bitcoin::Transaction {
        version: bitcoin::transaction::Version::TWO,
        lock_time: bitcoin::absolute::LockTime::ZERO,
        input: vec![bitcoin::TxIn {
            previous_output: bitcoin::OutPoint {
                txid: "11".repeat(32).parse().unwrap(),
                vout: 0,
            },
            script_sig: bitcoin::ScriptBuf::new(),
            sequence: bitcoin::Sequence(0xFFFF_FFFD),
            witness: bitcoin::Witness::from_slice(witness),
        }],
        output: vec![bitcoin::TxOut {
            value: bitcoin::Amount::from_sat(999_000),
            script_pubkey: bitcoin::ScriptBuf::from(vec![0x6a]),
        }],
    })
}

fn half_signed_bare() -> Vec<u8> {
    let p = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/bare_multisig_signed_v1.json"
    );
    let doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    let row = doc["vectors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["name"] == "bare_2_of_2_first_signature_only")
        .unwrap()
        .clone();
    hex_to_bytes(row["hex"].as_str().unwrap())
}

fn strings(bytes: &[u8]) -> String {
    let tx: bitcoin::Transaction = bitcoin::consensus::deserialize(bytes).unwrap();
    let mut s = mt_codec::string_layer::pipeline::encode(bytes, &tx.compute_txid().to_string())
        .unwrap()
        .join("\n");
    s.push('\n');
    s
}

/// `(stdout, stderr, exit code)`.
fn run(args: &[&str], stdin: &str) -> (String, String, Option<i32>) {
    let out = mt()
        .args(args)
        .write_stdin(stdin.to_string())
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

fn flat(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

const NO_SIGNATURE: &str = "WARNING: input 0's satisfaction carries no signature";
const NO_SIGNATURE_BODY: &str = "Nothing in this input's witness or scriptSig is shaped like a \
     signature. If this path requires a key, finish signing in the wallet. If it requires only a \
     timelock and a hash preimage, no signature binds the outputs and another holder can rewrite \
     them.";
const SIGHASH_NONE: &str = "WARNING: input 0 is signed with sighash 0x02, not SIGHASH_ALL";

fn unsigned() -> Vec<u8> {
    spend(&[vec![0xab; 4], vec![0x51]])
}

fn sighash_none() -> Vec<u8> {
    spend(&[der(0x02), vec![2; 33]])
}

fn signed() -> Vec<u8> {
    spend(&[der(0x01), vec![2; 33]])
}

#[test]
fn mt_verify_warns_of_what_the_satisfaction_guard_finds() {
    for (tx, head) in [
        (unsigned(), NO_SIGNATURE),
        (sighash_none(), SIGHASH_NONE),
        (half_signed_bare(), NO_SIGNATURE),
    ] {
        let (out, err, rc) = run(&["verify"], &strings(&tx));
        assert_eq!(rc, Some(OK), "{err}");
        assert!(out.is_empty(), "{out}");
        assert!(err.contains("mt verify: OK"), "{err}");
        assert!(err.contains(head), "{head}:\n{err}");
        assert!(!err.contains("REFUSED"), "{err}");
    }
    let (_, err, _) = run(&["verify"], &strings(&unsigned()));
    assert!(flat(&err).contains(NO_SIGNATURE_BODY), "{err}");
}

#[test]
fn mt_repair_warns_of_what_the_satisfaction_guard_finds() {
    for (tx, head) in [
        (unsigned(), NO_SIGNATURE),
        (sighash_none(), SIGHASH_NONE),
        (half_signed_bare(), NO_SIGNATURE),
    ] {
        let given = strings(&tx);
        let (out, err, rc) = run(&["repair"], &given);
        assert_eq!(rc, Some(OK), "{err}");
        let printed: String = out.split_whitespace().collect();
        let wanted: String = given.split_whitespace().collect();
        assert_eq!(printed, wanted, "stdout is the strings and nothing else");
        assert!(err.contains(head), "{head}:\n{err}");
        assert!(!err.contains("REFUSED"), "{err}");
    }
}

/// A comparison that fails says so as before, and the warning is there too.
#[test]
fn mt_verify_warns_when_the_comparison_fails() {
    let file = tempfile::NamedTempFile::new().unwrap();
    let other: String = signed().iter().map(|b| format!("{b:02x}")).collect();
    std::fs::write(file.path(), other).unwrap();
    let (out, err, rc) = run(
        &["verify", "--transaction", file.path().to_str().unwrap()],
        &strings(&sighash_none()),
    );
    assert_eq!(rc, Some(NO), "{err}");
    assert!(out.is_empty(), "{out}");
    assert!(err.contains(SIGHASH_NONE), "{err}");
}

/// The control: a signed transaction gets no such warning.
#[test]
fn mt_repair_verify_signed_transaction_gets_no_satisfaction_warning() {
    let given = strings(&signed());
    for verb in ["verify", "repair"] {
        let (_, err, rc) = run(&[verb], &given);
        assert_eq!(rc, Some(OK), "{err}");
        assert!(!err.contains("satisfaction"), "{verb}: {err}");
        assert!(!err.contains("sighash"), "{verb}: {err}");
    }
}
