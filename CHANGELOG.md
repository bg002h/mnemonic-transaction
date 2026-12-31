# Changelog

All notable changes to `mt-cli` and `mt-codec` are documented in this file.
Each release entry is prefixed with the crate name (`## mt-cli [0.2.0]`,
`## mt-codec [0.2.0]`).

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project follows [SemVer](https://semver.org/spec/v2.0.0.html) with the
pre-1.0 convention that the second component (`0.X`) is the breaking-change
axis.

Releases 0.1.0 and 0.1.1 are described by their tags (`mt-cli-v0.1.0`,
`mt-cli-v0.1.1`); this file starts at 0.2.0.

## mt-cli [0.7.0] — 2026-12-31

**What changes for you**

- **The number of an mt1 set is taken from the wtxid, so it covers the signatures.** Strings of earlier releases are not read, unless their transaction has no witness data.
- **Use me 0.19.0 and mnemonic-toolkit 0.118.0, or newer, with these strings.**
- **`mt encode` makes no strings where nobody checked the signatures.** On a machine without a Bitcoin Core node, give `--offline`.

`mt-codec` is now 0.6.0 (below).

### Added

- **`encode` and `verify` let Bitcoin Core check the signatures**, when a node is reachable: `signatures checked: Bitcoin Core accepts every one of them.` A signature that Core does not accept is refused (exit 1). Without a node, or where the node does not have the coins, both say `signatures not checked` and why; `verify` keeps its exit code. Bitcoin Core before 22.0 is not asked.
- **`encode` makes no strings where nobody checked the signatures** (exit 8; 40 where a named `--bitcoin-cli` fails). `--offline` makes them all the same: for a machine without a node. A script that calls `mt encode` without a node now has to give `--offline`.
- **`encode --parent <PATH>`** names the transaction that made a coin which the payment spends, as a file with its raw hex, signed or not. It can be given more than once. Its bytes hash to the id that the input names, so they prove the coin without a node. A payment that spends a pay-to-anchor output of a parent that has not been sent can be encoded so, and Bitcoin Core can check the signatures of a payment whose parent it does not know yet. A file that no input spends is refused (exit 2). `mt` refuses a payment that can never be sent: its parent spends one of its own coins (exit 2), or the node shows that the coin is spent or that the parent was replaced (exit 1; without a transaction index it cannot always tell). It warns when the parent is perhaps not signed, and when it cannot tell whether the coin is there.
- `encode` refuses a payment of more than its coins hold also where a coin is still waiting for a block. An amount that is typed or that a PSBT names and that differs from such a coin's is refused too.
- `verify` takes `--bitcoin-cli` and `--offline`.
- **`SIGNED COPY <8 hex>`, a check number of the whole signed transaction**: the first 8 characters of its wtxid. Its first five characters are the set number of the strings. `encode` prints the number in its report and as a line of the suggested legend; `verify`, `decode` and `inspect` print it, `repair` prints it of a set with no string missing, and `--json` has it as `signed_copy`. A plate can be compared without the file; `repair` says to do so.
- `design/FORMAT_mt1_v1.md`: the whole mt1 format on one page, enough to read a plate without any program of this project.
- `decode` (also with `--quiet` and `--json`) and `inspect` warn of an input without a signature, half signed, or signed with a hash type other than ALL, as `verify` and `repair` do. A confirmed transaction gets no such warning.
- Every verb warns of a script that fails with the signatures the input holds: a tapscript `multi_a` or an `and` of two keys with one missing, and any other known script ("input 0 is not fully signed, or its signatures do not fit: its script fails with the 1 signature it holds."). `encode` refuses such a transaction (exit 2) unless Bitcoin Core accepts it; every other verb warns. The same holds of a script that asks for a later lock than the transaction has, which no waiting mends. Where the count of a multisig is known, it is named and refused as before.
- Warnings, with `--quiet` and in `--json` too: a transaction that is already in a block, can never be sent, or waits for its parent; coins in an OP_RETURN; in the reading verbs and `repair` more than 21 million BTC, and an input that stands twice.
- `decode`, `verify` and `inspect` warn of an `--in` or `--transaction` file that others can read, as `encode` does.
- The scripts of a transaction are read under Bitcoin Core's limits, and under one of `mt`'s own: a transaction whose scripts take too many steps is not refused, and `mt` says `mt cannot judge the script of input <n>.`
- `input <n>: the script this was checked against is the PSBT's claim; mt did not see the coin.`
- The warning of a coin that is in no block yet says to check that the node is on the transaction's network.
- The refusal of a txid with `0x` in front says to leave the `0x` out for `bitcoin-cli`.
- After 3 seconds without an answer, `mt` says that it waits for `bitcoin-cli`.
- `encode` says that a plate is good only while its coins stay unspent, names them, and says how to keep them and how to look later. `verify` says that this was not checked.
- **`encode` warns of a HIGH fee**: more than 5 percent of the coins (from 10 sat/vB on), or more than 10,000 sat/vB, which Bitcoin Core does not send unless it is told to. A warning, never a refusal; above 25,000 sat/vB `encode` refuses as before.
- `encode` warns of a transaction of more than 100,000 vB (400,000 weight units), which Bitcoin Core does not pass on.
- `encode` warns of an `nLockTime` that does not work, because every input has the sequence number 0xffffffff. The report and the legend said so already; `--quiet` prints no report.
- Library: `mt_cli::repair::set_argv_warned()`, with which a program that has printed the history steps itself has a later refusal from `repair::run` leave them out.
- Library: a command that a refusal from `repair::run` prints to be followed names the calling program, not `mt repair`.
- `--json` has `network`: the chain the node named, or `null`; with `null`, the warnings say that the addresses are shown as MAINNET.
- The download has the MIT and Unlicense texts, and the README says that this software is not version 1 yet.

### Changed

- **The legend says what a relative lock counts from**, with each lock: `RELATIVE LOCK 144 BLOCKS ON INPUT 0`, `AFTER ITS COIN CONFIRMS`. Equal locks of several inputs are said once, and no line of a relative lock is wider than 35 characters. `locktime.legend` of `--json` changes with it.
- `verify` asks to read the string again before cutting anything where BCH had no margin left.
- **The line for a plate of strings reads `FORMAT: mt1 - github.com/bg002h/mnemonic-transaction`** in place of `FORMAT: mt1 codex32`. No codex32 program reads mt1.
- `design/FORMAT_mt1_v1.md` says what every later version keeps: the prefix, the place of the version, and the checksum.
- Two signings of one payment have two set numbers and two prefixes, so mixed plates are refused by every verb.
- `verify --transaction` with a half-signed file says that the file is not signed (exit 2), and that this is nothing against the strings. Its last line on success is `--transaction matches`.
- Without a node, the advice to use a block explorer says what "not found" means and lists the coins to look up.
- The `FEE` row of the report gives the rate and the size too: `FEE       0.00100000 BTC   (565.0 sat/vB over 177 vB)`. A PSBT that is not finalized, or a transaction with an empty input, gets no rate, since it grows when it is signed.
- The refusal of an input that is no transaction says whether it is text or binary data, and how long it is. It shows none of it, since it could be a secret.
- **`decode` and `inspect` exit with 1 when the node proves an input spent** (`STATUS DEAD`), as `encode` does. The report and the hex are printed as before.
- `DEAD` says that another transaction spent the input; with a legacy input, that it may be this payment under another txid.
- The advice to destroy a file says what `shred` does not reach, and names no command for macOS and Windows, which have none.
- `mt --help` says which of the reasons for exit code 8 `mt` has.
- What `mt` prints about a transaction typed on the command line: how to take the command out of the shell's history by hand. The old steps left a copy behind on some systems. On macOS the new ones also reach the main history file and the copies that Terminal keeps for each window.

### Fixed

- **A bare multisig with a part of its signatures is refused** (exit 2) where an empty item or the script the input spends shows it; where nothing shows it, `mt` says that it cannot see how many signatures are needed.
- **A pay-to-anchor input is not taken as unsigned.** It needs no signature. A PSBT or a node names it; a raw transaction without either is refused with that way on.
- With a node, a signature is judged by the script the node names, not first by what the PSBT claims: a false `witness_utxo` no longer refuses a finished spend. A script that the coin's txid proves (`non_witness_utxo`) goes before the node's.
- `inspect` and `decode` of a transaction with very many unsigned inputs answer in seconds: 100,000 inputs took more than a minute and a half.
- A witness of one ECDSA signature without its public key is named as that.
- Printed commands that did not run as printed: every `finalizepsbt` now reads the PSBT from standard input, so it does not enter the shell history and a long one is taken; an unsigned raw transaction is signed with `signrawtransactionwithwallet`; `umask 077` goes with a NEW file and comes before the scanned bytes are written.
- **A string with `mtl` in its data reads when that `l` was typed as `1`.** `mt` took the `mt1` for the start of another string and cut the string in two.
- `encode` at a terminal says how long a line a terminal hands over.
- `encode > file` that is refused no longer says that the strings left.
- `inspect` reads a numbered list of strings. A UTF-8 byte order mark is read; UTF-16 is refused by name, with the command that converts it.
- `--out` claims mode 0600 only where `mt` sets it.
- Where the history steps are already printed and writing `--out` then fails, they are not printed a second time.
- A `--transaction` file or an `--in` input of raw hex that does not parse (a txid, or hex cut short) is refused as that, not as a fault of the strings or plates.
- Where `verify` cannot read the `--transaction` file, its advice names `--transaction`, not `--in`.
- A version 2 PSBT is told to be exported as version 0.
- The advice to fetch a transaction with `getrawtransaction` says what a confirmed one needs: a node with `-txindex`, or the block hash.
- On a chain other than mainnet, no lock time is compared with a mainnet height; without a node the warning begins "If this is a mainnet transaction,".
- `PENDING` says that the node knows no confirmed parent, not that the parent is unconfirmed.
- After a repeated string, `repair` says to re-cut the plate `mt` left out, not the "discarded" one.
- The refusal of standard output that is also the input says what `>` and `>>` each do.

## mt-codec [0.6.0] — 2026-12-31

### Changed

- **The set number is taken from the wtxid, not the txid**, so it covers the signatures. Strings made by an earlier release are refused as a set that does not re-derive its id, unless the transaction has no witness data. `pipeline::content_id_from_txid_display` is now `content_id_from_wtxid_display`, `encode` takes the wtxid, and `Error::InvalidTxid` is `Error::InvalidWtxid`. The version character stays `p`.

## mt-cli [0.6.0] — 2026-12-24

`mt-codec` is unchanged and stays at 0.5.0.

### Added

- The legend and reports show RELATIVE LOCK for active input delays. JSON includes `locktime.relative`.

### Changed

- Given both `--to` and `--to-label`, the legend prints a second `TO LABEL` line. An empty value counts as not supplied.
- `--from`, `--to` and `--to-label` holding a line break or another control character are refused (exit 64).
- A multisig input with fewer signatures than its script needs is refused (exit 2), also by `mt verify --transaction` when the file holds the same bytes as the strings.
- A set refused for mixed or inconsistent chunks also names the strings that did not read.
- The high-fee refusal and the raw-hex fee warning say what a node or the typed input values already settled.
- A repeated `-`, `--elide-prefix` on an unread version, a corrected character (now shown in uppercase) and an unreadable plate are reworded.
- A lone 64/65-byte witness element with an undefined opcode inside a branch also warns `may NOT be signed`.
- With a node, the signature checks read the script of the coin, not the one a PSBT's `witness_utxo` claims; the first check uses the script the PSBT claims, before a node is asked.
- The `--out` write failure, the same-file refusals and the file-mode warning name `the --in file` / `the --out file`, never the path.
- The sighash refusal says what the flag it saw leaves bound.
- The ms1 refusal covers shares grouped by any mark, quoted or labelled. A note naming ms1 beside an mt1 set, and a complete wrapped base64 PSBT, remain accepted.
- Group sizes must be positive. Active separators reject terminal controls except tab. Unused separators are ignored.
- The no-node texts no longer promise that a node answers for a relative lock. A report whose only lock is relative shows the current height again.
- The report's RELATIVE LOCK row is shorter: `after its coin confirms`.
- The report says that a lock in SECONDS is measured by the median time of past blocks.
- With a node, a report that shows a relative lock says `mt did not check the relative lock`.
- `mt repair` judges `--group-size` and `--separator` before it refuses a second reader of stdin, as `encode` does.
- On a repeated option, the purge advice prints before the `For more information` line.

### Fixed

- **`mt encode` now refuses an unsigned segwit v0 spend it took as signed.**
  A P2WSH witness of one element, the script alone, of 64 or 65 bytes was read
  as a taproot signature. Where the PSBT names the spent output, `mt` now reads
  a segwit v0 or legacy spend as one, and says the input carries no signature.
  Raw transaction hex names no spent output. A node that still holds the coin
  names it, and `mt` then refuses too. A scriptSig (P2SH-wrapped segwit) rules
  taproot out without one. Otherwise `mt` cannot tell: it warns
  `input <n> may NOT be signed` and writes the strings; encode the finalized
  PSBT instead. A real taproot key-path spend gets this warning about 1 time
  in 60.
- **The bearer warning claims less:** `mt` checked that every input carries
  something shaped like a signature, not that it carries a signature.
- **`--out` no longer writes into a FIFO or device that another user could
  read from** (mnemonic-io-lib 0.1.7). Make a new FIFO with `mkfifo -m 600`.

## mt-cli [0.5.0] — 2026-12-23

Both crates are at 0.5.0, tagged `mt-cli-v0.5.0`.

**`mt1` strings written by earlier releases are still read.** The `mt1` version
is still 1, and a plate cut with an earlier release does not need to be cut
again. What is new is the version rule: a string whose checksum holds and whose
version is not 1, higher or lower, is refused as
`mt1 version <N> is not one this release reads (it reads 1)`, exit 2.

### Added

- **`mt encode` warns about more before you engrave**, and refuses none of
  these: an output that Bitcoin Core's default relay policy treats as dust
  (`possible dust at output N`); from a PSBT, an output that pays to the same
  script as one of the inputs, so the money may go back where it came from; and
  an input whose parent the node cannot find without a synced transaction index
  (`input status UNKNOWN`).

### Changed

- **A string of a version this release does not read is named** by every reading command, where it was reported as more than 4 characters of damage. `mt repair`, when it corrected such a string, names each corrected string by its place in the input, prints the corrected strings and one line `mt repair: corrected, but ...`, exit 22. A complete set among the strings it does read is still checked, and refused with nothing printed when it does not fit.
- **The low-fee warning** also prints the fee and the size, says to check any
  input value marked CLAIMED, and says that the signers can rebuild a
  transaction that has not been broadcast.
- **A fee computed from values that are only partly verified** reads
  `CLAIMED — at least one input value unverified`, where it said that no input
  value was verified.
- **The check printed after `mt encode --qr`** also shows how to compare every
  byte of the scanned plate with the file you engraved from:
  `mt encode --offline < scanned.hex | mt verify --transaction tx.psbt`.
  `scanned.hex` is the scan written as hex. The symbol holds the raw
  transaction bytes, so if your reader saves those bytes, convert them first:
  `xxd -p scanned.bin > scanned.hex`. `mt` refuses the unconverted bytes,
  and that refusal says nothing against the plate.
- **When a node was asked about a raw transaction** and the fee is still
  unknown, the advice is to encode the signed PSBT, not to find a node.

### Fixed

- **`mt verify --transaction` compares every byte**, not only the txid, which does not cover the witness. The same transaction with another witness was reported as matching; it is refused, exit 1, and the inputs where it differs are named. A file with an unsigned input is refused as `the supplied transaction has no signature for input N`, exit 2.
- **stdin, `--out` and file names follow the constellation script contract** (§6j J2, J3, J6, J8, J9). Two stdin
readers in one command (`mt decode - -`, `mt decode --in - -`, `mt verify --transaction -` with the strings on stdin)
are refused, exit 64, with `… both read stdin, and stdin can be read once`, where clap refused the second `-` or the
transaction read found stdin empty (exit 2). `decode`, `verify` and `inspect` at a terminal first print one line
naming what they read, for example `mt: reading the mt1 strings, one per line, from stdin — end with Ctrl-D. (Or give
it with --in FILE.)`; what is typed stays visible. `mt encode --out -` and `mt repair --out -` are stdout (they wrote
a file named `-`). Replacing an existing `--out` file prints `mt: replaced <FILE>` on stderr. A file that cannot be
read is named `the --in file` or `the --transaction file`, never by its path. `mt encode --out F < F` now replaces `F`
(stdin is never the same file as `--out`); `mt repair` still refuses it.
- **`--in -` and `--transaction -` read stdin** (§6j J1). `--in -` on encode, decode, verify, inspect and repair
is the standard input, as `-` is; `mt verify --transaction -` reads the transaction from stdin. Both used to open
a file named `-` and exit 32. A file named `-` is `./-`.
- **A transaction that has just confirmed is not reported as spent elsewhere.**
  Before `mt` calls an input spent, or a transaction dead, it asks the node
  again whether this transaction has itself confirmed. `mt encode` uses the
  same node answers for its decision and for the report it prints.
- **`--out` naming a standard stream** (`/dev/stdout`, `/dev/fd/N`) that is
  redirected onto an input file is refused on macOS too.
- **A string with a whole unused symbol at the end is refused.** No release of
  `mt` wrote such a string, so no plate is affected.
- **Plates typed with the prefix left off.** When no full plate reads and a typo
  in a typed prefix stops one such line from reading, it is tried once with the
  prefix the other such lines agree on. The wrong-length report counts the
  characters on the plate, not after the prefix is put back, and the
  correction report says when a repair count includes a restored prefix.
- **A `verify --transaction` file or stdin that holds an `ms1` string** is
  refused without showing any of it.
- **A repeated option with a long value** now also prints the advice for
  purging your shell history.

## mt-codec [0.5.0] — 2026-12-23

### Changed (public API)

- **One version rule** (`SPEC_versioning_v0_1`): the version is judged after the checksum and before the header, for every string given, before the set is put together. `Error::UnknownVersion` reads `mt1 version <N> is not one this release reads (it reads 1)`.
- New `pipeline::check_string` and `pipeline::CheckedString`: alphabet and checksum only, for a string of any version.
- **`Error::InvalidTxid` and `Error::InvalidSymbol` are new variants** of the
  public `Error` enum, which is not `#[non_exhaustive]`; an exhaustive `match`
  on it no longer compiles. `content_id_from_txid_display` takes exactly 64
  hexadecimal characters, and `encode_5bit_to_string` returns an error, where it
  panicked, for a symbol above 31.
- **The decoder refuses a string whose payload has a whole unused symbol.**

## mt-cli [0.4.1] — 2026-12-04

Both crates are at 0.4.1 (`mt-cli-v0.4.1`); the tag is cut after this merges.
`mt-codec` has no change since 0.4.0 and moves with `mt-cli` to keep the two
versions in lockstep.

### Fixed
- **`mt ... | other` is no longer refused on macOS** as a world-readable
  output. `mnemonic-io-lib` 0.1.3 -> 0.1.5 exempts an unnamed FIFO
  (`st_nlink` 0) from the stdout mode guard: the anonymous pipe behind `|` is
  0600 on Linux, which already passed, and 0660 on macOS, which was refused.
  The writer also rejects an output path ending in `/` before creating a
  temporary file. A test covers the unnamed-FIFO case, and the spec
  and code comments now describe it.

## mt-cli [0.4.0] — 2026-12-02

Both crates are at 0.4.0 (`mt-cli-v0.4.0`); the tag is cut after this merges.

### Added
- **`mt gui-schema`**, a hidden verb for mnemonic-gui's mt tab (mnemonic-gui
  `design/SPEC_gui_mr_mt_me_tabs.md` §6). It prints the flag surface as one
  line of JSON, schema version 5, and exits 0. It is not in `mt --help` or in
  the verb list of `SPEC_mt_v0_1.md` §10 item 10, and its output does not list
  `gui-schema` or `repair`.

### Changed
- **`mt repair` is hidden and deprecated** in favour of `mnemonic repair
  --mt1` (mnemonic-toolkit `design/SPEC_repair_move.md` §6.1, H-mt). It still
  runs with the same flags, stdout and exit status, and no longer appears in
  `mt --help`; `mt repair --help` leads with `Deprecated: use \`mnemonic
  repair --mt1\` (it takes the same mt1 strings).` Every run that parses
  prints one stderr line, `note: \`mt repair\` is deprecated and will be
  removed in a later release; use \`mnemonic repair --mt1\`, which reads the
  same input and exits the same way.`, after decision 1f's notice (never
  first) and before the write-failure line, which stays last. A clap parsing error
  prints its error alone. A later usage refusal such as combining `--in`
  with `-` also prints the deprecation notice.
- **`mt-codec` no longer depends on `bitcoin`** (it was unused); `mt-cli` is
  unchanged in this respect.

## mt-cli [0.3.0] — 2026-11-30

The manifests say 0.3.0 for both crates; the tags (`mt-cli-v0.3.0`) are cut
after this merges, not before.

### Added
- **A library target, `mt_cli`** (mnemonic-toolkit `design/SPEC_repair_move.md`
  §1.1-§1.2, for `mnemonic repair --mt1`). `mt_cli::repair::run(RepairRequest,
  &mut RepairIo) -> RepairOutcome` runs `mt repair` once, on the streams it is
  given: the same stdout, stderr and exit status as the binary, with the
  caller's self-name (`"mt repair"` or `"mnemonic repair"`) leading the notice
  and heading each refusal, set before the text is wrapped. The request is
  taken by value and its admitted material moved, not copied; it is not
  `Clone`, and its `Debug` shows the material's length only. Its exit bits
  and write-error state are per call; `RepairIo::new` requires a
  `StdoutFacts` (whether stdout is a terminal, the pre-main probe's
  `closed_at_start`, fd 1's `read_only`), so a caller cannot omit them; the
  caller prints the one `cannot write the output` line itself, last
  (`RepairOutcome::write_error`; `code` already carries 32 once).
  `mt_cli::argv` re-exports §8.2f's classifier: `argv_carrier`, `Carrier`
  (now `#[non_exhaustive]`), `split_flag_value` and `admitted_form`.
  The binary is `src/main.rs` (its `.init_array` probe and a call into the
  library); the verbs moved, unchanged, to `src/cli.rs` and `src/repair.rs`,
  and `tests/refusals.toml`'s checks name those files.
- **`mt repair`** (Brian's ruling 2026-11-28; SPEC_mt decision 1f). Reads
  typed `mt1` strings as `verify` does and prints the corrected strings, in
  chunk order and in `encode`'s layout (`--group-size`, `--separator`,
  `--elide-prefix`, elided by chunk number), so damaged plates can be re-cut.
  stderr leads with the normative notice: the strings are CORRECTED, not
  verified, and the damaged plates are KEPT until the transaction has
  confirmed. A partial set prints its strings as PARTIAL and UNCHECKED. Exit:
  0 clean; 16 only after every check has passed, when a correction was applied
  or a damaged copy was set aside; 2 for a set that does not re-derive its
  content id, mixed sets, partial-set lengths no encoder writes, a string
  whose padding does not round-trip, or an unreadable string in a partial set
  (a refusal after a correction is 2, never 18: nothing is printed); 8 for
  `--out` onto the input or a world-readable stdout file
  (judged before reading; `--allow-world-readable`); 64 for a separator mt
  cannot read back and for `--json`, `--quiet`, `--transaction`,
  `--bitcoin-cli` and `--offline`, which repair does not take. `--out FILE` is
  created 0600 and overwrites, as for `encode`. Seven new rows in
  `tests/refusals.toml`.
- **`--offline`** on `encode`, `decode` and `inspect` (Brian's ruling
  2026-11-26, exit-code spec §2b item 1): mt runs no `bitcoin-cli`, not even
  one on `PATH`, says no node was asked (`--offline: no node was asked` heads
  the no-node warning; the `--json` entry reads `--offline: no node was asked;
  nothing here is confirmed against the chain`) and exits as with no node (0
  when nothing else failed). `--offline` with `--bitcoin-cli` is usage (64).
  `verify --offline` is usage (64): verify never asks a node, the same as
  `verify --bitcoin-cli`.

### Changed
- **A bearer string on argv is used with a warning, not refused** (Brian,
  Batch 5/5b, 2026-11-29; `design/FIX_mt_argv_1130.md`; was exit 8, §8.2f). A
  transaction, PSBT or mt1 string given as an argument is used as given: the
  verb's normal output and exit code, plus a stderr warning that names the
  argument by position and length (never the value), the private channel and
  the history-purge recipe. Decode, verify, inspect and repair treat the
  arguments and any `--in` file as one set; `encode` refuses argv material
  beside `--in` or `-` (§10.10, 64). A positional that begins `mt1`, `mtl` or
  `mti` is warned about and read as mt1 input on those four verbs. Lines read
  from `-` or `--in` never warn. `--allow-argv-secret` is kept, changes
  nothing, and has new help text; the old "--in was given too" warning is
  gone. Library exports (`argv_carrier`, `admitted_form`, `dense_value`,
  `split_flag_value`, `repair::run`) are unchanged.
- **A damaged duplicate mt discards sets 16** (Brian's ruling 2026-11-26,
  exit-code spec §2b item 2; 0 before). When a set holds a clean and a damaged
  copy of one chunk, mt keeps the clean one and tells the operator to re-cut
  the other, and 16 is set whenever mt says to re-engrave a plate. Two clean
  copies stay 0. The `--json` duplicate entry gains `; the discarded copy
  needed {d}: re-cut it` when the discarded copy needed corrections. The
  per-verb `--help` bit line for `decode`, `verify` and `inspect` reads "16 a
  correction was applied or a damaged copy needs re-cutting".
- **Exit codes follow the constellation exit-code spec**
  (mnemonic-engrave `design/SPEC_constellation_exit_codes.md`, revision 5, all
  eleven decisions as recommended). BREAKING for scripts that branch on the
  code. Every refusal carries its class (`Refusal::new` takes it), and
  `tests/refusals.toml` gains a `class` per row that
  `scripts/check-refusal-coverage.sh` checks against the row's test (R13).
  - Usage is 64: clap errors (2 before), the §10.10 flag-combination refusals
    and a bad `--separator` (1 before; the separator is now checked before any
    input is read, R2). Non-UTF-8 argv stays 64.
  - Invalid input is 2 (1 before): garbage, an invalid or uncorrectable set,
    an ms1, a pasted txid, empty input, the §8.1/§8.2b/c/d/e, §8.3, §8.6 and
    §8.7b correctness refusals.
  - Refused is 8 (1 before): a world-readable stdout (§8.2h), the same file in
    and out (§8.2i). (Bearer material on argv was 8 here; it is now accepted
    with a warning, see Changed under [Unreleased].)
  - No is 1 (unchanged): `verify --transaction` mismatch, a node-proved spent
    input (§8.5), a value that disagrees with the chain (§6a).
  - IO is 32: an input that cannot be read (1 before), and a failed stdout or
    `--out` write, which now ADDS 32 to the verb's code instead of turning 0
    into 1 (R8). A `--bitcoin-cli` the operator named that is missing, cannot
    be started, fails, or gives a reply mt cannot use adds 32 (0 before, R9);
    the run keeps its report and output. Core's real answers (a null
    `gettxout`, not-found, a `getindexinfo` without a txindex) do not count.
  - **Offline is now "no `bitcoin-cli` at all"**: do not pass `--bitcoin-cli`
    and have none on `PATH`. Pointing `--bitcoin-cli` at a path that does not
    exist is no longer an offline switch; it is a named helper gone missing,
    32. (`--offline`, above, is the explicit switch.)
    Naming it, even as `--bitcoin-cli bitcoin-cli`, makes the node required.
    A `bitcoin-cli` found on `PATH` without the flag that fails stays a
    warning, 0. When a named helper sets 32, mt prints one stderr line naming
    it: `mt: --bitcoin-cli <path>: could not be started: …`, `exited N`, or
    `gave a reply mt could not read`.
  - Core's not-found (exit 5) is an answer only from `getrawtransaction`, and
    an old Core's method-not-found (89) only from `getindexinfo`; from any
    other call a named helper's 5 or 89 is a failure (32). A `getblockcount`
    reply that is no height is no node (the no-node warning).
  - `verify` refuses `--bitcoin-cli` as usage (64): it never asks a node, and
    the flag was accepted and ignored.
  - Each verb's `--help` ends with the bits that verb can set (R11).
  - Repaired is 16: `decode`, `verify` and `inspect` that used a BCH-corrected
    chunk now set 16 (0 before, decision 5), with the same output. Bits sum: a
    `verify --transaction` mismatch on a corrected set is 17.
  - A codec failure that the checks before it make unreachable is 101, and
    prints as `mt <verb>: INTERNAL ERROR — …` with a line asking for a bug
    report, not as a refusal.
  - Every command-line (64) check runs before the §8.2i same-file refusal,
    which stats files (R2).
  - The root `--help` ends with the exit-status legend (R11).
- **Static musl Linux binaries.** The release workflow builds
  `x86_64-unknown-linux-musl` (natively, with `musl-gcc`) and
  `aarch64-unknown-linux-musl` (with `cross`) and ships them as
  `mt-<version>-x86_64-linux-musl.tar.gz` and
  `mt-<version>-aarch64-linux-musl.tar.gz`, covered by the same signed
  `SHA256SUMS.portable`. A new `musl test` job runs the suite on both musl
  targets (native x86_64 and arm64 runners) and gates the release, and the
  x86_64 build is refused if it is not static. The gnu archives are unchanged.

### Changed
- **Node answers (#17).** `bitcoin-cli` replies are read as JSON and as
  three states: an RPC that fails or cannot be parsed is UNKNOWN, never
  "spent". DEAD needs a synced `-txindex`. The README and spec state Bitcoin
  Core 0.21 or newer.
- **Transaction validity (#18).** `encode` refuses a transaction with no
  outputs, an output above 21,000,000 BTC, outputs that total more, or an
  input whose `non_witness_utxo` has no output at the spent index; `inspect`
  warns on the same. Value sums are checked, so an overflow prints FEE
  UNKNOWN instead of panicking.
- **Set prefix (#19).** `decode` and `inspect` take the set prefix from the
  corrected text, not the typed text. With `--elide-prefix`, `encode`'s
  character counts are those of the printed plates, and a correction on an
  elided line prints the plate position.
- **Input parsing (#20).** One input is one PSBT or transaction: trailing
  bytes or a second transaction are refused. Base64 is recognised by
  decoding it.
- **Decode strictness (#21).** mt-codec's decoder refuses a set that is not
  the balanced split of §3b.
- **Verdicts and notices (#22).** `decode --quiet` still prints warnings and
  notices; `verify` prints OK only after the `--transaction` comparison has
  passed.
- **`inspect` routing (#23).** `inspect` routes on the input bytes. It
  reports an unsigned or unfinalized PSBT (TX labelled PROVISIONAL), its
  input values and findings, and a `non_witness_utxo` that does not hash to
  the input's txid (fee UNVERIFIED, with a warning); `encode` still refuses
  these. Every report JSON carries `"txid_provisional"`.
- **Argument intake (#26).** A non-UTF-8 argument exits 64. `-` is accepted
  as stdin on every verb and refused together with `--in`. `decode` and
  `inspect` refuse `--transaction`. `--separator` refuses a newline.
- **Output writes (#29).** A failed stdout write prints
  `mt: cannot write the output: <error>` and exits 1 (before, exit 0), and
  `encode --out` says when its write failed; mt refuses an output that is one
  of its own input files.
- **FIX-J: printed remedies (bh-mt-I22, I25).** The §8.1 and
  §10.10 remedies tell the operator to pass the `hex` field of `finalizepsbt`'s
  answer, not the whole answer. `scripts/live-smoke-test.sh` sets `umask 077`
  and prints a failing step's stderr.

### Fixed
- **§8.2f: no argument value is echoed by the argument parser** (the L1
  review's C1). One confusable (`o` typed for `0`), wrapping quotes or
  brackets, a trailing `.` or `,`, a zero-width or format character, a
  typographic dash, `in=` without `--`, or odd-length hex took an `mt1` string
  or a transaction past the classifier, and clap printed it whole at exit 64.
  Every clap error that would carry a value is now mt's own exit-64 text,
  naming the argument by position and length (with the purge recipe for 16 or
  more characters); a mistyped option is still named. The classifier also
  drops format characters and dashes, trims edge punctuation, accepts the
  reader's confusables (at most 4 to a piece) after an `mt1` prefix, reads
  `name=value`, and takes odd-length hex, so `--allow-argv-secret` admits
  those spellings. An elided chunk must now be laid out as one (unbroken, or
  groups of one length), so a punctuation-free `--to-label` sentence is no
  longer refused (I2).
- **mt's own messages name a dense typed value by position** (the L1
  review r2's I-1). `cannot read <--in>`, `--transaction`, the `--separator`
  refusals, the same-file refusal, the `--out` write failure and the bearer
  warning naming the written file, the file-mode warning and the
  `--bitcoin-cli` line show a value with 37 or more letters and digits as
  `the --in value (argument N, L characters)`, and a refusal adds the purge
  recipe. A shorter value is printed as before.
- `--input-value` and the legend's `--from`, `--to` and `--to-label` follow
  the same rule (r3 I-1): a dense `--input-value` is refused whole, named by
  position, with the purge recipe; a legend field is named by position when
  it holds a word of 16+ letters and digits that is no short hex id, and
  printed as typed otherwise.
- **`mt1-…` and `mtl-…` file names and labels are no longer refused** (r2
  I-2): an `mt1` string that uses a confusable, or any `mt1` string with no
  elided head, must be laid out as one (unbroken, or groups of one length).
- clap's replaced text again carries `a value is required … but none was
  supplied`, `[possible values: …]`, a suggested option or verb, and clap's
  reason for a value under 16 characters; a mistyped option is echoed only
  within two edits of a real name or as `--` and at most 10 letters (r2
  m1-m3).
- **A closed stdout (`mt decode ... >&-`) no longer exits 0 with the output lost.** std's runtime silently reopens a closed fd 0, 1 or 2 on `/dev/null` before `main`, so a write to it "succeeded". `mt` now notes a closed fd 1 before that and plugs each closed standard fd itself (so a file `mt` opens later, such as an `--out` file, cannot become stdout); a verb that writes to stdout (and `--help`/`--version`) prints `mt: cannot write the output: Bad file descriptor (os error 9)` and adds 32 to the exit status (R8), as for a read-only stdout. `encode --out` with stdout closed is unaffected (exit-code survey 2026-11-26, Defect 1). On Unix targets the probe does not list, std's own plug applies as before.

## mt-codec [0.3.0] — 2026-11-30

### Changed — BREAKING (the 0.X axis: the next release is 0.3.0)
- **`DecodedChunk` is `#[non_exhaustive]`** and carries its corrected symbols
  in a private field, read through `symbols()`, `corrected_string()`,
  `canonical_string()` (the string a conforming encoder writes for its header
  and payload) and `is_canonical()` (false when its padding bits are not
  zero). Constructing a `DecodedChunk` with a struct literal outside the crate
  no longer compiles.
- **`Error::PartialChunkLength { index, count, found }` is a new variant of the
  public `Error` enum,** returned by `decode_partial` for a partial set's chunk
  lengths that no encoder writes.

### Added
- **`pipeline::decode_partial` and `PartialSet`** (re-exported from
  `string_layer`): `decode`'s reading and grouping without requiring a
  complete set, for `mt repair`. `decode`'s own refusals and their order are
  unchanged.

me-cli pins mt-codec at `eec7910` and is unaffected until it moves its pin.

## mt-cli [0.2.0] — 2026-11-04

Fixes from the mt bug hunt (FIX-A to FIX-D).

### Changed
- **FIX-A: signature shape in `mt encode` (SPEC §8.6).** A signature-shaped
  element is judged by where it sits (Taproot or ECDSA), not by its length. A
  two-element witness is a Taproot script path (BIP-341: two or more elements).
  The scriptSig walk counts every push opcode (`OP_0`, `OP_PUSHDATA4`,
  `OP_1NEGATE`, `OP_1` to `OP_16`).
- **FIX-C: refusals.** `--json` together with `--quiet` on `decode` is refused,
  and `--quiet` on `inspect` and `verify` is refused.
- **FIX-C: JSON output.** `decode` and `inspect` JSON warnings carry the
  duplicate and correction notices; `render_json` escapes control characters
  U+0000 to U+001F.
- **FIX-D: `getindexinfo`.** `has_txindex` parses the node's `getindexinfo`
  reply as JSON; only txindex's own `synced: true` counts, and any parse
  failure, other index or other value reads as unknown. `serde_json` is now a
  runtime dependency.

### Fixed
- **FIX-B: chunk-set checks.** Chunks of one set that disagree about the set's
  chunk count are refused (`verify` checks the same count in every chunk), and
  `invariant_prefix` returns `TooShort` for input under 24 symbols.
- **FIX-B: non-ASCII input.** `decode_string` rejects non-ASCII in the data part
  before lowercasing.
- **FIX-C:** `restore_elided` no longer panics on a non-ASCII cut point (it
  refuses the input as unreadable), and the `mtl`/`mti` prefix repair is kept
  when autocorrect then decodes.

### Dependencies
- `mt-codec` 0.2.0 (see below).

## mt-codec [0.2.0] — 2026-11-04

### Changed — BREAKING
- **`Error::CountMismatch { expected, found, index }` is a new variant of the
  public `Error` enum, which is not `#[non_exhaustive]`;** an exhaustive
  `match` on `mt_codec::Error` no longer compiles. `decode` returns it when the
  chunks of one set disagree about how many chunks the set has.

### Fixed
- `decode_string` rejects non-ASCII in the data part before lowercasing, and
  `invariant_prefix` returns `TooShort` under 24 symbols (FIX-B).

mt-codec is not published to crates.io; `mnemonic-engrave` takes it by git rev.
