# FIX_in_dash_stdin: `mt <verb> --in -` and `mt verify --transaction -` read stdin (§6j J1)

Small-fix track. Repo mnemonic-transaction, branch `fix/in-dash-stdin-1208` from main `27d2dfe`. Crate `mt-cli`
only (plus the spec copy, §3.3). No new flag, verb or exit code; no wire change.
Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08.

Sources that bind:
- Brian 2026-12-08 (coordinator `memory/in-dash-is-stdin-1208.md`): `-` is stdin for every input-file flag in
  every tool; a file literally named `-` is `./-`.
- mnemonic-engrave `design/SPEC_constellation_cli_uniformity.md` §6j **J1** at `54ec8838` (branch
  `design/me-stdio-6j-1208`). Deviation-table row 4 of coordinator `agent-reports/architect-stdio-contract-1208.md`
  §B ("mt, encode, decode, `--in -`, rc 32 'REFUSED — §1.1e, cannot read -'").
- Input: coordinator `agent-reports/recon-in-dash-stdin-1208.md` (mt rows, §2, FIX-mt).

Scope boundary: J1 only. J2 (`mt` `decode - -`, `--in - -`, and `--transaction -` with the strings on stdin, all
refused with J2's exit-64 text; deviation row 11) goes to the later `design/FIX_stdio_contract.md`, as do J3, J6
and J9. §2 D3/D4 say what those commands do meanwhile.

Spec copy: mt `CLAUDE.md` — "Design files are copies… Change the design there [mnemonic-engrave], then re-sync the
copies here". §3.3's three rows are applied by hand to mnemonic-engrave `design/SPEC_mt_v0_1.md` (the me FIX doc,
§3.4) and, in this change, the same three rows by hand to this repo's copy. Do not copy the file over: the copies
already differ (below).

Toolchain: `$HOME/.cargo/bin` first in PATH, the `rust-toolchain.toml` pin, `--locked`, `cargo nextest run`,
never `--release`.

**No STOP is open.**

## 1. The defect (measured at 27d2dfe)

`--in` is read with `std::fs::read`: `cli.rs:852` `read_encode_file` (encode) and the `read_file` closure of
`cli.rs:1856` `read_input_bytes_from` (decode, verify, inspect; repair through `repair.rs:292`).
`verify --transaction` is read at `cli.rs:2494`. So `--in -` exits 32, `mt <verb>: REFUSED — §1.1e, cannot read -`
(encode: `§8.2e`) then `The file could not be opened: No such file or directory (os error 2).` (R1-R5, R8), and
`--transaction -` exits 32, `mt verify: REFUSED — §1.1, cannot read -` (R6, R10). Standard input (no input named,
or the hidden positional `-`) already works on all five verbs.

## 2. The rule (decided here; every point is in a RED row)

D1. `--in -` (exactly `-`) is the standard-input channel. Right after each verb's `in_with_dash_guard` call
    (encode `cli.rs:926`, decode `:2296`, verify `:2469`, inspect `:2775`, repair `repair.rs:269`), `--in -` is
    rewritten to "no `--in`, `-` given". From there every rule is the `-` one: the read, the argv-material order
    (argument lines, then stdin's), the input mode warning (`validate::file_mode_warning(None)`, "the redirected
    input file"), the output-is-input guard (`input_endpoint` gives `Endpoint::Stdin`), and every text (R1-R5).
    Empty stdin: `mt decode: REFUSED — §1.1e, no strings found in the input` …, exit 2, as with no input named
    (R8). Any other value, `./-` included, is a path (R9).
D1a. `mt encode --in - <argument>` stays the §10.10 refusal (exit 64, before any read), with a third label
    in `argv_two_inputs_guard`: when `--in` was `-` (pass that fact in before D1's rewrite), head
    "`--in -` and argument N name two different inputs", body "`--in -` names standard input and argument N
    (L characters) is a transaction typed on the command line, …" (the rest unchanged), remedy "Drop argument
    N to read standard input, or drop `--in -` to read argument N." (W2). Following either half runs.
D2. `--in -` beside the hidden positional `-` stays the §10.10 refusal, unchanged (exit 64, before any read; R7).
    It runs before D1's rewrite. Its text ("`--in` names a file and `-` names standard input") is re-worded by
    J2's FIX, which gives this pair J2's text at the same exit 64.
D3. `mt verify --transaction -` reads the transaction from stdin (the same `read_to_end` of stdin as the strings'
    reader). A read failure is exit 32 (`Exit::IO`): headline `mt verify: REFUSED — §1.1, cannot read stdin`,
    body the OS error alone (`format!("{e}")`, as the file arm prints), no purge block (R12). It is read after
    the strings, as a file is today (R6).
D4. `--transaction -` while the strings also come from stdin (no `--in FILE`): the strings' read takes stdin and
    the transaction's read finds it empty (on a pipe or file; at a terminal the second read waits for a second Ctrl-D-ended input until J2), so verify refuses with today's empty-transaction text, exit 2: `mt
    verify: REFUSED — §8.2e, input is not a PSBT or a raw transaction (0 bytes)` (R10 = O10, which gives
    `--transaction /dev/null`). Nothing is compared, so no verdict comes from an empty read. J2 replaces this with
    the exit-64 refusal.
D5. Help: one sentence added to four doc comments (§3.2).

## 3. Changes

### 3.1 Code

- `crates/mt-cli/src/cli.rs` encode, decode, verify, inspect, and `crates/mt-cli/src/repair.rs` (its `req.input`):
  the D1 rewrite after `in_with_dash_guard`.
- `crates/mt-cli/src/cli.rs:883` `argv_two_inputs_guard` and its encode call (`cli.rs:926`): pass "`--in` was `-`" in before D1's
  rewrite and print the third label of D1a (W2).
- `crates/mt-cli/src/cli.rs:2493-2505` (`--transaction`): `path == "-"` reads stdin (D3).
- `crates/mt-cli/src/cli.rs:3348` `in_with_dash_guard`: unchanged (D2).

### 3.2 Help text (`--help`; W1 = " `-` reads stdin; a file named `-` is `./-`.")

| where | old (exact) | new |
|---|---|---|
| `cli.rs:97` (ReadArgs `--in`) and `cli.rs:337` (RepairArgs `--in`); two identical lines | `/// Read the strings from a file. Defaults to stdin.` | `/// Read the strings from a file. Defaults to stdin. `-` reads stdin; a file named `-` is `./-`.` |
| `cli.rs:168` (encode `--in`) | `/// Read the transaction from a file. Defaults to stdin.` | `/// Read the transaction from a file. Defaults to stdin. `-` reads stdin; a file named `-` is `./-`.` |
| `cli.rs:123` (`--transaction`) | `/// Compare against a transaction, by FULL txid. Takes a **PATH**.` | `/// Compare against a transaction, by FULL txid. Takes a **PATH**. `-` reads stdin; a file named `-` is `./-`.` |

`mt gui-schema` carries no help text (measured: 0 matches); no flag changes.

### 3.3 Spec delta (`design/SPEC_mt_v0_1.md`; made in mnemonic-engrave's copy first, then synced; each old matches once in both copies, measured)

- §(repair, the "**Input** is read exactly as `verify` reads it" paragraph): old "`--in <path>`, or `-`; split,
  stripped" -> new "`--in <path>`, `--in -` or `-`; split, stripped".
- the encode flag table: old "| `--in <path>` | a path; **stdin** when absent |" -> new "| `--in <path>` | a path,
  or `-` for stdin; **stdin** when absent |".
- §8.2f **Use.**: old "and mt reads exactly one input``. Lines read from `-` or `--in` never" -> new "and mt
  reads exactly one input`` (with `--in -`: `` `--in -` names standard input``, D1a). Lines read from `-` or
  `--in` never".
- the verify flag table: old "| `--transaction <psbt\|hex>` | on `verify` |" -> new "| `--transaction <psbt\|hex>` |
  on `verify`; a path, or `-` for stdin |".

The two copies differ today in two unrelated hunks (`diff` of me `origin/master` and mt `27d2dfe`: mt 3043-3044,
the anonymous-pipe and unlinked-FIFO rows, and mt 3089-3090, the pipe-mode sentence; mt holds the newer macOS
text). This fix touches neither (FOLLOWUPS `spec-mt-copy-drift`).

### 3.4 CHANGELOG (`CHANGELOG.md`, a new `## mt-cli [Unreleased]` heading above `## mt-cli [0.4.1]`, `### Fixed`)

"- **`--in -` and `--transaction -` read stdin** (§6j J1). `--in -` on encode, decode, verify, inspect and repair
is the standard input, as `-` is; `mt verify --transaction -` reads the transaction from stdin. Both used to open
a file named `-` and exit 32. A file named `-` is `./-`."

## 4. Holder-visible changes

| command | today | after |
|---|---|---|
| `mt {encode,decode,verify,inspect,repair} --in -` | exit 32, `REFUSED — §1.1e/§8.2e, cannot read -` | as `-` / no input named (D1) |
| `mt verify --in FILE --transaction -` | exit 32, `REFUSED — §1.1, cannot read -` | reads the transaction from stdin (D3) |
| `mt verify --transaction -` (strings on stdin) | exit 32 | exit 2, the 0-byte refusal (D4) |
| `mt verify --in FILE --transaction -`, stdin unreadable | exit 32, `REFUSED — §1.1, cannot read -` / `No such file or directory (os error 2)` | exit 32, `REFUSED — §1.1, cannot read stdin` / the OS error (D3, R12) |
| `mt encode --in - <transaction argument>` | exit 64, §10.10, the "`--in` names a file" text | exit 64, §10.10 with the `--in -` label; remedy "Drop argument N to read standard input, or drop `--in -` to read argument N." (D1a, R11) |
| `mt <verb> --in - -` | exit 64, §10.10 | unchanged (D2) |
| `--help` (four flags) | §3.2 old | §3.2 new |

## 5. RED rows

Run under `bash -c` in a fresh empty directory with the base binaries (`cargo build --locked --bins` at 27d2dfe)
first on PATH (runner: coordinator-side `/scratch/cache/fix-in-dash-1208/run-rows.sh`; rows: the committed
`design/FIX_in_dash_stdin.rows.tsv`, exact bytes). Each row starts `set -o pipefail;` and ends `| cat`, so
stdout is a pipe (mt refuses or warns on a 0644 stdout file) and the exit is mt's. decode and inspect run
`--offline` (no node; the output does not depend on chain state). Fixture: the six mt1 strings of
`design/vectors/mt1_v1_vectors.md:24-29` (txid `2dcf2b97…f630`) and the hex they decode to. An `O` row is today's
standard-input form; its R row equals it after the fix (stdout, stderr, exit).

| row | command | RED (today) | GREEN |
|---|---|---|---|
| R1 | `printf '%s\n' <6 strings> \| mt decode --offline --in -` | exit 32 | = O1 (exit 0, the hex) |
| R2 | `… \| mt verify --in -` | exit 32 | = O2 (`mt verify: OK — 6 chunks, set 0x2dcf2, transaction re-derives.`) |
| R3 | `… \| mt inspect --offline --in -` | exit 32 | = O3 |
| R4 | `… \| mt repair --in -` | exit 32 | = O4 (exit 0, the six strings) |
| R5 | `printf '%s\n' <hex> \| mt encode --in -` | exit 32 | = O5 (exit 0, the six strings) |
| R6 | `… > s.txt; chmod 600 s.txt; printf '%s\n' <hex> \| mt verify --in s.txt --transaction -` | exit 32 | = O6 (exit 0, `--transaction matches, on the full txid.`) |
| R7 | `… \| mt decode --offline --in - -` | exit 64, §10.10 | unchanged (pin, D2) |
| R8 | `mt decode --offline --in - < /dev/null` | exit 32 | = O8 (exit 2, `no strings found in the input`) |
| R9 | `… > ./-; chmod 600 ./-; mt decode --offline --in ./- \| head -c 64` | exit 0 (pin) | unchanged |
| R10 | `… \| mt verify --transaction -` | exit 32 | = O10 (exit 2, `REFUSED — §8.2e, input is not a PSBT or a raw transaction (0 bytes)`) |
| R11 | `H=<hex>; mt encode --in - "$H" < /dev/null 2>&1 >/dev/null \| tr "\n" " " \| tr -s " " \| /usr/bin/grep -c "or drop \`--in -\` to read argument 4"` | 0 (rc 64, the `--in` names a file text) | 1 (rc 64) |
| R12 | `… > s.txt; chmod 600 s.txt; mt verify --in s.txt --transaction - < / \| cat` | exit 32, `REFUSED — §1.1, cannot read -` / `No such file or directory (os error 2)` | exit 32, `mt verify: REFUSED — §1.1, cannot read stdin` / `Is a directory (os error 21)` |

RED rows run: 12 R rows plus 9 O rows (21), as printed, on 27d2dfe (R11 and R12 on the ef323e06 base code). Output in the appendix.

## 6. Tests

New file `crates/mt-cli/tests/in_dash_stdin.rs`, one test per row, named exactly: `in_dash_r1_decode_reads_stdin`,
`in_dash_r2_verify_reads_stdin`, `in_dash_r3_inspect_reads_stdin`, `in_dash_r4_repair_reads_stdin`,
`in_dash_r5_encode_reads_stdin`, `in_dash_r6_transaction_dash_reads_stdin`,
`in_dash_r7_in_dash_and_dash_still_refused`, `in_dash_r8_empty_stdin_text`, `in_dash_r9_dot_slash_dash_is_a_file`,
`in_dash_r10_transaction_dash_after_stdin_strings_refused`, `in_dash_r11_encode_in_dash_beside_argument_remedy`,
`in_dash_r12_transaction_dash_read_failure`. Each runs the R and O commands with stdout as a pipe.
Tests that change: none (`grep -rn '"--in", "-"' crates/mt-cli/tests`: 0 lines; the §10.10 rows in
`tests/refusals.toml` use `--in FILE -`, unchanged). refusals.toml gets no entry. Every new test whose body holds
the text `REFUSED — §` or calls `assert_refused(` (the R7, R8, R10, R11 and R12 tests, and any other new one) gets one entry in the `EXEMPT` dict of
`scripts/check-refusal-coverage.sh`, directly after the line `EXEMPT = {` (line 59):
`    "<test name>":` then `        "pins an existing refusal reached through `--in -` or `--transaction -` (FIX_in_dash_stdin); adds no guard",`
Then `./scripts/check-refusal-coverage.sh` exits 0.

## 7. Manual lockstep

`docs/manual/src/40-cli-reference/47-mt.md` belongs to the toolkit FIX doc (mnemonic-toolkit
`design/FIX_in_dash_stdin.md` §M-mt).

## 8. Records

WORDING_REVIEW (to log): W1 the shared help sentence. W2 the `--in -` arm of encode's §10.10 argv refusal (D1a). No other new wording (D3's `cannot read stdin` is the
strings' reader's existing headline).

FOLLOWUPS: none new.

SECRET none. mt1 strings and a signed transaction are bearer material: D1 gives `--in -` the stdin mode warning
(the bytes come from stdin, so the warning is about stdin's file), and nothing here prints the material anywhere
new.

## 9. Gate

The repo's full CI on the GREEN head (fmt, clippy, nextest `--locked`, docs and mutation jobs), plus the 12 rows
re-run on the GREEN binary.

## Appendix: RED run at 27d2dfe (verbatim runner output; each stream capped at 12 lines)

```
### R1
$ set -o pipefail; printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf | mt decode --offline --in - | cat
exit=32
--- stdout
--- stderr
mt decode: REFUSED — §1.1e, cannot read -

  The file could not be opened: No such file or directory (os error
  2).
### O1
$ set -o pipefail; printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf | mt decode --offline | cat
exit=0
--- stdout
020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000
--- stderr
mt1 SET   6 strings, 1..6 all present, all begin mt1p9h8jqq9
TX        2dcf2b973d52044b1e58c988a5a59d388073ff05598b0a1e93eeb04c72ebf630
OUT       2 output(s)   (addresses shown as MAINNET — no node to ask)
            bc1qc80qm4p46822m9ldragav0u3eqqvcn4th8q3sl   0.05000000 BTC
            bc1qw5gf0s5e6c65lwevt2z9ztwhprefqt67ng6mjz   49.94998590 BTC
FEE       UNKNOWN   (needs input values, which the transaction
          does not carry)
LOCKTIME  LOCKED TO BLOCK 96          current height unknown (no node)
INPUTS    1 input(s)
            1abaa37ac432ac86…   UNKNOWN
STATUS    UNKNOWN — --offline: no node was asked

### R2
$ set -o pipefail; printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf | mt verify --in - | cat
exit=32
--- stdout
--- stderr
mt verify: REFUSED — §1.1e, cannot read -

  The file could not be opened: No such file or directory (os error
  2).
### O2
$ set -o pipefail; printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf | mt verify | cat
exit=0
--- stdout
--- stderr
mt verify: OK — 6 chunks, set 0x2dcf2, transaction re-derives.
### R3
$ set -o pipefail; printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf | mt inspect --offline --in - | cat
exit=32
--- stdout
--- stderr
mt inspect: REFUSED — §1.1e, cannot read -

  The file could not be opened: No such file or directory (os error
  2).
### O3
$ set -o pipefail; printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf | mt inspect --offline | cat
exit=0
--- stdout
mt1 SET   6 strings, 1..6 all present, all begin mt1p9h8jqq9
TX        2dcf2b973d52044b1e58c988a5a59d388073ff05598b0a1e93eeb04c72ebf630
OUT       2 output(s)   (addresses shown as MAINNET — no node to ask)
            bc1qc80qm4p46822m9ldragav0u3eqqvcn4th8q3sl   0.05000000 BTC
            bc1qw5gf0s5e6c65lwevt2z9ztwhprefqt67ng6mjz   49.94998590 BTC
FEE       UNKNOWN   (needs input values, which the transaction
          does not carry)
LOCKTIME  LOCKED TO BLOCK 96          current height unknown (no node)
INPUTS    1 input(s)
            1abaa37ac432ac86…   UNKNOWN
STATUS    UNKNOWN — --offline: no node was asked
--- stderr

WARNING: --offline: no node was asked. mt read this transaction from the
         strings, but could confirm NOTHING about it against the chain:

           - do these inputs still exist, or were they spent?  UNKNOWN
           - was this transaction already broadcast?           UNKNOWN
           - has the locktime passed?                          UNKNOWN
             LOCKED TO BLOCK 96          current height unknown (no node)
           - what fee does it pay?                             UNKNOWN
             (the fee needs input values, which are not in the tx)

         Everything above this line was read from the engraving itself
### R4
$ set -o pipefail; printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf | mt repair --in - | cat
exit=32
--- stdout
--- stderr
mt repair: REFUSED — §1.1e, cannot read -

  The file could not be opened: No such file or directory (os error
  2).
note: `mt repair` is deprecated and will be removed in a later release; use `mnemonic repair --mt1`, which reads the same input and exits the same way.
### O4
$ set -o pipefail; printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf | mt repair | cat
exit=0
--- stdout
mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax
mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp
mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5
mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz
mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve
mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf
--- stderr
mt repair: no correction applied — 6 chunks, set 0x2dcf2, transaction re-derives its id.

WARNING: the strings just left this terminal — and they are BEARER, exactly like the plate.

  stdout is not a terminal, so the strings went somewhere that keeps
  them — a file, a pipe, or another program. mt did not choose that
  file's mode; `--out <FILE>` is the channel where it does. Wherever
  that is, anyone who reads it can broadcast this transaction: it is
  the engraving, in a form that copies itself.
  
  If it landed in a FILE, keep it with the damaged plates: it is the
  record of what mt corrected. Destroy it only once the plates are
### R5
$ set -o pipefail; printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 | mt encode --in - | cat
exit=32
--- stdout
--- stderr
mt encode: REFUSED — §8.2e, cannot read -

  The file could not be opened: No such file or directory (os error
  2).
### O5
$ set -o pipefail; printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 | mt encode | cat
exit=0
--- stdout
mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax
mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp
mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5
mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz
mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve
mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf
--- stderr
WARNING: nLockTime 96 is BELOW this build's reference height 963759.

  This transaction is not meaningfully time-locked -- its lock height
  passed before mt was built. Treat it as spendable now.

WARNING: this is a RAW TRANSACTION, not a PSBT.

  A raw transaction carries its inputs' OUTPOINTS but not their
  VALUES, so mt cannot compute the fee from it alone.
  
  THE FEE IS UNKNOWN. mt cannot tell you whether it is 0.0001 BTC or 9
  BTC. Supply the values with --input-value <index>:<amount>, or
### R6
$ set -o pipefail; printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > s.txt; chmod 600 s.txt; printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 | mt verify --in s.txt --transaction - | cat
exit=32
--- stdout
--- stderr
mt verify: REFUSED — §1.1, cannot read -

  No such file or directory (os error 2)
### O6
$ set -o pipefail; printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > s.txt; printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > t.hex; chmod 600 s.txt t.hex; mt verify --in s.txt --transaction t.hex | cat
exit=0
--- stdout
--- stderr
mt verify: OK — 6 chunks, set 0x2dcf2, transaction re-derives.
  --transaction matches, on the full txid.
### R7
$ set -o pipefail; printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf | mt decode --offline --in - - | cat
exit=64
--- stdout
--- stderr
mt decode: REFUSED — §10.10, --in and `-` name two different inputs

  `--in` names a file and `-` names standard input, and mt reads
  exactly one input. Picking either one silently could give you the
  answer for the input you did not mean, at exit 0.
  
  mt refuses rather than choosing for you.

  Drop `-` to read the file, or drop `--in` to read standard input.
### R8
$ set -o pipefail; mt decode --offline --in - < /dev/null | cat
exit=32
--- stdout
--- stderr
mt decode: REFUSED — §1.1e, cannot read -

  The file could not be opened: No such file or directory (os error
  2).
### O8
$ set -o pipefail; mt decode --offline < /dev/null | cat
exit=2
--- stdout
--- stderr
mt decode: REFUSED — §1.1e, no strings found in the input

  mt splits input on line breaks, and on each `mt1` prefix within a
  line. Nothing in this input looked like either.

  Check the file, or pipe the strings in with `mt decode < file`.
### O8b
$ set -o pipefail; : > e.txt; chmod 600 e.txt; mt decode --offline --in e.txt | cat
exit=2
--- stdout
--- stderr
mt decode: REFUSED — §1.1e, no strings found in the input

  mt splits input on line breaks, and on each `mt1` prefix within a
  line. Nothing in this input looked like either.

  Check the file, or pipe the strings in with `mt decode < file`.
### R9
$ set -o pipefail; printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > ./-; chmod 600 ./-; mt decode --offline --in ./- | head -c 64 | cat
exit=0
--- stdout
020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86--- stderr
mt1 SET   6 strings, 1..6 all present, all begin mt1p9h8jqq9
TX        2dcf2b973d52044b1e58c988a5a59d388073ff05598b0a1e93eeb04c72ebf630
OUT       2 output(s)   (addresses shown as MAINNET — no node to ask)
            bc1qc80qm4p46822m9ldragav0u3eqqvcn4th8q3sl   0.05000000 BTC
            bc1qw5gf0s5e6c65lwevt2z9ztwhprefqt67ng6mjz   49.94998590 BTC
FEE       UNKNOWN   (needs input values, which the transaction
          does not carry)
LOCKTIME  LOCKED TO BLOCK 96          current height unknown (no node)
INPUTS    1 input(s)
            1abaa37ac432ac86…   UNKNOWN
STATUS    UNKNOWN — --offline: no node was asked

### R10
$ set -o pipefail; printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf | mt verify --transaction - | cat
exit=32
--- stdout
--- stderr
mt verify: REFUSED — §1.1, cannot read -

  No such file or directory (os error 2)
### O10
$ set -o pipefail; printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf | mt verify --transaction /dev/null | cat
exit=2
--- stdout
--- stderr
mt verify: REFUSED — §8.2e, input is not a PSBT or a raw transaction (0 bytes)

  mt accepts a binary PSBT (magic `psbt\xff`), a base64 PSBT
  (beginning `cHNidP`), or a raw signed transaction as hex. This input
  begins and matches none of them.

  Check the file is the one you meant, and pass it with --in.
### R11
$ H=020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000; mt encode --in - "$H" < /dev/null 2>&1 >/dev/null | tr "\n" " " | tr -s " " | /usr/bin/grep -c 'or drop `--in -` to read argument 4'
exit=1
--- stdout
0
--- stderr
### R12
$ set -o pipefail; printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > s.txt; chmod 600 s.txt; mt verify --in s.txt --transaction - < / | cat
exit=32
--- stdout
--- stderr
mt verify: REFUSED — §1.1, cannot read -

  No such file or directory (os error 2)
```
