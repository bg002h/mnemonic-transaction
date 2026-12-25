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
