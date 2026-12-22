//! The version rule for `mt1` as `mt` shows it (`SPEC_versioning_v0_1`, R16,
//! R26-R31, R59). Every string comes from the shared vector file.

use assert_cmd::Command;
use mt_codec::string_layer::pipeline;

mod common;
use common::exit::{INVALID, REPAIRED, UNVERIFIED};

const VECTORS: &str = include_str!("../../../testdata/version-rule.tsv");

const DAMAGED: &str = "could not be read: more than 4 characters differ from what was engraved";

struct Row {
    id: &'static str,
    result: &'static str,
    strings: Vec<String>,
    sentence: &'static str,
    corrected: &'static str,
}

fn rows() -> Vec<Row> {
    VECTORS
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut f = l.split('\t');
            let id = f.next()?;
            if f.next()? != "mt1" {
                return None;
            }
            Some(Row {
                id,
                result: f.next()?,
                strings: f.next()?.split(',').map(str::to_string).collect(),
                sentence: f.next().unwrap_or(""),
                corrected: f.next().unwrap_or(""),
            })
        })
        .collect()
}

fn row(id: &str) -> Row {
    rows().into_iter().find(|r| r.id == id).unwrap()
}

/// `mt <verb>`, offline, with the strings on stdin: (code, stdout, stderr).
fn mt(verb: &str, strings: &[String]) -> (Option<i32>, String, String) {
    let o = Command::cargo_bin("mt")
        .unwrap()
        .env("PATH", "/nonexistent")
        .arg(verb)
        .write_stdin(strings.join("\n") + "\n")
        .output()
        .unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

/// One character of the data part changed, at whole-string position `at`.
fn damage(s: &str, at: &[usize]) -> String {
    const ALPHABET: &str = "qpzry9x8gf2tvdw0s3jn54khce6mua7l";
    let mut c: Vec<char> = s.chars().collect();
    for &p in at {
        let cur = ALPHABET.find(c[p]).unwrap();
        c[p] = ALPHABET.as_bytes()[(cur + 7) % 32] as char;
    }
    c.into_iter().collect()
}

/// The refusal's header line must END with the sentence: the program's usual
/// beginning and nothing after it (R22).
fn refused(verb: &str, strings: &[String], sentence: &str) -> Result<(), String> {
    let (code, out, err) = mt(verb, strings);
    if code == Some(i32::from(INVALID))
        && out.is_empty()
        && err
            .lines()
            .any(|l| l.starts_with("mt ") && l.ends_with(sentence))
    {
        Ok(())
    } else {
        Err(format!("mt {verb}: {code:?}: {}", err.trim()))
    }
}

fn check(r: &Row) -> Result<(), String> {
    match r.result {
        "ok" => {
            pipeline::decode(&r.strings).map_err(|e| e.to_string())?;
            let (code, _, err) = mt("decode", &r.strings);
            (code == Some(0)).then_some(()).ok_or(err)
        }
        "version" => {
            let text = pipeline::decode(&r.strings)
                .err()
                .map(|e| e.to_string())
                .unwrap_or_default();
            if text != r.sentence {
                return Err(format!("codec: {text}"));
            }
            refused("decode", &r.strings, r.sentence)
        }
        "repair" => {
            refused("decode", &r.strings, r.sentence)?;
            let (code, out, err) = mt("repair", &r.strings);
            let line = format!("mt repair: corrected, but {}", r.sentence);
            if code != Some(i32::from(REPAIRED | UNVERIFIED | INVALID))
                || out != format!("{}\n", r.corrected)
                || err.lines().filter(|l| *l == line).count() != 1
            {
                return Err(format!("mt repair: {code:?}: {out}{}", err.trim()));
            }
            refused("decode", &[r.corrected.to_string()], r.sentence)
        }
        other => Err(format!("unknown result {other}")),
    }
}

#[test]
fn versioning_mt_vectors() {
    let rows = rows();
    assert_eq!(rows.len(), 64);
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|r| check(r).err().map(|e| format!("{}: {e}", r.id)))
        .collect();
    assert!(
        wrong.is_empty(),
        "{} wrong\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn versioning_mt_true_damage_text_stays() {
    // Five wrong characters: no checksum can be made to hold, whatever the
    // version on the string.
    for id in ["mt1-ok-set", "mt1-version-2-set"] {
        let first = row(id).strings[0].clone();
        let damaged = damage(&first, &[20, 30, 40, 50, 60]);
        for verb in ["decode", "repair"] {
            let (code, out, err) = mt(verb, std::slice::from_ref(&damaged));
            assert_eq!(code, Some(i32::from(INVALID)), "{id} {verb}: {err}");
            assert!(out.is_empty(), "{id} {verb}");
            assert!(
                err.contains(&format!("string 1 {DAMAGED}")),
                "{id} {verb}: {err}"
            );
        }
    }
}

#[test]
fn versioning_repair_unread_set() {
    let r = row("mt1-version-2-set");
    let mut damaged = r.strings.clone();
    damaged[0] = damage(&damaged[0], &[40]);
    let (code, out, err) = mt("repair", &damaged);
    assert_eq!(
        code,
        Some(i32::from(REPAIRED | UNVERIFIED | INVALID)),
        "{err}"
    );
    assert_eq!(out, r.strings.join("\n") + "\n");
    let t6: Vec<&str> = err
        .lines()
        .filter(|l| l.contains("corrected, but"))
        .collect();
    assert_eq!(
        t6,
        ["mt repair: corrected, but mt1 version 2 is not one this release reads (it reads 1)"],
        "{err}"
    );
}

/// A string that needed no correction: the plain refusal (R28). No plan row.
#[test]
fn mt_repair_of_a_clean_unread_set_is_a_plain_refusal() {
    let r = row("mt1-version-2-set");
    refused(
        "repair",
        &r.strings,
        "mt1 version 2 is not one this release reads (it reads 1)",
    )
    .unwrap();
}
