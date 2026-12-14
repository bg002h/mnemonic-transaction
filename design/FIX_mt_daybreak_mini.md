# FIX: rustix 1.1.6 and the pty rows pinned to bash (Daybreak rust-miniscript, mt-M)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-13. Track: small fix (this document, one Opus FIX review round, then
one mt build PR and its classed whole-diff review). Class: **B** (§8). Base: mnemonic-transaction origin/main
`16c01b5a`. Every cite is `file:line@16c01b5a`.

Source that binds: the coordinator's grading `agent-reports/grade-daybreak-miniscript-1213.md` (coordinator repo), "PR
plan" row **mt-M**: "G-2 (mt), G-1 (mt) | small-fix (lock + test fixture) | B (Cargo.lock) | now; mt is not in the ms
plan". G-2: "ms and mt carry rustix 1.1.4 and are missing from Astra's patch set and the triage. Dev-only in both. Fix
measured" (`cargo update -p rustix@1.1.4 --precise 1.1.6` changes only rustix, 2 lock lines; `cargo check --locked
--workspace --all-targets` rc 0; mt has no vendor dir). G-1: "the same two lines in each fixture (... mt
`crates/mt-cli/tests/stdio_contract.rs` after :57 ...) and the runner line in each run-rows.sh". No Astra patch exists
for mt (mt is not in Astra's set); the grader's scratch fixture diff is
`/scratch/cache/grade-daybreak-mini-logs/grade-daybreak-mini-mt-fix.diff`.

## 1. Why

**G-2 (Minor, the mt part).** `Cargo.lock` resolves rustix 1.1.4. RUSTSEC-2026-0486 (`informational = "unsound"`)
covers `rustix::fs::{get,lget,fget,list,llist,flist}xattr` in `>= 1.0.0, < 1.1.6`; patched `>= 1.1.6`. In mt, rustix is
dev-only (tempfile, a dev-dependency of mt-cli) and no mt source calls xattr or rustix (grade working notes 18, 25).
Lock hygiene: move to 1.1.6.

**G-1 (Important, the mt part).** `run_cmd()` in `crates/mt-cli/tests/stdio_contract.rs:46-68` runs each row with `bash
-c` and PATH set to the build's binary dir first. The pty rows (R20-R24, R24b-R24d, R26-R29) run `script -qfec '<mt
...>' /dev/null`. util-linux `script` runs its command through `$SHELL -c`, and the fixture passes the caller's `SHELL`
and `BASH_ENV` through. A fish login shell's config moves `~/.cargo/bin` to the front of PATH, and a `BASH_ENV` file runs
before every `bash -c`, so either makes the row run the **installed** `mt`. The row then fails when the installed
binary differs and **passes falsely** when it agrees: the grade's own false-PASS demonstration is in mt (R28, §5.2).
`design/FIX_stdio_contract.run-rows.sh:15` has the same defect.

## 2. Behaviour

**No behaviour change.** The mt binary is unchanged: rustix is dev-only, and the other hunks are a test fixture and a
design-time runner. No printed text, flag, exit code, file or JSON changes. Nothing holder-visible.

## 3. Spec delta

None. No TRACE row changes (`design/FIX_stdio_contract.rows.tsv` is unchanged; only the harness changes).

## 4. Lockstep

None: no `mt` flag or printed text changes, so no toolkit manual edit.

## 5. Rows

Run every row with the standard cargo environment (`coordinator/briefs/cargo-env-standard-1124.md`), from the mt
worktree. RED = base `16c01b5a`; GREEN = the hunks of §9. Preconditions of the shell rows: `/usr/bin/fish` whose config
puts `~/.cargo/bin` first (Brian's host: `~/.config/fish/config.fish:214-216`); an installed `~/.cargo/bin/mt` (0.4.0
at the run) that passes R28; util-linux `script`. `<bash-env>` is a one-line file holding
`PATH="$HOME/.cargo/bin:$PATH"`.

### 5.1 MT-FISH: the suite under a fish login shell

    SHELL=/usr/bin/fish cargo nextest run --locked -p mt-cli --test stdio_contract --no-fail-fast

- RED: rc 100, "64 tests run: 58 passed, 6 failed": `stdio_r20_tty_hint_spec_row`, `stdio_r21_tty_hint_decode`,
  `stdio_r22_tty_hint_verify_in_dash`, `stdio_r23_tty_hint_inspect`, `stdio_r24_tty_hint_transaction_dash`,
  `stdio_r27_dash_dash_refused_before_hint` (count depends on the installed binary).
- GREEN: rc 0, "64 tests run: 64 passed". With `SHELL=/usr/bin/zsh`, and with `SHELL=/usr/bin/zsh
  BASH_ENV=<bash-env>`: 64/64 on GREEN.

### 5.2 MT-PLANT: the false PASS, with a planted fault (the grade's plant)

Plant (scratch, never committed): `crates/mt-cli/src/blocks.rs:47`, change `"mt encode: reading a transaction from
stdin.\n"` to `"mt encode: PLANTED reading a transaction from stdin.\n"`. R28 greps `^mt encode: reading a transaction
from stdin\.`, so the built mt fails it. Command, three ways:

    SHELL=/usr/bin/zsh  cargo nextest run --locked -p mt-cli --test stdio_contract --no-fail-fast -E 'test(stdio_r28_)'
    SHELL=/usr/bin/fish cargo nextest run --locked -p mt-cli --test stdio_contract --no-fail-fast -E 'test(stdio_r28_)'
    SHELL=/usr/bin/zsh BASH_ENV=<bash-env> cargo nextest run --locked -p mt-cli --test stdio_contract --no-fail-fast -E 'test(stdio_r28_)'

- RED (base + plant): zsh rc 100 "0 passed, 1 failed" (correct); fish rc 0 "1 passed" (**false PASS**); zsh +
  BASH_ENV rc 0 "1 passed" (**false PASS**).
- GREEN (hunks + plant): all three rc 100 "0 passed, 1 failed".
- Each line is needed: hunks with `.env_remove("BASH_ENV")` removed, + plant, the BASH_ENV way: rc 0 "1 passed".

A fourth way, an exported bash function named like the binary (printed with `env`: a quoted `'BASH_FUNC_...'` word is
not an assignment without it):

    env SHELL=/usr/bin/zsh 'BASH_FUNC_mt%%=() { $HOME/.cargo/bin/mt "$@"; }' cargo nextest run --locked -p mt-cli --test stdio_contract --no-fail-fast -E 'test(stdio_r28_)'

- RED (the other hunks of §9 + plant, without the loop of §9 step 2): rc 0 "1 test run: 1 passed" (**false PASS**).
- GREEN (hunks + loop + plant): rc 100 "1 test run: 0 passed, 1 failed".
- Remove the plant after the row.

### 5.3 MT-RUNNER: which mt a pty row of the runner runs

Rows file (one line, a tab after `W1`): `W1	script -qfec "command -v mt" /dev/null | tr -d "\r"`. Build first
(`cargo build --locked -p mt-cli`), then (run from the worktree root; the runner
resolves BIN_DIR after `cd` into the row dir, so it must be absolute):

    SHELL=/usr/bin/fish bash design/FIX_stdio_contract.run-rows.sh <rows> "${CARGO_TARGET_DIR:-$PWD/target}/debug" <out>
    SHELL=/usr/bin/zsh BASH_ENV=<bash-env> bash design/FIX_stdio_contract.run-rows.sh <rows> "${CARGO_TARGET_DIR:-$PWD/target}/debug" <out>

- RED: the `--- stdout` line of `<out>` is `/home/bcg/.cargo/bin/mt` in both. GREEN: `<worktree>/target/debug/mt`.

### 5.4 MT-RUSTIX: the resolved rustix

    cargo tree --locked --offline --workspace --target all -e all -i rustix --depth 0 2>/dev/null

- RED: `rustix v1.1.4`. GREEN: `rustix v1.1.6`.

### 5.5 Runs on the scratch change (2026-12-13, this author)

All rows above as stated. The lock change: `cargo update -p rustix@1.1.4 --precise 1.1.6` printed `Updating rustix
v1.1.4 -> v1.1.6`; `git diff --stat Cargo.lock` "1 file changed, 2 insertions(+), 2 deletions(-)" (the version and
checksum lines). Also: `cargo fmt --check` rc 0; `cargo nextest run --locked --workspace --no-fail-fast` under
`TMPDIR=/scratch/cache/tmp/author-fix-daybreak-mini`: "837 tests run: 822 passed, 15 failed" (10
`bh1119_mt_output_writes` tests, 4 `exit_codes` tests and `encode` `out_names_the_file_it_wrote_and_the_mode_it_made_it`: a long TMPDIR makes the temp path a dense value that mt names
by position, open FOLLOWUPS `mt-bh1119-long-tmpdir` and `mt-test-tmpdir-dense-path`, not this change); re-run once
with TMPDIR unset: rc 0, "837 tests run: 837 passed". Logs: `/scratch/cache/author-fix-daybreak-mini/mt-*.txt`
(coordinator host).

## 6. The tests that change

- `crates/mt-cli/tests/stdio_contract.rs` `run_cmd()` (:46-68): the fixture the row tests call (the file holds 64
  tests). No assertion changes; no test is added or removed. The pty-row tests it now pins:
  `stdio_r20_tty_hint_spec_row`, `stdio_r21_tty_hint_decode`, `stdio_r22_tty_hint_verify_in_dash`,
  `stdio_r23_tty_hint_inspect`, `stdio_r24_tty_hint_transaction_dash`, `stdio_r24b_tty_no_strings_hint_with_in_file`,
  `stdio_r24c_tty_no_stdin_hint_decode_with_in_file`, `stdio_r24d_tty_no_strings_hint_with_argv_strings`,
  `stdio_r26_typed_mt1_is_shown`, `stdio_r27_dash_dash_refused_before_hint`, `stdio_r28_encode_welcome_kept`,
  `stdio_r29_repair_no_hint`. The fixture also drops every `BASH_FUNC_*` variable from the environment: the new `for`
  loop over `std::env::vars_os()` (§9 step 2), covered by the fourth row of §5.2.

## 7. Build gate (the builder's PR)

`coordinator/scripts/build-gate.sh <worktree> origin/main` with the `[mnemonic-transaction]` section of
`build-gate.conf` (`receipt = full`: fmt, clippy `-D warnings`, nextest, build, shells, refusal-coverage,
refusal-mutation, journeys), or a `gate-receipt.sh check` exit 0 on the exact head. No `--rows` (no test function is
added). TMPDIR: the gate's nextest fails the 15 tests of §5.5 under a long TMPDIR on the base too; follow the cargo
environment standard item 9 (re-run once with TMPDIR unset, report both). The gate runs under the agent's zsh and
does not prove the shell rows: run §5.1-§5.3 as well and paste them in the PR. Not covered by this document's runs:
clippy, build, shells, refusal-coverage, refusal-mutation, journeys, mutation.

## 8. Review class

`review-class.sh <worktree> origin/main` on the scratch commit (then reset): **B** (`Cargo.lock`), **D**
(`crates/mt-cli/tests/stdio_contract.rs`, `design/FIX_stdio_contract.run-rows.sh`). REVIEW line: "s1 Opus design/threat
slice with executed probes; s2 Sonnet tests-can-fail against mutation-gate survivors". This matches the grade's floor
(B). The s1 probes: §5.2 (the false PASS before, the FAIL after) and §5.4; the lock diff is the two rustix lines only.

## 9. Build order and the hunks of this PR

mt-M is independent of md-M, mk-M and every in-flight ms-plan PR (mt is not in the ms plan). One build PR, three
commits in this order:

1. Lock: `cargo update -p rustix@1.1.4 --precise 1.1.6` (this edits `Cargo.lock`, so not `--locked`); check that `git
   diff Cargo.lock` is the version and checksum lines of rustix only; commit.
2. Fixture: in `crates/mt-cli/tests/stdio_contract.rs`, after `.env("PATH", path)` (:57) and before
   `.env_remove("DISPLAY")`, insert four lines: the comment `// util-linux script runs the inner command with $SHELL.
   A user's` / `// login shell can reset PATH and select an installed mt instead.` (two comment lines, Astra's mk
   comment with the binary name changed; DECIDED: one wording across md, mk, mt), then `.env("SHELL", "/bin/bash")`
   and `.env_remove("BASH_ENV")` (the grader's diff, plus the comment). Also replace the line `let o =
   Command::new("bash")` with:

       let mut bash = Command::new("bash");
       // An exported bash function (BASH_FUNC_mt%%) would shadow the build too.
       for (k, _) in std::env::vars_os() {
           if k.to_string_lossy().starts_with("BASH_FUNC_") {
               bash.env_remove(k);
           }
       }
       let o = bash

   (the rest of the builder chain, `.arg("-c")` onward, is unchanged).
3. Runner: `design/FIX_stdio_contract.run-rows.sh:15`, replace `env -u DISPLAY -u WAYLAND_DISPLAY bash -c "$cmd"` with
   `env -u DISPLAY -u WAYLAND_DISPLAY -u BASH_ENV SHELL=/bin/bash bash -c "$cmd"` (the grade's fix text; the
   `PATH="$bindir:$PATH"` prefix stays; the header comment is unchanged). Also, right after the line
   `rows=$1 bindir=$2 out=$3` (:9), add the line
   `unset -f $(compgen -A function)  # an exported function named like the binary would shadow it`.

Commit messages are the builder's, with the Model-Id trailers. No CHANGELOG entry: nothing a holder sees changes. No
`Cargo.toml` change, no vendor dir.

## 10. Proposed WORDING_REVIEW rows

None (no holder-visible text; the new comment is a code comment).

## 11. Proposed FOLLOWUPS lines (listed, not committed; direct-pushed after merge)

None from mt-M. The long-TMPDIR failures are already open (`mt-bh1119-long-tmpdir`, `mt-test-tmpdir-dense-path`).

## 12. Closing rows

None closes on mt-M alone. mt-M is one of the nine merges that close `rustsec-2026-0486-rustix-xattr` (tk
`design/FOLLOWUPS.md`, filed by the coordinator from the grade). G-1 and G-2 have no FOLLOWUPS id of their own.
