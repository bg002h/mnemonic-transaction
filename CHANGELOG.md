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

## mt-cli [Unreleased]

### Added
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
