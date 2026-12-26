# Wording review: mnemonic-transaction

Status "approved" below: approved by the coordinator (Claude Opus 5.6, claude-opus-5-6).

## Mends of the mt deep read (PR 64, merge 51095816, 2026-12-25)

| where | new words | source | status |
|---|---|---|---|
| verify, `--transaction` does not parse | see commit `fdb3e12` | deep-read patch | approved |
| encode/inspect, raw hex does not parse | "§1.1, the supplied transaction does not parse" / "The input is valid hex but is not a whole transaction: {e}. It may be cut short." / remedy "Give the signed transaction, as raw hex or as a finalized PSBT." | builder | approved |
| encode warning, no node | "If this is a mainnet transaction, nLockTime N is BELOW this build's reference height 963759." | ruling M1 | approved |
| report STATUS | "PENDING — this node knows no confirmed parent for an input. If the node is still syncing, wait and run mt again" | ruling M5 | approved |
| encode, PSBT version | "mt reads PSBT version 0. Export the PSBT as version 0, or pass the signed transaction as raw hex." | deep-read M6 | approved |
| txid remedies | "(a confirmed one needs a node with -txindex, or the block hash after `false`)" | deep-read M7 | approved |
| §8.2i, standard output | "A > redirect empties that file before mt starts and a >> redirect appends to it, so check that it still holds what you expect." | row 4, builder's sentence | approved |
| repair duplicate notice | "re-cut the plate mt left out." / "re-cut the plates mt left out." | row 8 | approved |

## The second mt batch, its fold and the fold's review (PR 65, 2026-12-25)

| where | new words | source | status |
|---|---|---|---|
| legend, JSON `locktime.legend` (ruled) | `RELATIVE LOCK 144 BLOCKS ON ALL INPUTS` | builder | approved; replaced in the fold by EACH INPUT: AFTER ITS COIN CONFIRMS |
| legend (ruled) | `(counts after its coin confirms)` / `(each counts after its coin confirms)` | builder | approved; replaced in the fold by AFTER ITS COIN CONFIRMS |
| DUPLICATE RESOLVED block (ruled) | `but the plate mt left out has N correction(s) left` | builder | approved |
| `verify --transaction` (ruled) | `mt verify: REFUSED — §8.2e, These are mt1 strings, not a transaction.` / `Give the strings with --in, and the signed transaction with --transaction.` | builder | approved |
| `verify --transaction` (ruled) | `mt verify: REFUSED — §8.2e, This is a tx: record, not a transaction.` / `Give the signed transaction with --transaction.` | builder | approved |
| stderr of verify and repair (ruled: encode's words) | `WARNING: input N's satisfaction carries no signature`, `WARNING: input N is half-signed: F of R required signatures present`, `WARNING: input N is signed with sighash 0xXX, not SIGHASH_ALL`, each with encode's mechanism text | builder | approved |
| report, legend, verify, decode, inspect | `SIGNED COPY 1a2b3c4d`; for a PSBT that is not finalized `SIGNED COPY UNKNOWN   (this PSBT is not finalized)` | fold | approved |
| verify without `--transaction` | "NOT CHECKED: the signatures. The transaction id does not cover them. Compare the SIGNED COPY number above with that line on the plate. If it differs, a string is wrong, or it is of another signing of the same transaction. If the plate has no such line, run this with the PSBT or hex file you engraved from in place of tx.psbt:" | fold | approved |
| legend, relative lock | `RELATIVE LOCK 144 BLOCKS ON INPUT 0` / `AFTER ITS COIN CONFIRMS`; `ON INPUTS 0, 2-4` / `AFTER EACH COIN CONFIRMS`; `EACH INPUT: AFTER ITS COIN CONFIRMS` | fold | approved |
| every verb | "input N is half-signed: its script fails with the K signatures it holds." / "input N does not satisfy the script it spends." / "input N holds a signature and not the public key that goes with it" | fold | approved; the first two sentences replaced by the review's ruling a |
| every verb | "mt cannot judge the script of input N." / "The scripts of this transaction take more steps than mt runs, so mt does not know whether this input is fully signed. Confirm it in the signing wallet." | fold | approved |
| encode, verify | " A pay-to-anchor output is the exception: it needs no signature, and mt cannot see here whether this input spends one." | fold | approved |
| verify `--transaction` | "the supplied transaction is not signed: ..." / "The strings cannot be checked against an unsigned or half-signed transaction. This says nothing against the strings." | fold | approved |
| every verb but verify and repair | "this transaction is already in a block." / "another transaction spent an input of this one, so it can never be sent." / "an input spends a coin that is not in a block yet." | fold | approved |
| the same, legacy input | "It may be this very payment: with a legacy input a transaction can confirm under another txid. Look for its outputs before you pay again, or you pay twice." | fold | approved |
| every verb but repair | "output N puts X into an OP_RETURN: nobody can ever spend it." / "inputs N and M spend the same coin, so no node will ever accept this transaction." | fold | approved |
| UTF-16 | "the input is UTF-16 text" / "mt reads UTF-8. Windows PowerShell 5.1 writes UTF-16 with `>`. Convert it on the way, with your file's name in place of tx.txt." | fold | approved |
| waiting | "mt: waiting for bitcoin-cli to answer. To go on without a node, stop this and run it again with --offline." | fold | approved |
| destroying a file | "On Linux `shred -u <file>` overwrites it, but not on btrfs, ZFS or another file system that writes changes to a new place. macOS and Windows have no command that overwrites one file: `rm -P` does nothing. ..." | fold | approved |
| no node | "this txid. If it is there, the payment was sent. "Not found" is what a transaction that was never sent looks like: it says nothing of the coins" | fold | approved |
| all verbs, script fails | "input N is not fully signed, or its signatures do not fit: its script fails with the K signature(s) it holds." | review, ruling a | approved |
| its body | "No node will accept this transaction, even if each signature is good. Finish signing in the wallet, or check the transaction there, then encode the finalized PSBT." | review, ruling a, reviewer's sentence | approved |
| repair, complete set | "SIGNED COPY 1a2b3c4d" / "Compare it with that line on the plate, if there is one. If it differs, a string is wrong, or it is of another signing of the same transaction." | review, ruling b, reviewer's sentence | approved |
| txid with 0x | "Leave out the 0x in front: bitcoin-cli does not take it." | review, ruling c, reviewer's sentence | approved |
| coin not in a block | "Check that the node is on this transaction's network: one of another network knows none of its coins." | review, M3 | approved |
