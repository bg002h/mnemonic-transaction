//! What `verify`'s OK does not cover must be said beside it.
//!
//! The set number comes from the txid, and the txid does not cover the witness.
//! Two signings of one transaction therefore share the prefix, and a string of the
//! one passes in the set of the other; and a wrong BCH correction in a signature
//! passes too. Both were run against Bitcoin Core 31.1 (regtest): it refuses both.

use assert_cmd::Command;
use serde_json::Value;

fn fixture() -> Value {
    let p = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/two_signings.json"
    );
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().to_owned())
        .collect()
}

/// `mt` without a node; returns the exit code and stderr in one line of words.
fn mt(args: &[&str], input: &str) -> (i32, String) {
    let o = Command::cargo_bin("mt")
        .unwrap()
        .env("PATH", "/nonexistent")
        .args(args)
        .write_stdin(input.to_owned())
        .output()
        .unwrap();
    let err = String::from_utf8(o.stderr).unwrap();
    let words: Vec<&str> = err.split_whitespace().collect();
    (o.status.code().unwrap(), words.join(" "))
}

const NOT_CHECKED: &str = "NOT CHECKED: the signatures.";

#[test]
fn verify_says_that_it_did_not_check_the_signatures() {
    let f = fixture();
    let mut set = strings(&f["strings_12"]);
    let other = strings(&f["strings_13"]);
    let n = (0..set.len()).find(|&i| set[i] != other[i]).unwrap();
    set[n].clone_from(&other[n]);
    let (code, err) = mt(&["verify"], &set.join("\n"));
    assert_eq!(code, 0, "{err}");
    assert!(err.contains(NOT_CHECKED), "{err}");
    assert!(
        err.contains("mt verify --transaction tx.psbt < typed-from-steel.txt"),
        "{err}"
    );
}

#[test]
fn verify_with_the_transaction_needs_no_such_line_and_finds_the_foreign_string() {
    let f = fixture();
    let mut set = strings(&f["strings_12"]);
    let mut file = tempfile::NamedTempFile::new().unwrap();
    std::io::Write::write_all(&mut file, f["hex_12"].as_str().unwrap().as_bytes()).unwrap();
    let path = file.path().to_str().unwrap().to_owned();
    let (code, err) = mt(&["verify", "--transaction", &path], &set.join("\n"));
    assert_eq!(code, 0, "{err}");
    assert!(!err.contains(NOT_CHECKED), "{err}");
    let other = strings(&f["strings_13"]);
    let n = (0..set.len()).find(|&i| set[i] != other[i]).unwrap();
    set[n].clone_from(&other[n]);
    let (code, err) = mt(&["verify", "--transaction", &path], &set.join("\n"));
    assert_eq!(code, 1, "{err}");
    assert!(
        err.contains("the signing data (the witness) differs"),
        "{err}"
    );
}

#[test]
fn encode_names_the_check_of_every_byte_for_the_string_plate() {
    let f = fixture();
    let (code, err) = mt(&["encode", "--offline"], f["hex_12"].as_str().unwrap());
    assert_eq!(code, 0, "{err}");
    assert!(
        err.contains("mt verify --transaction tx.psbt < typed-from-steel.txt"),
        "{err}"
    );
    assert!(err.contains("Two signings of one transaction"), "{err}");
}

/// The plate is right and five characters were typed wrong. "Re-cut it" alone
/// would have a good plate cut again from a wrong string.
#[test]
fn at_the_limit_the_string_is_read_again_before_it_is_cut_again() {
    let f = fixture();
    let mut set = strings(&f["strings_12"]);
    set[6] = f["five_wrong"].as_str().unwrap().to_owned();
    for verb in ["verify", "decode"] {
        let (code, err) = mt(&[verb], &set.join("\n"));
        assert_eq!(code, 16, "{err}");
        let again = err.find("FIRST read every string marked NO MARGIN LEFT from the steel again");
        let cut = err.find("Re-cut it.");
        assert!(again.is_some(), "{verb}: {err}");
        assert!(again < cut, "{verb}: {err}");
        assert!(err.contains("KEEP the old plate"), "{verb}: {err}");
    }
}
