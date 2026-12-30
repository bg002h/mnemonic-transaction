# `mt` — engravable backups of signed Bitcoin transactions

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Every version published so far is an early build, including
> those that GitHub or this page calls a release. Backward compatibility is not
> guaranteed: a later build may change commands, file formats and card formats,
> and may not read what an earlier one made. Nor is it guaranteed that the
> software and its downloads stay available.

> **You found a plate that says `mt1`?** [`design/FORMAT_mt1_v1.md`](design/FORMAT_mt1_v1.md) is all you
> need to read it, by hand if you must. This address, `github.com/bg002h/mnemonic-transaction`, is on
> the plates, so this repository is never renamed, moved or made private.

`mt` turns an **already-signed** Bitcoin transaction into `mt1` strings
that a human engraves on steel, and reads them back years later. It builds
nothing, signs nothing, and broadcasts nothing.

> **The engraving is a BEARER instrument.** Anyone holding the plate can
> broadcast the transaction. That single fact shapes most of this tool: what it
> refuses, where it will and will not print things, and why it warns when you
> give it a transaction as a command-line argument.

> **The plate dies with its coins.** It is good only while every coin that the
> transaction spends stays unspent. One other payment that takes one of them
> makes the plate worthless, and nothing on the steel shows it. Freeze the coins
> in your wallet, look now and then with `mt inspect`, and cut new plates when
> one is spent.

## The four verbs

```
mt encode  < tx.psbt      # signed transaction  -> mt1 strings on stdout, if a node finds it good
mt decode  < typed.txt    # mt1 strings         -> broadcastable hex on stdout
mt verify  < typed.txt    # are the strings whole, and the signatures right if a node is there
mt inspect < typed.txt    # what is IN a set, consulting a node if one is there
```

**stdout is the artifact; stderr is everything a human must see.** That is a
hard interface boundary, not a formatting preference — `mt decode` is meant to
be piped, and the moment a warning shares that stream a downstream consumer has
to parse prose out of its own input.
If stdout cannot be written (a full disk), mt prints
`mt: cannot write the output: <error>` and adds 32 to its exit status; a reader
that closes the pipe early only stops the output. mt refuses to write its output
into one of its own input files.

**Exit status** follows the constellation's exit-code table: 0 = done, every
check passed; 64 = bad command line, nothing ran; 101 = internal error.
130 = stopped by the operator; other codes from 128 up = killed by a signal.
Otherwise the sum (1 to 63) of: 1 a check said no (`verify --transaction` names
another transaction, or the same one with other signing data; a node proves an
input spent, in `encode`, `decode` and `inspect`, or disagrees with a
value); 2 an input is invalid (or the file given
to `verify --transaction` is not signed); 4 verify the result before trusting it; 8 refused (a
world-readable stdout, an output that is one of the inputs); 16 a correction was
applied, or mt left out a damaged copy of a chunk and tells you to re-cut it
(the output is the same, and a plate is damaged); 32 a file or helper
failed (an input that cannot be read, an output that cannot be written, a
`--bitcoin-cli` you named that is missing, fails or does not answer; `--offline`,
or no `bitcoin-cli` at all, none named and none on `PATH`, is the offline path
and stays 0). A script that accepts a corrected plate tests
`[ $(( rc & ~16 )) -eq 0 ]`.

Input should come from a **file or stdin, not an argument**: an argument lands
in shell history and in `ps` for every user on the machine, and this material
is bearer. mt still uses a transaction, PSBT or mt1 string you give it as an
argument, but it warns, never prints the value back, and names the private
channel and how to take the command out of the shell's history.
`--allow-argv-secret` is accepted and changes nothing.

`mt` keeps `encode` and `decode`. `mt repair` (Brian's ruling 2026-11-28) is hidden from `mt --help` and deprecated: use `mnemonic repair --mt1`, which takes the same mt1 strings. It still runs with the same flags, stdout and exit status, prints the corrected strings of a set, or of a partial set, so damaged plates can be re-cut (they are CORRECTED, not verified, and the damaged plates are kept until the transaction has confirmed), exits 16 when it applied a correction or set aside a damaged copy, and prints a one-line deprecation note on stderr; it will be removed in a later release. `decode`, `verify` and `inspect` still correct substituted characters themselves. `verify` and `inspect` are candidates to move to the toolkit later, only where their code is largely the same as other formats'; a part specific to `mt1`, such as `inspect`'s node query, stays here. Full table: [Which tool owns which verb](https://github.com/bg002h/mnemonic-toolkit/blob/master/docs/manual/src/50-comparing/51-format-decision.md#which-tool-owns-which-verb).

## Try it

```sh
cargo build
PATH=/nonexistent ./target/debug/mt encode --offline --in tx.hex
```

With `--offline`, or with no `bitcoin-cli` to be found (no `--bitcoin-cli`,
none on `PATH`), `mt` takes the **offline** path, which is the constellation's normal posture, and
exits 0 with a warning. Only `mt encode` stops there (8) unless you type `--offline`: a plate with a
wrong signature is scrap, and only Bitcoin Core can tell. With a real `bitcoin-cli` on `PATH`, `mt` consults it
automatically and asks the operator for nothing — `bitcoin-cli` already holds
the RPC URL, the cookie, the network and the wallet. A `--bitcoin-cli PATH`
you name is a helper you asked for: if it is missing, fails or gives no usable
answer, `mt` still prints its output, says so on one stderr line
(`mt: --bitcoin-cli <path>: …`) and adds 32 to the exit status. Here too `mt encode`
makes no strings where the signatures could not be checked (exit 40: 8 and 32). Naming it, even
as `--bitcoin-cli bitcoin-cli`, is how to make the node required. A
`bitcoin-cli` found on `PATH` without the flag that fails is a warning only, but `mt encode`
stops there too (8).
`--offline` keeps `mt` from running any `bitcoin-cli`, even one on `PATH` (one
that may talk to a remote node): the run says no node was asked and exits as
with no node. `--offline` with `--bitcoin-cli` is refused (64).
`encode` and `verify` let the node check the signatures. They say
`signatures checked`, refuse (1) a transaction whose signatures Bitcoin Core does
not accept, or say `signatures not checked` and why; `encode` then makes no
strings (8). With `--offline`, `encode` makes them all the same. Where a coin does
not exist yet, because the transaction that makes it has not been sent, name that
transaction's file with `encode --parent`: its bytes prove the coin, and the node can
check the signatures. A payment that spends a pay-to-anchor output needs that too,
unless the node knows the coin. Keep the parent as well: a payment is worth nothing
without it. The
node sees the whole transaction; it does not broadcast or keep it. If the node is
not yours, give `--offline`.
`mt` supports Bitcoin Core 0.21 or newer, with -txindex for full node checks,
and Bitcoin Core 22.0 or newer for the signatures.

## Verifying the tool, not just running it

```sh
cargo nextest run --locked          # the suite
./scripts/check-refusal-coverage.sh # every refusal has a test, and vice versa
./scripts/mutate-refusals.sh        # every refusal test goes RED without its check
./scripts/journeys.sh               # three operator journeys, end to end
./scripts/check-provenance.sh       # the copied design files still match source
MT_RT=./rt ./scripts/live-smoke-test.sh   # ...and would a real node accept it?
```

The first four run in CI. The last two **cannot**, and each says so rather than
pretending otherwise: `check-provenance.sh` compares against a second repository
CI does not check out, and `live-smoke-test.sh` needs a funded `bitcoind`.

**`live-smoke-test.sh` is the one that answers the question none of the others
can.** Every gate above tests `mt` against `mt`: the pinned vectors came from an
encoder using the same constants the decoder does, the journeys assert on `mt`'s
own output, and the node stubs answer what they were told to. So it runs the
whole thing end to end against a real node — encode a finalized PSBT, verify the
strings, inspect them, decode them back — and finishes at
`testmempoolaccept`. **Bytes recovered from the engraving are a transaction
Bitcoin Core will accept, or the script exits non-zero.**

`mutate-refusals.sh` is the one worth understanding. A refusal test that passes
against code with its check deleted is testing nothing, so the script neuters
each named check in `crates/mt-cli/tests/refusals.toml`, runs only that
refusal's test, and asserts it goes red. **A green suite is where review starts,
not where it ends:** the mandatory post-implementation review found nine
Criticals in a tree where all of the above already passed.

## Where the design lives

**Not here.** The specification and implementation plan live in
`mnemonic-engrave/design/`, and the files under `design/` listed in
`design/PROVENANCE.md` are copies of them, checked by `check-provenance.sh`.
The spec copy was synced from `mnemonic-engrave` `d7c7aea6` (`design/PROVENANCE.md`); `mnemonic-engrave`'s copy has since changed (mt#50, `cf6a9fea`), so `check-provenance.sh` reports the spec as DRIFTED until it is re-synced. If a `§`-reference in the code disagrees with the spec, the
spec wins.

Review reports persist verbatim in `design/agent-reports/`. Each was committed
**before** the fold answering it, so `git diff <persist>..<fold>` shows exactly
what changed in response to what — which is the only reason those diffs mean
anything.

## What mt deliberately does not do

- **No QR images.** `mt encode --qr` does not draw a QR code: it prints the
  `tx:` record (the final transaction as lowercase hex) that `me sysw pack`
  takes for the SeedHammer II, which engraves it as QR plates.
- **No script evaluation of its own.** Without a node `mt` recognises signatures
  **by shape**, refuses to encode a script that fails with them, and says `signatures
  not checked`. Only a Bitcoin Core that has the
  coins can tell a bad signature.
- **No transaction construction**, and no redundancy coding — the mitigation for
  a lost plate is cutting a second copy, which `mt` supports on the reading side.
- **Releases.** `mt-cli` ships signed binaries per `mt-cli-v*` tag (the
  release workflow signs `SHA256SUMS.portable` with the constellation minisign
  key). Linux gets both glibc archives and static musl ones
  (`*-linux-musl.tar.gz`, for Alpine and minimal or air-gapped boxes). **`mt-codec` is not on crates.io**: its tags are
  `mt-codec-v*` and carry no binaries, and `mnemonic-engrave`'s `me` takes it by git rev. The **format** is public: `design/FORMAT_mt1_v1.md` holds all of
  it on one page, `SPEC_mt_v0_1.md` its reasons, and the vectors its proof.

## Licence

At your option, the [MIT License](LICENSE) or the [Unlicense](UNLICENSE): SPDX `MIT OR Unlicense`.
