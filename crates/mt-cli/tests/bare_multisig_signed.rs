//! mt-half-signed-bare-multisig-encoded: a bare output's scriptSig with only a
//! part of its signatures is not a signed one.
//!
//! The rows are `tests/fixtures/bare_multisig_signed_v1.json`, judged by Bitcoin
//! Core on regtest (`scripts/gen-bare-multisig-signed.py`): `signed` is whether
//! a block holding the transaction is valid. me and the device take the same
//! rows when they take the same rule.

use assert_cmd::Command;

mod common;
use common::exit::INVALID;
use common::hex_to_bytes;

/// `mt`, offline: no `bitcoin-cli` on the child's `PATH`.
fn mt() -> Command {
    let mut c = Command::cargo_bin("mt").unwrap();
    c.env("PATH", "/nonexistent");
    c
}

fn vectors() -> Vec<serde_json::Value> {
    let p = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/bare_multisig_signed_v1.json"
    );
    let doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    doc["vectors"].as_array().unwrap().clone()
}

fn named(name: &str) -> serde_json::Value {
    vectors()
        .into_iter()
        .find(|v| v["name"] == name)
        .unwrap_or_else(|| panic!("no vector named {name}"))
}

fn encode(hex: &str) -> (String, String, Option<i32>) {
    let out = mt()
        .args(["encode", "--qr", "--offline"])
        .write_stdin(hex.to_string())
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

const NO_SIGNATURE: &str = "input 0's satisfaction carries no signature";

#[test]
fn mt_half_signed_bare_multisig_is_refused() {
    let v = named("bare_2_of_2_first_signature_only");
    let (out, err, rc) = encode(v["hex"].as_str().unwrap());
    assert_eq!(rc, Some(INVALID), "{err}");
    assert!(
        err.contains(&format!("mt encode: REFUSED — §8.6, {NO_SIGNATURE}")),
        "{err}"
    );
    assert!(out.is_empty(), "a refusal wrote to stdout:\n{out}");
}

/// Every row: `mt encode` takes exactly what Bitcoin Core takes.
#[test]
fn mt_bare_multisig_signed_vectors_agree_with_bitcoin_core() {
    let mut wrong = Vec::new();
    let mut counts = (0, 0);
    for v in vectors() {
        let name = v["name"].as_str().unwrap().to_string();
        let signed = v["signed"].as_bool().unwrap();
        let (out, err, rc) = encode(v["hex"].as_str().unwrap());
        let agrees = if signed {
            counts.0 += 1;
            rc == Some(0) && !out.is_empty()
        } else {
            counts.1 += 1;
            rc == Some(INVALID) && out.is_empty() && err.contains(NO_SIGNATURE)
        };
        if !agrees {
            wrong.push(format!("{name}: signed={signed}, exit {rc:?}"));
        }
    }
    assert!(wrong.is_empty(), "{} rows: {wrong:#?}", wrong.len());
    assert!(counts.0 >= 50 && counts.1 >= 50, "{counts:?}");
}

/// `mt verify --transaction` of a row's raw hex, against strings that hold the
/// same bytes.
fn verify_against_itself(hex: &str) -> (String, Option<i32>) {
    let bytes = hex_to_bytes(hex);
    let tx: bitcoin::Transaction = bitcoin::consensus::deserialize(&bytes).unwrap();
    let strings =
        mt_codec::string_layer::pipeline::encode(&bytes, &tx.compute_txid().to_string()).unwrap();
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), hex).unwrap();
    let out = mt()
        .args(["verify", "--transaction"])
        .arg(file.path())
        .write_stdin(strings.join("\n"))
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

/// The byte-identical fast path of `verify` does not say OK to a half-signed
/// bare multisig, as it does not to a half-signed P2SH one.
#[test]
fn mt_half_signed_bare_multisig_verify_fast_path() {
    let v = named("bare_2_of_2_first_signature_only");
    let (err, rc) = verify_against_itself(v["hex"].as_str().unwrap());
    assert_eq!(rc, Some(INVALID), "{err}");
    assert!(
        err.contains(&format!("mt verify: REFUSED — §8.6, {NO_SIGNATURE}")),
        "{err}"
    );
    assert!(!err.contains("mt verify: OK"), "{err}");
    assert!(!err.contains("WARNING: input 0"), "said twice:\n{err}");
}

/// Every row through `verify --transaction`: a signed one is OK, a half-signed
/// one is refused, and one with no signature at all gets the warning it got
/// before the rule.
#[test]
fn mt_bare_multisig_verify_transaction_agrees_with_bitcoin_core() {
    let mut wrong = Vec::new();
    for v in vectors() {
        let name = v["name"].as_str().unwrap().to_string();
        let none = name.ends_with("_no_signature") || name.ends_with("_signatures_0");
        let (err, rc) = verify_against_itself(v["hex"].as_str().unwrap());
        let agrees = if v["signed"].as_bool().unwrap() {
            rc == Some(0) && err.contains("mt verify: OK") && !err.contains("no signature")
        } else if none {
            rc == Some(0) && err.contains("WARNING: no signature for input 0.")
        } else {
            rc == Some(INVALID) && !err.contains("mt verify: OK")
        };
        if !agrees {
            wrong.push(format!("{name}: exit {rc:?}"));
        }
    }
    assert!(wrong.is_empty(), "{} rows: {wrong:#?}", wrong.len());
}

/// Where the spent script is known (a PSBT says it), the refusal keeps the
/// counts it had before the rule.
#[test]
fn mt_half_signed_bare_multisig_psbt_keeps_the_count() {
    let v = named("bare_2_of_2_first_signature_only");
    let bytes = hex_to_bytes(v["hex"].as_str().unwrap());
    let mut tx: bitcoin::Transaction = bitcoin::consensus::deserialize(&bytes).unwrap();
    let script_sig = std::mem::take(&mut tx.input[0].script_sig);
    let mut psbt = bitcoin::Psbt::from_unsigned_tx(tx).unwrap();
    psbt.inputs[0].witness_utxo = Some(bitcoin::TxOut {
        value: bitcoin::Amount::from_sat(100_000),
        script_pubkey: bitcoin::ScriptBuf::from(hex_to_bytes(v["script_pubkey"].as_str().unwrap())),
    });
    psbt.inputs[0].final_script_sig = Some(script_sig);
    let hex: String = psbt
        .serialize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), hex_to_bytes(&hex)).unwrap();
    let out = mt()
        .args(["encode", "--qr", "--offline", "--in"])
        .arg(file.path())
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(INVALID), "{err}");
    assert!(
        err.contains("input 0 is half-signed: 1 of 2 required signatures present"),
        "{err}"
    );
}
