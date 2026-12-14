# Provenance

Every file below is COPIED from `mnemonic-engrave`. The design lives there;
this repo implements it.

`design/SPEC_mt_v0_1.md` was re-synced byte-for-byte from `mnemonic-engrave`
master `d7c7aea6` (engrave-first; Brian 12-01 ruling; engrave#81 records `mt gui-schema`).
It has since drifted: this copy carries the stdio-contract spec deltas made here, and
differs from the pin (check: in a mnemonic-engrave clone, `git show d7c7aea6:design/SPEC_mt_v0_1.md | diff - <this repo>/design/SPEC_mt_v0_1.md`).
The mnemonic-engrave maintainer must land those deltas there first. The mt maintainer then copies the approved bytes and updates the source commit in the table below.
The vector files are identical to their source.

| file | source | source commit |
| --- | --- | --- |
| `design/SPEC_mt_v0_1.md` | `mnemonic-engrave/design/SPEC_mt_v0_1.md` | `d7c7aea67515609132477434c225e829c3e56210` |
| `design/vectors/mt1_v1_vectors.md` | `mnemonic-engrave/design/vectors/` | `aa232ca8386eb0f866632d87f186e6b712d4fc2f` |
| `crates/mt-codec/src/test_vectors/mt1_v1.json` | same generator run | `aa232ca8386eb0f866632d87f186e6b712d4fc2f` |

## The vectors are NOT regenerated here

They are produced by `scripts/gen-mt1-vectors.py` in **`mnemonic-engrave`**,
which re-implements bech32, the 55-bit header and the BCH polymod from BIP-93 and
the spec — **independently of `mt-codec`**.

**Regenerating means re-running that script, never this crate.** A vector
re-derived from the implementation under test cannot falsify it: that is how a
wrong NUMS constant launders itself into looking correct. The generator's own
self-test reproduces 40/40 of `mk-codec`'s committed corpus before it emits
anything.

    mnemonic-engrave $ python3 scripts/gen-mt1-vectors.py --self-test

## The string layer is ported from `mk-codec`

`mt-codec`'s BCH, chunking and header modules follow
`mk-codec/src/string_layer/` — **not** `md-codec`. The constellation forks these
primitives per format rather than sharing a crate: `md1` and `mk1` use HRP-mixed
BCH with per-format target residues that are **not upstreamable**, and the
shared-crate plan was **retired 2026-05-03**
(`mnemonic-key/design/FOLLOWUPS.md`, `mc-codex32-extraction-retired-2026-05-03`).
So this is the third instance of a pattern, not the third tenant of a future
crate.

**Provenance pin:** `mk-codec` 0.5.0. Update this line on every sync, so drift
is auditable rather than folklore.

**A defect found in any of the three BCH implementations triggers checking the
other two**, and the check is recorded even when it finds nothing.

## Pushing: no `ci/staging` ritual here, and that is not an oversight

`mnemonic-engrave` requires a staging-branch dance because branch protection
there demands a status context, and a context binds to a **commit SHA** rather
than a branch — so a commit pushed straight to the default branch carries no
check when the rule is evaluated and gets bypassed.

**This repo has no branch protection**, because GitHub does not offer it on a
private repository under this plan (`gh api …/branches/main/protection` → 403,
*"Upgrade to GitHub Pro or make this repository public"*). So a direct push to
`main` is the correct procedure, not a bypass, and there is no rule to satisfy.

**Revisit this the moment the repo goes public.** Protection becomes available,
and a direct push then starts silently bypassing whatever rule is added — which
is exactly the failure mode `mnemonic-engrave` hit five times before the ritual
was written down.
