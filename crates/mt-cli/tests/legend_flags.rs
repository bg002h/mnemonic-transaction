//! The legend flags `--from`, `--to` and `--to-label` are one line each.

use assert_cmd::Command;

/// mt-legend-label-newline: a line break or another control character in a
/// legend flag is refused (64) before any input is read, so no second legend
/// line can be forged.
#[test]
fn mt_legend_label_newline() {
    for flag in ["--from", "--to", "--to-label"] {
        for bad in ["a\nTO b", "a\rb", "a\tb", "a\u{1b}[2Kb", "a\u{85}b", "a\u{2028}b", "a\u{2029}b"] {
            let out = Command::cargo_bin("mt")
                .unwrap()
                .args(["encode", "--in", "/nonexistent", flag, bad])
                .output()
                .unwrap();
            let err = String::from_utf8_lossy(&out.stderr);
            let want = format!(
                "REFUSED — §10.10, {flag} must be one line; it holds a line break or another \
                 control character."
            );
            assert_eq!(out.status.code(), Some(64), "{flag} {bad:?}: {err}");
            assert!(err.contains(&want), "{flag} {bad:?}: {err}");
            assert!(out.stdout.is_empty());
        }
    }
}
