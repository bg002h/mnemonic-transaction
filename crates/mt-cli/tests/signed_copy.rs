//! The line `SIGNED COPY <8 hex>`: a check number of the whole signed transaction,
//! the first 8 characters of its wtxid. The set number comes from the txid, which
//! does not cover the witness, so two signings of one payment share it; this number
//! tells them apart, and every mixture of their plates, without the file.

use assert_cmd::Command;
use bitcoin::hex::DisplayHex;
use bitcoin::{ScriptBuf, Transaction};

mod common;

fn mt(args: &[&str], stdin: &[u8]) -> (String, String, Option<i32>) {
    let o = Command::cargo_bin("mt")
        .unwrap()
        .env("PATH", "/nonexistent")
        .args(args)
        .write_stdin(stdin.to_vec())
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
        o.status.code(),
    )
}

fn der(fill: u8) -> Vec<u8> {
    let mut s = vec![0x30, 68, 2, 32];
    s.extend([fill; 32]);
    s.extend([2, 32]);
    s.extend([fill ^ 0x55; 32]);
    s.push(1);
    s
}

/// A payment of two 2-of-3 P2WSH coins, signed by the keys that `fill` stands for.
fn payment(fill: u8) -> Transaction {
    let mut script = vec![0x52];
    for k in 1..=3u8 {
        script.extend([33, 2]);
        script.extend([k; 32]);
    }
    script.extend([0x53, 0xae]);
    let input = |vout: u32| bitcoin::TxIn {
        previous_output: bitcoin::OutPoint {
            txid: "11".repeat(32).parse().unwrap(),
            vout,
        },
        script_sig: ScriptBuf::new(),
        sequence: bitcoin::Sequence(0xFFFF_FFFD),
        witness: bitcoin::Witness::from_slice(&[
            vec![],
            der(0x11),
            der(fill + u8::try_from(vout).unwrap()),
            script.clone(),
        ]),
    };
    Transaction {
        version: bitcoin::transaction::Version::TWO,
        lock_time: bitcoin::absolute::LockTime::ZERO,
        input: vec![input(0), input(1)],
        output: vec![bitcoin::TxOut {
            value: bitcoin::Amount::from_sat(90_000),
            script_pubkey: ScriptBuf::from([&[0x00, 0x14][..], &[9; 20]].concat()),
        }],
    }
}

/// The payment of a legacy coin: no witness.
fn legacy() -> Transaction {
    let mut tx = payment(0x22);
    tx.input.truncate(1);
    tx.input[0].witness = bitcoin::Witness::new();
    let mut s = vec![71];
    s.extend(der(0x11));
    s.extend([33, 2]);
    s.extend([3; 32]);
    tx.input[0].script_sig = ScriptBuf::from(s);
    tx
}

fn hex(tx: &Transaction) -> String {
    bitcoin::consensus::serialize(tx).to_lower_hex_string()
}

fn strings(tx: &Transaction) -> Vec<String> {
    let bytes = bitcoin::consensus::serialize(tx);
    mt_codec::string_layer::pipeline::encode(&bytes, &tx.compute_txid().to_string()).unwrap()
}

fn line(tx: &Transaction) -> String {
    format!("SIGNED COPY {}", &tx.compute_wtxid().to_string()[..8])
}

fn times(text: &str, line: &str) -> usize {
    text.lines().filter(|l| l.trim() == line).count()
}

#[test]
fn encode_verify_decode_and_inspect_print_the_same_number() {
    for tx in [payment(0x22), legacy()] {
        let (raw, set, want) = (hex(&tx), strings(&tx).join("\n"), line(&tx));
        // In the report, and in the legend that is cut.
        for args in [&["encode"][..], &["encode", "--qr"]] {
            let (_, err, code) = mt(args, raw.as_bytes());
            assert_eq!(code, Some(0), "{err}");
            assert_eq!(times(&err, &want), 2, "{args:?}: {err}");
            assert!(err.contains(&format!("\n    {want}\n")), "{err}");
        }
        for verb in ["verify", "decode"] {
            let (_, err, code) = mt(&[verb], set.as_bytes());
            assert_eq!(code, Some(0), "{err}");
            assert_eq!(times(&err, &want), 1, "{verb}: {err}");
        }
        for input in [&raw, &set] {
            let (out, _, _) = mt(&["inspect"], input.as_bytes());
            assert_eq!(times(&out, &want), 1, "{out}");
        }
        for (args, input) in [
            (["decode", "--json"], &set),
            (["inspect", "--json"], &set),
            (["inspect", "--json"], &raw),
        ] {
            let (out, err, _) = mt(&args, input.as_bytes());
            let doc = if args[0] == "decode" { err } else { out };
            let doc: serde_json::Value = serde_json::from_str(&doc).unwrap();
            assert_eq!(doc["signed_copy"], want["SIGNED COPY ".len()..], "{args:?}");
        }
    }
    // Without a witness the txid covers everything, and the number is its first 8.
    let tx = legacy();
    assert_eq!(
        line(&tx),
        format!("SIGNED COPY {}", &tx.compute_txid().to_string()[..8])
    );
}

/// `repair` prints the number of the set it corrected, if the set is complete: a wrong
/// correction in a signature passes the checksum, and the txid too.
#[test]
fn repair_prints_the_number_of_a_complete_set() {
    for tx in [payment(0x22), legacy()] {
        let mut set = strings(&tx);
        for wrong in [false, true] {
            if wrong {
                let last = set[1].pop().unwrap();
                set[1].push(if last == 'q' { 'p' } else { 'q' });
            }
            let (_, err, _) = mt(&["repair"], set.join("\n").as_bytes());
            assert_eq!(times(&err, &line(&tx)), 1, "{err}");
            assert!(
                err.contains("Compare it with that line on the plate, if there is one."),
                "{err}"
            );
        }
        // A set with a string missing has no transaction, and no number.
        let (_, err, _) = mt(&["repair"], set[1..].join("\n").as_bytes());
        assert!(!err.contains("SIGNED COPY"), "{err}");
    }
}

/// A PSBT without all its signatures is no signed copy, and gets no number.
#[test]
fn an_unfinished_psbt_has_no_number() {
    let mut tx = payment(0x22);
    for i in &mut tx.input {
        i.witness = bitcoin::Witness::new();
    }
    let psbt = bitcoin::Psbt::from_unsigned_tx(tx).unwrap().serialize();
    let (out, _, _) = mt(&["inspect"], &psbt);
    assert!(
        out.contains("SIGNED COPY UNKNOWN   (this PSBT is not finalized)"),
        "{out}"
    );
    let (out, _, _) = mt(&["inspect", "--json"], &psbt);
    let doc: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(doc["signed_copy"].is_null(), "{out}");
}

/// `verify` without the file says what to do with the number, and the way on for a
/// plate that has no such line.
#[test]
fn verify_says_to_compare_the_number_with_the_plate() {
    let tx = payment(0x22);
    let set = strings(&tx).join("\n");
    let (_, err, _) = mt(&["verify"], set.as_bytes());
    let flat = err.split_whitespace().collect::<Vec<_>>().join(" ");
    for says in [
        "NOT CHECKED: the signatures.",
        "Compare the SIGNED COPY number above with that line on the plate.",
        "If the plate has no such line,",
        "mt verify --transaction tx.psbt < typed-from-steel.txt",
    ] {
        assert!(flat.contains(says), "{says}: {err}");
    }
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), hex(&tx)).unwrap();
    let (_, err, code) = mt(
        &["verify", "--transaction", file.path().to_str().unwrap()],
        set.as_bytes(),
    );
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(times(&err, &line(&tx)), 1, "{err}");
    assert!(!err.contains("NOT CHECKED: the signatures"), "{err}");
}

/// Two signings of one payment that Bitcoin Core made, mixed plate by plate: `verify`
/// passes every mixture, and its number is that of neither signing. A wrong correction
/// in a signature shows the same way.
#[test]
fn every_mixture_of_two_signings_shows_another_number() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/two_signings.json"
    );
    let f: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let of = |name: &str| -> Transaction {
        let bytes = common::hex_to_bytes(f[name].as_str().unwrap());
        bitcoin::consensus::deserialize(&bytes).unwrap()
    };
    let (one, two) = (of("hex_12"), of("hex_13"));
    assert_eq!(one.compute_txid(), two.compute_txid());
    let (a, b) = (strings(&one), strings(&two));
    let differ: Vec<usize> = (0..a.len()).filter(|&i| a[i] != b[i]).collect();
    assert_eq!(differ.len(), 4, "{differ:?}");
    let verify = |set: &[String]| {
        let (_, err, _) = mt(&["verify"], set.join("\n").as_bytes());
        assert!(err.contains("mt verify: OK"), "{err}");
        assert_eq!(err.matches("  SIGNED COPY ").count(), 1, "{err}");
        (times(&err, &line(&one)), times(&err, &line(&two)))
    };
    let all = (1u32 << differ.len()) - 1;
    for picked in 0..=all {
        let mut mix = a.clone();
        for (bit, &i) in differ.iter().enumerate() {
            if (picked >> bit) & 1 == 1 {
                mix[i].clone_from(&b[i]);
            }
        }
        let wanted = (usize::from(picked == 0), usize::from(picked == all));
        assert_eq!(verify(&mix), wanted, "{picked:04b}");
    }
    let mut wrong = a.clone();
    wrong[6] = f["five_wrong"].as_str().unwrap().to_owned();
    assert_eq!(verify(&wrong), (0, 0));
}
