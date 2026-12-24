
### `no-file-mode-warning-on-windows` — §8.2g's permission warning is POSIX-only

- **Surfaced:** 2026-09-17, adding the cross-platform release matrix.
  `build mt (windows-x86_64)` failed to compile:
  `error[E0425]: cannot find function file_mode_warning in module validate`.
- **Cause:** `validate::file_mode_warning` is `#[cfg(unix)]` (it inspects
  `0o077` mode bits) but `main.rs:414` called it unconditionally. A
  `#[cfg(not(unix))]` arm returning `None` now exists, which is **exactly what
  the unix arm already returns** when it cannot stat the source — a pipe, a
  terminal, a failed `metadata`. This adds no new silent path; it reuses the
  existing unknown one.
- **The arm now WARNS rather than returning `None`.** The first version returned
  `None`, matching what unix returns when it cannot stat the source. That was
  wrong in a way worth naming: on unix `None` means *"this input has no mode to
  read"*; on Windows it would have meant *"mt did not look"* — rendered
  identically to *"mt looked and it was fine"*. Silence indistinguishable from an
  all-clear is the failure this module exists to avoid. It now says the check did
  not run, and that nothing is known either way.
- **Still open:** the real check is an NTFS ACL inspection, not a mode mask —
  different work than a cfg arm.
- **Not a downgrade of anything else:** every other refusal and warning `mt`
  makes is platform-independent and unaffected.
- **Status:** open.
- **Tier:** platform-support.

### `countmismatch-variant-blank-line` — CountMismatch variant snippet lacks the blank line the enum uses between variants

- **Surfaced:** 2026-11-02 FIX review r1 (FIX-B).
- **Location:** FIX doc §2 R4 new text (`crates/mt-codec/src/error.rs`).
- **Scenario / text:** The §2 R4 new text puts `CountMismatch { .. }` directly
  under the previous variant; `cargo fmt` does not add it. Cosmetic.
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).

### `mixed-set-missing-chunk-wording` — Mixed-set holder sees "chunk 1 of 2 is missing" in the ordering case

- **Surfaced:** 2026-11-02 FIX review r1 (FIX-B).
- **Location:** FIX doc §2 R4 ordering paragraph (`decode`, pre-loop `bpc`).
- **Scenario / text:** When the first readable string has the smaller count,
  the doc's decided ordering names a missing chunk rather than the count
  mismatch. Fails closed, decided in the doc; optional wording only.
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).

### `decode-prefix-after-bch-correction` — Wrong printed prefix after BCH correction

- **Surfaced:** 2026-11-02 FIX review r1 (FIX-B), "Out of scope" bullet.
- **Text (verbatim):** Pre-existing on base, for filing; not graded here.
  Wrong printed prefix after BCH correction: a set whose first string has one
  error inside its first 8 data symbols (`mt1p9h8jxq9…` for `mt1p9h8jqq9…`,
  file /scratch/cache/bughunt/mt-fix-review-b/corr.txt). `mt decode` prints
  `all begin mt1p9h8jxq9` while `mt verify` prints `OK — 6 chunks, set
  0x2dcf2`, on base and with the fixes. Cause: `invariant_prefix(&strings[0])`
  reads the uncorrected input (main.rs:754/1265/1639). The holder is told to
  look for a prefix that no plate carries.
- **Status:** open (needs triage).
- **Owning phase:** none (not yet triaged).

### `unreadable-branch-masks-mixed-count` — Unreadable-string explanation says "nothing is necessarily lost" for a mixed-count set

- **Surfaced:** 2026-11-02 whole-diff review (FIX-B), M1.
- **Location:** `crates/mt-cli/src/main.rs:1706-1790` (`explain_failure`).
- **Scenario / text:** A set with a count disagreement under one set id plus
  one unreadable string takes the unreadable branch ("every chunk COULD be
  here — nothing is necessarily lost", "Re-read that plate"). Fails closed
  (exit 1). Fix: in the unreadable branch, if `readable` holds two distinct
  `header.count` values, fall through to the generic refusal. SetIdMismatch
  has the same shape.
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).

### `countmismatch-text-noun` — CountMismatch text "chunk 2 carries 3" omits the noun

- **Surfaced:** 2026-11-02 whole-diff review (FIX-B), N1.
- **Location:** `crates/mt-codec/src/error.rs` CountMismatch display text.
- **Scenario / text:** Reads better as "carries a count of 3"; the FIX doc and
  RED rows pin the current wording, so a change needs a doc edit.
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).
### `v0-one-element-witness-reads-as-taproot-keypath` — prevout-aware classification for PSBT input

- **Surfaced:** 2026-11-02, FIX-A doc §3.1 (residual accepted under QA1).
- **Location:** `crates/mt-cli/src/validate.rs`, `satisfaction_elements`
  (`w.len() == 1` gives `SigCtx::Taproot`).
- **Failure scenario:** a one-element v0 P2WSH witness (a no-argument
  witnessScript of exactly 64 or 65 bytes) reads as a taproot key path. It
  cannot be closed without the spent output.
- **Fix:** classify by the spent script when the PSBT carries the prevout.
- **Owner:** mt. **Owning phase:** none, ownerless residue.
- **Status:** open.

### `fixa-spec-overclaims-witnessscript-not-a-signature` — §2 spec delta overclaims

- **Surfaced:** 2026-11-02 FIX review r1 (M1), `design/FIX_bughunt_mt_a.md` §2 spec delta.
- **Location:** the sentence "a 64- or 65-byte witnessScript or public key is not a signature" (now in `design/SPEC_mt_v0_1.md` §8.6, "Script path and pushes, exactly").
- **Failure scenario:** the sentence overclaims. A v0 witnessScript of 64 or 65 bytes shaped `30 <n-3> .. 01` (a crafted push-48 script) reads as an ECDSA ALL signature, so a keyless spend encodes. Unusual conditions: (1) a keyless v0 P2WSH; (2) a witnessScript crafted to be DER-shaped. It sits inside §8.6's declared heuristic.
- **Fix:** replace that clause with "a 64- or 65-byte witnessScript or public key is not read as a Schnorr signature".
- **Status:** `deferred-minor`. **Owning phase:** none, ownerless residue.

### `fixa-doc-arm-order-wording` — N1: §3.3 arm-order wording

- **Surfaced:** 2026-11-02 FIX review r1 (N1), `design/FIX_bughunt_mt_a.md` §3.3.
- **Location:** §3.3 "add these arms before `0x01..=0x4b`".
- **Failure scenario:** §3.3 says "add these arms before `0x01..=0x4b`" but lists `0x4e`, `0x4f` and `0x51..=0x60`, which the order line then places later. This is harmless, because the patterns are disjoint (pre-fold text).
- **Fix:** none given by the review (wording only).
- **Status:** `deferred-minor`. **Owning phase:** none, ownerless residue.

### `fixa-spec-der-len-undefined` — N2: spec delta never defines `<len>`

- **Surfaced:** 2026-11-02 FIX review r1 (N2), `design/FIX_bughunt_mt_a.md` §2 spec delta.
- **Location:** §2 / `design/SPEC_mt_v0_1.md` §8.6 "`30 <len>`".
- **Failure scenario:** "`30 <len>`" never says that len is the element length minus 3, which is what the code checks (pre-fold text).
- **Fix:** none given by the review (state that len is the element length minus 3).
- **Status:** `deferred-minor`. **Owning phase:** none, ownerless residue.

### `fixa-fold-report-wrong-failopen-class` — N3: fold report misnames 01f's class

- **Surfaced:** 2026-11-02 FIX review r1 (N3), `design/agent-reports/fixdoc-fold-a.md` line 18.
- **Location:** `fixdoc-fold-a.md` line 18.
- **Failure scenario:** "same fail-open class" is wrong. On base, both 0x51 and 0x87 fail closed with the wrong text, as the ruling says ("refused with the wrong text"). The doc's 01f row text is correct.
- **Fix:** none given by the review (report wording only).
- **Status:** `deferred-minor`. **Owning phase:** none, ownerless residue.

### `fixa-wd-p2sh-redeem-der-shaped` — whole-diff s1 M2: DER-shaped P2SH redeemScript

- **Surfaced:** 2026-11-02 FIX-A whole-diff s1 (M2), `design/agent-reports/whole-diff-fix-a-s1.md`.
- **Location:** `crates/mt-cli/src/validate.rs` `satisfaction_elements`, the scriptSig walk.
- **Failure scenario:** the last scriptSig push cannot be dropped the way a witness's last element is, because P2PK and bare multisig end in a signature. A keyless P2SH whose redeemScript is `30 <n-3>`-shaped still counts as signed. The base already accepted this. Unusual conditions: (1) a deliberately DER-shaped redeemScript; (2) a scriptSig with no real signature.
- **Fix:** none; file as a declared heuristic residual with the v0 one-element one (b660e03).
- **Status:** `deferred-minor`. **Owning phase:** none, ownerless residue.

### `fixa-wd-pushdata-len-overflow` — whole-diff s1 N1: `skip + len` can overflow on 32-bit

- **Surfaced:** 2026-11-02 FIX-A whole-diff s1 (N1), `design/agent-reports/whole-diff-fix-a-s1.md`.
- **Location:** `crates/mt-cli/src/validate.rs` `script_sig_pushes`, `skip + len`.
- **Failure scenario:** the u32 PUSHDATA4 length is cast to usize, so `skip + len` can overflow on a 32-bit target.
- **Fix:** use `checked_add`, or compare `len` against `b.len()` before adding.
- **Status:** `deferred-minor`. **Owning phase:** none, ownerless residue.

### `fixa-wd-scriptpath-no-mod-unpinned` — whole-diff s2 M1: control-block modulus unpinned

- **Surfaced:** 2026-11-02 FIX-A whole-diff s2 (M1), `design/agent-reports/whole-diff-fix-a-s2.md`.
- **Location:** `is_taproot_script_path`, `(last.len() - 33) % 32 == 0`.
- **Failure scenario:** removing the modulus survives all rows. Only a v0 witness whose last element starts `0xc0`/`0xc1` with a length not of the form `33 + 32m` is affected, and it fails closed in the other direction.
- **Fix:** add a row only if wanted.
- **Status:** `deferred-minor`. **Owning phase:** none, ownerless residue.

### `fixa-wd-der-bounds-unpinned` — whole-diff s2 M2: DER range lower bound and length byte unpinned

- **Surfaced:** 2026-11-02 FIX-A whole-diff s2 (M2), `design/agent-reports/whole-diff-fix-a-s2.md`.
- **Location:** `sig_shape`, the Ecdsa arm.
- **Failure scenario:** changing the lower bound 9 to 10, or dropping the `e[1] == n - 3` check, survives all rows. These are pre-existing lines the FIX kept; no row pins a short or length-mismatched DER element.
- **Fix:** none given (add rows for a short and a length-mismatched element).
- **Status:** `deferred-minor`. **Owning phase:** none, ownerless residue.

### `fixa-wd-sigshape-old-arms-equivalent` — whole-diff s2 N1: equivalent mutant in the Taproot arm

- **Surfaced:** 2026-11-02 FIX-A whole-diff s2 (N1), `design/agent-reports/whole-diff-fix-a-s2.md`.
- **Location:** `sig_shape`, Taproot arm 65.
- **Failure scenario:** restoring `65 if e[0]==0x30 => Ecdsa` survives and is equivalent, since `Ecdsa(b)` and `SchnorrExplicit(b)` share `sighash()` and both count as a signature. No defect.
- **Fix:** none.
- **Status:** `deferred-minor`. **Owning phase:** none, ownerless residue.

### `fixa-wd-equivalent-mutants-4f-ctx` — whole-diff s2 N2: two further equivalent mutants

- **Surfaced:** 2026-11-02 FIX-A whole-diff s2 (N2), `design/agent-reports/whole-diff-fix-a-s2.md`.
- **Location:** `script_sig_pushes` OP_1NEGATE arm (pushed value `0x81` vs empty); `satisfaction_elements` (`ctx_scriptpath_len1only`).
- **Failure scenario:** both mutants are equivalent for every shape the rows can build: neither value is signature-shaped in the Ecdsa context. No defect.
- **Fix:** none.
- **Status:** `deferred-minor`. **Owning phase:** none, ownerless residue.

### `fixc-elided-prefix-source-nonascii` — Option (c) can pick a later non-ASCII full line as prefix source

- **Surfaced:** 2026-11-02 FIX review r1 (FIX-C), M1.
- **Location / scenario / fix (review text, verbatim):** The option (c) selection can pick a later `mt1` line with non-ASCII characters past byte 11 as the prefix source. This fails closed: the restored lines do not decode, so it refuses. It needs two unusual conditions: (1) non-ASCII damage on the first line inside its first 11 bytes, and (2) a second full line with damage of its own. It is not a wrong result.
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).

### `fixc-gate-step11-skips-alone` — Gate step 11 cannot run in a lone mt worktree

- **Surfaced:** 2026-11-02 FIX review r1 (FIX-C), M2.
- **Location / scenario / fix (review text, verbatim):** §5 step 11 cannot run as printed in a lone mt worktree. It prints "SKIP: ../mnemonic-engrave not found; set MT_SPEC_SOURCE", so the Q0 mismatch the step expects is never observed. The step should name `MT_SPEC_SOURCE=<engrave checkout>/design/SPEC_mt_v0_1.md`, or say a SKIP is acceptable. It fails closed (SKIP, not a false ok). ## Nits
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).

### `fixc-doc-anchor-quote-wraps` — Section 1 anchor quote spans a spec line wrap

- **Surfaced:** 2026-11-02 FIX review r1 (FIX-C), N1.
- **Location / scenario / fix (review text, verbatim):** The §1 anchor quote spans a line wrap in the spec. A literal grep for it misses, though a careful reader finds it.
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).

### `fixc-row-10c-needed-filter-loose` — Row 10c needed filter is loose

- **Surfaced:** 2026-11-02 FIX review r1 (FIX-C), N2.
- **Location / scenario / fix (review text, verbatim):** Row 10c's `needed` filter has the same loose pattern as the one I1 fixes. It passes only because 10c has no duplicate input. Use `contains(" needed ")` there too.
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).

### `fixc-doc-n-undefined` — Section 2.1 does not say how n is computed

- **Surfaced:** 2026-11-02 FIX review r1 (FIX-C), N3.
- **Location / scenario / fix (review text, verbatim):** §2.1 does not say how to compute `n`, the count of elided lines. It can be inferred from the restore loop.
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).

### `fixc-doc-short-mt1-first-line` — Short mt1 first line is skipped as prefix source, undocumented

- **Surfaced:** 2026-11-02 FIX review r1 (FIX-C), N4.
- **Location / scenario / fix (review text, verbatim):** An `mt1` first line shorter than 11 bytes is now skipped as a prefix source. That is correct, but the doc should say so.
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).

### `fixc-doc-correction-warnings-placement` — Placement wording for correction_warnings

- **Surfaced:** 2026-11-02 FIX review r1 (FIX-C), N5.
- **Location / scenario / fix (review text, verbatim):** "Add one function next to `margin_report`" (§2.4) can be read as "between `margin_report`'s doc comment and its `fn`". Say "above `margin_report`'s doc comment".
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).

### `fixc-doc-format-not-fmt-clean` — Section 2.4 format! fails cargo fmt as printed

- **Surfaced:** 2026-11-02 FIX review r1 (FIX-C), N6.
- **Location / scenario / fix (review text, verbatim):** §2.4's `format!` with an inline `if` fails `cargo fmt --check` as printed. `cargo fmt` fixes it; the doc could say to run `cargo fmt` before step 2.
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).

### `fixc-full-len-is-bytes` — Existing "only {} characters" message counts bytes

- **Surfaced:** 2026-11-02 FIX review r1 (FIX-C), N7.
- **Location / scenario / fix (review text, verbatim):** The existing "only {} characters" message counts with `full.len()`, which is a byte count, not a character count. This predates the fix and is outside its scope.
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).

### `fixc-10e-literal-pin` — bughunt_mt_10e does not pin that other characters stay literal

- **Surfaced:** 2026-11-02 whole-diff review (FIX-C), M1 (`design/agent-reports/whole-diff-fix-c.md` lines 30-39, exact fix text there).
- **Location / scenario / fix:** Mutants `report.rs:443:22` (guard to `true`) and `:443:33` (`<` to `<=`) survive because the test never checks a non-control character renders as itself. The fix text adds a literal space to the warning and an `out.contains(...)` assertion; the reviewer ran it: real code PASS, both mutants FAIL.
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).

### `fixc-spec-10-10b-literal-clause` — Spec §10.10b leaves "anything else is literal" to the FIX doc

- **Surfaced:** 2026-11-02 whole-diff review (FIX-C), N2.
- **Location / scenario / fix:** Optional one-clause addition to spec §10.10b; not needed once `fixc-10e-literal-pin` is folded. (N1 was a no-change note.)
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).

### `fixd-r5-unrowed-cases` — R5's trailing-text, array, non-object-txindex, null/1 cases have no rows

- **Surfaced:** 2026-11-02 FIX review r1 (FIX-D), M2 (`design/agent-reports/fix-review-r1-d.md`).
- **Location / scenario / fix (review text, verbatim):** R5's trailing-text, top-level-array, non-object-txindex and `null`/`1` cases have no rows. They hold only because the doc prescribes `from_str`, and the probes above give UNKNOWN for each. A wrong PENDING needs two unusual conditions: a builder who deviates to a streaming or first-document parse, and a node that appends text after valid JSON.
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).

### `fixd-redundant-trim` — Second trim() before from_str is redundant

- **Surfaced:** 2026-11-02 FIX review r1 (FIX-D), N1 (`design/agent-reports/fix-review-r1-d.md`).
- **Location / scenario / fix (review text, verbatim):** §6 step 2 has `from_str::<Value>(reply.trim())`, but `Node::call` already trims, so the second `trim()` is redundant. It is harmless.
- **Status:** deferred-minor.
- **Owning phase:** none (ownerless residue).
- [mt18-null-claimed-overflow-untested] status=open grade=M kind=test owner=none filed=2026-11-22 src=coordinator/agent-reports/review-mt18-merge-fix.md#m1 :: report.rs:275 Null-with-claimed input-sum overflow has no test (only :248 pinned); add a node stub answering null with E8_PSBT and assert FEE UNKNOWN.
- [mt-encode-silent-unknown-parent] status=open grade=M kind=funds owner=none filed=2026-11-22 src=coordinator/agent-reports/review-mt17-s1.md#m-1 :: encode proceeds with no node warning when an input is null and its parent reads NotFound without a synced -txindex (txindex off; by the code also a building index below the parent's block), while inspect on the same plate says UNKNOWN; seen on Core 31.1 regtest, txindex off, with a mined and a scrap plate (exit 0, strings, no node W-text; pre-existing, N9 "unchanged").
- [mt-encode-two-node-snapshots] status=open grade=M kind=funds owner=none filed=2026-11-22 src=coordinator/agent-reports/review-mt17-s1.md#m-2 :: encode asks getindexinfo and the own/parent questions twice (main.rs decision, then Report::build); when the index finishes between them one run prints W6 and exits 0 with strings while its stdout report says DEAD (seen on Core 31.1 during a txindex build); take one snapshot and pass it to both.
- [mt-w2-startup-hint] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/review-mt17-s1.md#m-3 :: W2's hint at blocks.rs:441 "(one that is still starting up refuses calls)" names a cause that cannot produce W2: a node in warm-up fails getblockcount, so Node::find returns None and the no-node warning prints instead; reached W2 on Core 31.1 via -rpcwhitelist (getrawtransaction -> HTTP 403, exit 1).
- [mt-raw-warning-node-reachable] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/review-mt17-s1.md#m-4 :: the RAW TRANSACTION warning says "re-run with a node reachable so mt can fetch them" in runs where a node WAS reachable and every input read null or the own tx read confirmed (Core 31.1, plates T/Tp/T2/Tp2); re-running as told changes nothing (pre-existing text, outside the #17 diff).
- [mt-spec-q5-parenthetical-wrap] status=open grade=N kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-mt17-s1.md#n-1 :: SPEC §12 Q5 note (SPEC_mt_v0_1.md:3959-3960): the builder's parenthetical is unwrapped (119 columns) and follows "stands as written" although rule 5 was amended; reword to "§8.5's refusal stands, with rule 5 now also needing ...".
- [mt-race-own-mined-after-ask] status=open grade=N kind=funds owner=none filed=2026-11-22 src=coordinator/agent-reports/review-mt17-s1.md#n-2 :: own tx mined between its "not found" (synced index) and the input's gettxout still reads DEAD/§8.5 (r2 N-2 residual, architect-accepted); a re-ask of the own question after any DEAD verdict closes it for one more RPC.
- [mt-elided-length-refusal-restored-counts] status=open grade=M kind=ux owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r3.md#m5 :: The section 1.1e wrong-length refusal prints restored-string counts (string 3: 86 characters (expected 87)) for an elided plate whose engraved length is 75 (encode CUT now prints 76); delta correct, absolute numbers not the plate's.
- [mt-prefix-fix-provenance-row] status=open grade=M kind=docs owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r3.md#m6 :: FIX spec re-sync (build step 6) must also update the design/SPEC_mt_v0_1.md source-commit row of design/PROVENANCE.md, which scripts/check-provenance.sh reads; the FIX never says so.
- [mt-prefix-fix-duplicate-copy-row] status=open grade=M kind=test owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r3.md#m7 :: No RED row pins the E1 duplicate sentence (full and elided copy of one chunk, CORRECTION rows count the kept copy's line); a header-index tag passes all 29 rows.
- [mt-prefix-fix-spec-wording-each-chunk] status=open grade=N kind=docs owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r3.md#n4 :: Spec delta edit 2 says each chunk's one row prints under the string line; it is one row per corrected prefix symbol in total, not per chunk.
- [mt-fallback-prefix-spends-budget] status=open grade=M kind=input owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r2.md#m1 :: when the only full mt1 plate is unreadable, its typed prefix typos still spend every elided chunk's repair budget; a chunk with 4 repairs of its own refuses string N could not be read though its plate is in budget.
- [mt-limit-paragraph-inherited-symbol] status=open grade=M kind=ux owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r2.md#m2 :: the correction-limit paragraph tells the holder to re-cut an elided plate whose 4th counted symbol is the inherited prefix typo of the unreadable full plate.
- [mt-prefix-fix-multi-symbol-rows] status=open grade=M kind=test owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r2.md#m3 :: No RED row pins the multi-symbol, mixed or at-limit forms of the Q3 block (two inherited symbols under one string line; an own repair beside an inherited one; the correction-limit paragraph placement); suggested rows 30-31 on inputs A4/A5/A3 so a builder that filters all of a chunk's rows passes none of them.
- [mt-unreadable-reason-restored-offset] status=open grade=M kind=ux owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r2.md#m4 :: UNREADABLE STRING reason and its --json warning print the restored-string data-part offset for a character on an elided plate (offset 12 for plate character 5).
- [mt-prefix-fix-inspect-json-control] status=open grade=N kind=test owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r2.md#n1 :: No inspect --json control row for input A; ruling (d) covers both verbs but only decode is pinned; add row 29b with the same eight-element warnings array.
- [mt-prefix-fix-labels-ambiguous] status=open grade=N kind=docs owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r2.md#n2 :: Carried from r1 N2: the labels the FIX-C order and step 3 of read are ambiguous; name FIX_bughunt_mt_c.md section 2.1 and the parse-or-autocorrect block of read (read_strings.rs :128-160).
- [mt-prefix-fix-anchor-off-by-two] status=open grade=N kind=docs owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r2.md#n3 :: FIX doc :117 anchor read_strings.rs:531-535 is off by two; the let full = ...or_else(...) expression is :533-536.
- [mt-unreadable-text-complete-without-it] status=open grade=N kind=docs owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r2.md#checks :: UNREADABLE STRING says the set is complete WITHOUT the string even when that string supplied the prefix for the elided plates.
- [mt20-m1] status=open grade=M kind=test owner=none filed=2026-11-22 src=C:agent-reports/review-mt20-s1.md#minor repo=mt :: No row separates trim_end_matches('=') from stopping at the first '=' when the text after it fills the length (padded PSBT base64 with its '==' replaced by '=A'); add bh1119_mt_i2_encode_refuses_equals_before_end_with_matching_length plus the short-padding and spurious/excess-padding rows from /scratch/cache/rv-mt20-new_rows.rs (GREEN on head, RED on the planted mutants).
- [mt20-m2] status=open grade=M kind=test owner=none filed=2026-11-22 src=C:agent-reports/review-mt20-s1.md#minor repo=mt :: refused() in the bh1119 input-parsing rows asserts !r.ok, not exit code 1; the only exit path is ExitCode::FAILURE in main.rs run(), outside the PR diff, so no plant in the diff reaches it (noted only).
- [mt20-n1] status=open grade=N kind=ux owner=none filed=2026-11-22 src=C:agent-reports/review-mt20-s1.md#nit repo=mt :: The two PSBT/transaction refusals print the 0644 bearer-file WARNING before the REFUSED block when the fixture file is mode 0644 (existing behaviour, not a defect of PR #20; rows use tempfiles).
- [mt-change-to-source-not-flagged] status=open grade=M kind=funds owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B030.md :: an output paying back to an input's own scriptPubKey (change to the source wallet, unreachable by the plate's premise) is not detected or shown (blocks.rs:214-221,281); product point open on whether mt flags it.
- [mt-spec-payload-lifecycle-missing] status=open grade=M kind=docs owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B030.md :: the mt spec threat model starts at the finished plate; no payload lifecycle or revocation story for a pre-signed transaction (S-16, NOT FIXED in R0 round 1).
- [mt-no-dust-warning-low-fee-remedies] status=open grade=M kind=funds owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B031.md :: mt has no dust-output warning, and the low-fee warning (validate.rs:320) names only future remedies (CPFP, miner submission), never re-signing at a higher fee now or the parent fee and vsize that CPFP needs; fails at broadcast.
- [mt-read-correction-lowercase] status=open grade=N kind=ux owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B031.md :: the mt read correction report prints "read X, corrected to Y" in lowercase (symbol_char, main.rs:1222) while engraved plates are uppercase.
- [mt-legend-empty-from-to] status=open grade=M kind=ux owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B043.md :: --from "" (and --to "") is Some(""), so the legend prints "FROM WALLET " with no NOT SUPPLIED marker and drops the mandatory explanation (blocks.rs legend, no is_empty check).
- [decode-prefix-after-bch-correction] status=closed@3923ad6 grade=I kind=ux owner=none filed=2026-11-02 :: Wrong printed prefix after BCH correction (mt#19, merge 14ba6f7) (2026-11-23: closed, GONE at 3923ad6; security sweep step 3 grade).
- [mt-codec-decode-plan-check] status=owed-to-build grade=I kind=input owner=fix-mt-decode-strictness filed=2026-11-23 src=design/FIX_bh1119_mt_decode_strictness.md :: mt_codec::decode accepts a BCH-valid set whose chunk sizes are not §3b's split and returns order-dependent bytes with Ok (bh-mt-I18); mt decode/verify/inspect exit 0 on such a set.
- [mt-codec-error-variant-semver] status=open grade=N kind=tooling owner=none filed=2026-11-23 src=design/FIX_bh1119_mt_decode_strictness.md refs=mt-codec-decode-plan-check :: The new Error::ChunkLengthMismatch is breaking on the 0.X axis; the release bumps mt-codec and mnemonic-engrave's mt-codec pin picks up the refusal at its next bump (crates/me-cli/src/sysw/mt.rs:163, :240).
- [mt-codec-pad-over-4-bits] status=open grade=M kind=input owner=none filed=2026-11-23 src=coordinator/agent-reports/review-fix-bh-mt-decode-strictness-r1.md refs=mt-codec-decode-plan-check :: decode_chunk accepts a chunk whose trailing incomplete group is 5-7 bits (an extra pad symbol; probe: 1 byte in 3 body symbols -> Ok([165])); BIP-93 L224 says MUST be 4 bits or less and SPEC_mt_v0_1.md:3678-3681 pads only to the next 5-bit boundary; bytes stay correct, so a canonical-length refusal or a T18-style accept ruling is owed.
- [mt-cli-explain-failure-misattributes] status=open grade=M kind=ux owner=none filed=2026-11-23 src=coordinator/agent-reports/review-fix-bh-mt-decode-strictness-r1.md refs=mt-codec-decode-plan-check :: explain_failure (crates/mt-cli/src/main.rs:1881-2017) appends the "typed one plate twice and skipped another — that single slip produces exactly this" hint to every set-level error when any index is duplicated, and puts the unreadable-string branch ahead of the codec error; for ChunkLengthMismatch (and SetIdMismatch, ContentIdMismatch) on a complete set kept with §1.8 second copies, both name a cause that cannot produce the error.
- [mt-codec-decode-plan-check] status=closed@565a78c grade=I kind=input owner=fix-mt-decode-strictness filed=2026-11-23 src=design/FIX_bh1119_mt_decode_strictness.md :: mt_codec::decode accepts a BCH-valid set whose chunk sizes are not §3b's split and returns order-dependent bytes with Ok (bh-mt-I18); mt decode/verify/inspect exit 0 on such a set (2026-11-24: closed, fixed by mt#21 merge 565a78c).
- [mt-codec-decode-guard-untested] status=open grade=M kind=test owner=none filed=2026-11-23 src=coordinator/agent-reports/review-mt21.md#m1 refs=mt-codec-decode-plan-check :: pipeline::decode's "no non-final chunk read" guard has no test (review-mt21 F4); add r11.
- [alpha-ci-m1-mt] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m1 repo=mt :: concurrency group text deviates from the ruling's ${{ github.workflow }}-${{ github.ref }}; many groups use github.run_id so they never cancel on a re-push (harmless; rw/mr/tk push-vs-schedule cases were fixed under I2).
- [alpha-ci-m3-mt] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m3 repo=mt :: no cron in mt (nightly cron table not matched; no slow job there); confirm intended.
- [alpha-ci-m6-mt] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m6 repo=mt :: bitcoind-differential, cross-tool and fuzz workflows on a default-branch push start a run whose every job is skipped (cosmetic run noise).
- [alpha-ci-m6-mt] status=wontfix@stale-recon-1124 grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m6 repo=mt :: bitcoind-differential, cross-tool and fuzz workflows on a default-branch push start a run whose every job is skipped (cosmetic run noise). (2026-11-24: stale, misfiled against mt: origin/main .github/workflows holds only ci.yml and release.yml, no such workflow exists.)
- [alpha-ci-m3-mt] status=wontfix@architect-followups-decisions-1124 grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m3 repo=mt :: no cron in mt (nightly cron table not matched; no slow job there); confirm intended. (2026-11-24: intended: the alpha CI ruling adds a cron only where a gated slow job has none; mt ci.yml has one ubuntu job and no slow job)
- [alpha-ci-m1-mt] status=wontfix@architect-followups-decisions-1124 grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m1 repo=mt :: concurrency group text deviates from the ruling's ${{ github.workflow }}-${{ github.ref }}; many groups use github.run_id so they never cancel on a re-push (harmless; rw/mr/tk push-vs-schedule cases were fixed under I2). (2026-11-24: intended: the ruling keeps an existing concurrency group; mt's run_id group predates it (c2f123f) and never cancels a nightly run)
- [mt-codec-encode-txid-unchecked] status=open grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m1 repo=mt :: mt_codec::encode parses only the first 5 chars of txid_display (pipeline.rs:23-28); "+1234" -> Ok(4660). Require a full 64-hex txid.
- [mt-codec-encode5bit-panic] status=open grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m2 repo=mt :: bch::encode_5bit_to_string panics on a symbol > 31 (bch.rs:574-579) despite returning Result; reject out-of-range symbols. Sibling: mk-codec bch.rs:564.
- [mt-fee-qualifier-mixed] status=open grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m3 repo=mt :: Mixed-provenance fee prints "(CLAIMED — no input value verified)" though one input is TXID-BOUND (report.rs:465-470); say "at least one input value unverified".
- [mt-sighash-refusal-reason] status=open grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m4 repo=mt :: The non-ALL sighash refusal says every flag leaves outputs UNBOUND (validate.rs:1619-1626); false for 0x81 ALL|ANYONECANPAY. Keep the refusal, state each flag's real commitment.
- [mt-grouping-options-inconsistent] status=open grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m5 refs=bh-mt-i9 repo=mt :: --group-size 0 is a silent no-op (main.rs:957-965); separator_guard refuses an unused --separator - (main.rs:418). Reject 0; guard the separator only when grouping uses it. Root: FIX-H.
- [mt-legend-blank-ids] status=open grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m6 repo=mt :: --from '' / --to '' print a blank id in the suggested legend with no NOT SUPPLIED marker (blocks.rs:198-205,220-233); refuse or normalise blank values.
- [mt-legend-to-label-dropped] status=open grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m7 repo=mt :: --to X --to-label Y drops Y silently (blocks.rs:220 to.or(to_label)); refuse the pair or render both.
- [mt-fish-harness-vendor-hooks] status=open grade=M kind=test owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m8 repo=mt :: history_purge.rs:341-356 runs fish -i with vendor conf.d hooks enabled; a mise hook stalls it into the 30 s timeout (tests go red). Disable startup config in the isolated pty.
- [mt-readme-qr-deferred] status=closed@doc-audit-1128 grade=N kind=docs owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#n1 repo=mt :: README.md:91 says "nothing QR-shaped. Deferred." but mt encode --qr emits a tx: record; update the text. Closed: README now says `--qr` prints the `tx:` record and no QR image.
- [bh1119-mt-fix-h-arg-intake] status=closed@57c0a7e4 grade=I kind=input owner=fix-mt-arg-intake filed=2026-11-22 src=design/FIX_bh1119_mt_arg_intake.md :: closed by the GREEN commit 8c5a456 (PR #26).
- [mt-argv-material-with-dash-silent] status=open grade=M kind=input owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt21-r1.md#m1 :: all four verbs: --allow-argv-secret material plus the positional - reads the argv material and ignores stdin at exit 0 with no notice (measured encode/decode/verify/inspect at 90a8db9); product choice: refuse like T13's D1 or warn like argv_material_unused_warning.
- [mt-u1-remedy-text-args] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt21-r1.md#m2 :: U1's remedy covers only an existing file name; a non-UTF-8 --to-label/--input-value (Latin-1 terminal) or a --out path to be created gets no usable advice; add a retype-in-UTF-8 branch.
- [mt-t1-remedy-raw-tx-inspect] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt21-r1.md#m3 :: T1 on inspect's raw-transaction subject: mechanism says it compares "the set" and the remedy points at mt verify, which refuses a raw transaction (this input is not an mt1 set); name the strings input in the remedy.
- [mt-u1-before-argv-guard-no-purge] status=open grade=M kind=secret owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt21-r1.md#m4 :: U1 runs before command_line_guard, so bearer material on argv next to a non-UTF-8 argument gets U1 and no §8.2f purge recipe on that run; the recipe appears only if the holder re-runs with the same material.
- [mt-argv-grouped-elided-leak] status=closed@772d7cb grade=C kind=secret owner=none filed=2026-11-28 src=/mnt/project-files/repair-move/review-plan-r1-opus.md#c2 :: §8.2f's classifier trimmed once and required `mt1` + 37 bech32, so a GROUPED mt1 string quoted as one argument (`mt repair "mt1p 9h8j …"`, as encode --group-size prints it) and an ELIDED chunk (--elide-prefix strings 2..n, no `mt1`) reached clap, which echoed the whole bearer string at exit 64 on every verb (also as `--in <x>`, whose "cannot read" refusal echoed it); --allow-argv-secret could not admit them. Fixed: validate::argv_carrier classifies each raw token after the reader's normalisation (whitespace and `-` removed, lowercased, a --flag=value value on its own, split at each mt1, `1` misread as l/i), and recognises an elided chunk as 37+ symbols, all bech32, not all hex; argv_intake admits exactly those tokens. Spec: mnemonic-engrave SPEC_mt §8.2f (1d6b210), passage copied here. Rows: grouped_and_elided_mt1_on_argv_is_refused_and_never_echoed, the_argv_override_admits_grouped_and_elided_strings, values_that_are_not_an_mt1_chunk_are_not_refused_as_one, c2_* unit rows in validate.rs. Reopened 2026-11-29 and SUCCEEDED by mt-argv-reader-spellings-leak: the closure claimed "every spelling", and the L1 review measured one confusable, wrapping or trailing punctuation, format characters, typographic dashes, `in=` and odd hex still echoed.
- [mt-argv-reader-spellings-leak] status=closed@3d50637 grade=C kind=secret owner=none filed=2026-11-29 src=/mnt/project-files/repair-move/review-diff-l1-r1-opus.md#c1 :: successor of mt-argv-grouped-elided-leak. One confusable the reader autocorrects (`o` for `0`, `1`/`i` for `l`, `b`), quotes/backticks/brackets around a string, a trailing `.`/`,`, `S,S`, U+200B/U+FEFF, groups split by U+2011/U+2013 or by `.`/`/`/`_`/`:`, `in=S`, an elided chunk with an `o`, odd-length or quoted hex, and a stray quote before a PSBT each reached clap, which echoed the whole bearer string at exit 64 (also under --allow-argv-secret). Fixed: (1) cli::clap_error_text replaces every clap error that carries a value with mt's own exit-64 text naming position, length and option (purge recipe at 16+ characters; a mistyped option is still named; --help/--version and value-free kinds unchanged; unknown kinds fail closed); (2) validate::argv_carrier drops format characters and the dash family, trims edge punctuation (per piece), accepts the reader's confusables (at most 4 per piece) after an mt1 prefix, reads name=value, takes odd-length hex; the elided arm stays strict and now requires a chunk's layout (I2). Spec: mnemonic-engrave SPEC_mt §8.2f (88e826f), passage copied here. Rows: reader_spellings_on_argv_are_refused_and_never_echoed, unclassified_bearer_spellings_reach_clap_and_are_never_echoed, clap_never_prints_an_argv_value, values_that_are_not_an_mt1_chunk_are_not_refused_as_one (prose), l1_the_binary_refuses_exactly_what_the_classifier_names, c1_*/i2_* unit rows in validate.rs. Widened 2026-11-29 by review r2 (review-diff-l1-r2-opus.md I-1, I-2): mt's own refusals and warnings printed an unclassified --in/--out/--separator/--transaction/--bitcoin-cli value whole, so validate::dense_name now names any typed value with 37+ letters and digits by position and length (purge recipe in a refusal, and before the --out failure line); and a confusable mt1 piece must be laid out as a string, so mt1-/mtl- file names and labels are not refused (the unbroken residual is stated in §8.2f). Rows: unclassified_bearer_flag_values_are_never_echoed, clap_text_keeps_what_mt_defines_and_names_nothing_typed, i1r2_*/i2r2_* unit rows. Review r3 (review-diff-l1-r3-sonnet.md I-1): --input-value printed its value, index and amount whole; routed through dense_name, and the legend fields through validate::shown_label. Rows: the --input-value and legend placements of unclassified_bearer_flag_values_are_never_echoed, i1r3_* unit row.
- [mt-argv-unquoted-groups] status=open grade=M kind=secret owner=none filed=2026-11-28 src=mt-argv-grouped-elided-leak :: a grouped string typed UNQUOTED (`mt repair mt1p 9h8j qq9q …`) is one argv token per group, so §8.2f judges each group on its own and fires only on a group of 37+ symbols; below that the set sits in shell history with no refusal. Corrected 2026-11-29 (L1 review r1 M4): the groups are whatever size the operator split at, not 4 (`mt repair mt1p8dpxqq8qq9eh dgpydwehxr77hcne 7fycxrlx2hzpaqs8` made clap echo the 16-symbol `dgpydwehxr77hcne`; a 3-way split echoed 30; `--group-size 36` gives 36). Since mt-argv-reader-spellings-leak clap no longer echoes any argument value: the stray group is named by position and length, with the purge recipe from 16 characters, so what is left is the missing refusal, not an echo. Recognising it needs a rule over runs of tokens (mr's jfm_repair_unquoted_groups_named is the sibling precedent); product choice open.
- [mt-cr-separator-terminal-display] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt21-r1.md#m5 :: T20 admits \r, \v, \f, U+0085, U+2028 as --separator; on a terminal \r overwrites each group so the visible line is not the string, and an engraver copying the screen cuts a wrong plate; product question whether encode warns on non-space/tab separators.
- [mt-gate-pins-stale-fix-h] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-mt26.md#m1 :: design/FIX_bh1119_mt_arg_intake/gate.sh pins 424/59/59 are false on the merged head (545/84/84); update lines 31, 39, 42 and the FIX doc prose.
- [mt-out-flush-check-unpinned] status=open grade=M kind=test owner=none filed=2026-11-25 src=coordinator/agent-reports/whole-diff-mt29.md#m1 :: out.rs:25-33 (stdout_write): the flush check cannot be made to fail by any row (every mt stdout write ends in a newline, std's stdout is a LineWriter, so write_all already reports the error; plant of dropping the flush stays 34/34 green). Fix wording: add to FIX/out.rs a comment line "flush is defence for a write without a trailing newline; no verb has one, so no row can fail on it", or a unit test in out.rs driving the same write_all().and_then(flush) expression through a Write impl whose flush errors.
- [mt-fix-gate-header-stale-counts] status=open grade=N kind=docs owner=none filed=2026-11-25 src=coordinator/agent-reports/whole-diff-mt29.md#n1 :: design/FIX_bh1119_mt_output_writes/gate.sh header (lines 17-19) says "base 3993d0c (523 tests, 67 refusal tests over 18 ruled refusals)"; the actual base dc9af9f1 is 551 / 84. The totals in the gate body (585, 93, 19) are correct.
- [mt-validate-redirect-wording] status=open grade=N kind=docs owner=none filed=2026-11-25 src=coordinator/agent-reports/whole-diff-mt29.md#n2 :: validate.rs mechanism text for the stdout case says "A > redirect empties that file"; for a >> redirect (rows i4_*_stdout_appends_to_in) nothing was emptied. The text is the FIX's ruled wording, so this is a wording point for the architect only.
- [mt-engrave-port-output-writes-spec] status=open grade=M kind=docs owner=none filed=2026-11-25 src=coordinator/agent-reports/build-fix-bh-mt12-1124.md :: port the mt output-writes spec deltas (FIX design/FIX_bh1119_mt_output_writes.md, PR #29) to mnemonic-engrave's copy of SPEC_mt_v0_1.md

### `exit-rs-to-mnemonic-io-lib` — replace `src/exit.rs` with mnemonic-io-lib's `exit` module

- **Surfaced:** 2026-11-26, exit-code spec rev 5 implementation (decision 4).
- **What:** `crates/mt-cli/src/exit.rs` is a local copy of the constants, the
  `Exit` bit-set and the R11 legend. mt takes mnemonic-io-lib from crates.io,
  and 0.1.3 does not carry `exit`. Once 0.1.4 (or later) is published with it,
  replace the module with the library's and move the pinning unit test with it.
- **Watch:** the final review (M9) suggests the library also grow
  `exit::add(code, bits)` and `Bits::from_code`; mt's absorbing `BitOr` would
  then become a call to `add`.
- **Companion:** mnemonic-engrave `design/FOLLOWUPS.md` (the io-lib publish).
- **Status:** owed-to-build, blocked on the publish.

### `mt-offline-switch` — no offline switch when `bitcoin-cli` is on `PATH` (resolved)

- **Surfaced:** 2026-11-26, exit-code review I2 and the coordinator's R9 ruling.
- **What:** a named `--bitcoin-cli` that is missing is now 32, so pointing it
  at nothing is no longer a way to go offline. Offline is "no `bitcoin-cli` at
  all". An operator whose `bitcoin-cli` is on `PATH` (possibly configured for a
  remote node) has no way to keep mt from sending it the transaction's txids,
  short of editing `PATH`. The opposite need is met: `--bitcoin-cli
  bitcoin-cli` makes the node required (32 on failure).
- **Options:** `mt --offline`, or `--bitcoin-cli none`. Either is a flag change:
  toolkit manual, GUI mirror, help, and the exit-code spec §7d move with it.
- **Ruling:** Brian, 2026-11-26: add `mt --offline`. mt then runs no
  `bitcoin-cli`, even one on `PATH`, says the chain was not checked and exits
  as with no node. `--offline` with `--bitcoin-cli` is 64; `verify --offline`
  is 64 (parity with `verify --bitcoin-cli`).
- **Status:** resolved in mt-cli (this branch). Owed elsewhere: the toolkit
  manual's mt chapter, the normative SPEC_mt in mnemonic-engrave, and the
  exit-code spec's §2b/§7d/R9 text (engrave). mnemonic-gui has no mt schema
  mirror to move.

### `spec-mt-resync-exit-codes` — re-sync SPEC_mt's exit-code text with mnemonic-engrave

- **Surfaced:** 2026-11-26, final review I2.
- **What:** `design/SPEC_mt_v0_1.md` here and the normative copy in
  mnemonic-engrave diverge both ways on exit codes. Engrave has (b1)'s
  default-on-PATH-failing sentence and §10 item 10's full code list (with a
  false "mt verify against a node" sentence being corrected there). This copy
  has the write-failure "adds 32" text, the §10.10 64 lines and the §6a offline
  paragraph, which engrave lacks.
- **Do:** after engrave's fix lands, merge its (b1) and §10 item 10 here; port
  this copy's exit-code text back to engrave.
- **Status:** owed-to-build.

### `exit-codes-open-nits` — closed stdin is 2 (open); a discarded damaged duplicate is 16 (resolved)

- **Surfaced:** 2026-11-26, exit-code review N3 and N5 (left unfolded).
- **Closed stdin (N3):** `mt decode <&-` reads as empty input, so 2 (decision 3).
  A missing fd 0 is arguably §3 test 2 ("missing from the system", 32). Left at 2.
- **Discarded duplicate (N5):** when a set holds two copies of a chunk, mt keeps
  the clean one and discards the damaged one, so no correction is used and the
  code is 0 (R6, "used"). mt still prints "DISCARDED the copy needing … it is
  the one to re-cut", and 16's action is "re-engrave". Journey C's
  `drawer-scrap` names an unreadable plate and exits 0 too.
- **Ruling (N5):** Brian, 2026-11-26: 16 is set whenever mt tells the operator
  to re-engrave a plate, so the damaged discarded copy is 16; two clean copies
  stay 0. Resolved in mt-cli (this branch); `scripts/journeys.sh` Journey C's
  `drawer.txt` now asserts 16. **Not changed:** `drawer-scrap`'s unreadable
  string stays 0. Its notice is conditional ("Do not discard the plate on this
  message alone ... if it is one of THESE, re-cut it"): mt cannot tell which
  chunk the string was or whether it belongs to the set, so it does not tell
  the operator to re-engrave it. Brian confirmed this on 2026-11-26 ("Keep 0
  (conditional advice)"); Journey C's `drawer-scrap` step pins the 0.
- **Status:** N3 open, needs a ruling from Brian; N5 resolved (exit-code spec
  rev 6 items 9, 20).
- [mt-spec-copy-diverged] status=closed@37af1ce grade=I kind=design owner=none filed=2026-11-28 src=doc-audit-2026-11-28/audit-mt-me-gui-forks.md#T1 repo=mt,me :: design/SPEC_mt_v0_1.md was edited in mt (323daa9, eadeef9, bebedc7, ea37b65, c3b4012) and not in mnemonic-engrave first; check-provenance.sh prints DRIFTED (211+/22- lines against me origin/master 80dfaeb6). Decide the direction, bring mnemonic-engrave's normative copy up to date, then re-sync and update the PROVENANCE.md source-commit row. Includes mt-engrave-port-output-writes-spec.
- [mt-t2-ms1-scan-forms] status=open grade=M kind=secret owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-r1.md#m1 :: T2 fix (validate.rs:1741-1750): after a valid mt1 set, ms1 in written forms still passes verify/decode/inspect at exit 0 ("ms1 <body>" with a space, quoted/JSON, "seed:ms1" with no space, hyphen-grouped, BOM/NBSP prefix, one body typo); nothing past the codex32 header is printed (policy gap, not a leak). Match ms1 at any non-alphanumeric boundary followed by bech32 runs allowing space and '-' separators, or rename "anywhere".
- [mt-t1-legend-counts-from] status=open grade=M kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-r1.md#m2 :: the engraved RELATIVE LOCK line does not say the lock counts from the confirmation of the input's coin; only the stderr row says so.
- [mt-t1-legend-width] status=open grade=M kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-r1.md#m3 :: the RELATIVE LOCK line is 37 chars (up to ~41 for seconds) against the spec's 35-char legend field; re-measure the plate field or shorten the spelling.
- [mt-spec-copy-drift-engrave] status=closed@37af1ce grade=M kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-r1.md#m4 :: pre-existing: this repo's SPEC_mt_v0_1.md and mnemonic-engrave's differ by ~263 diff lines outside the T1 hunk, including text the engrave owner lacks; full re-sync owed (engrave is normative).
- [mt-t1-coinbase-per-input] status=open grade=N kind=code owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-r1.md#n1 :: coinbase exemption is applied per input rather than per transaction.
- [mt-t1-json-legend-shape] status=open grade=N kind=api owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-r1.md#n2 :: --json legend can now contain \n, and the relative entry's unit key switches between blocks and seconds.
- [mt-t2-base64-false-refusal] status=open grade=N kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-r1.md#n3 :: ~1 in a million wrapped base64 PSBTs can be falsely refused by the ms1 scan (fails closed).
- [mt-t1-inspect-doc-comment] status=open grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-r1.md#n4 :: tests/inspect.rs:88-91 doc comment still says relative locks live in OP_CSV.
- [mt-t1-time-lock-wording] status=open grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-r1.md#n5 :: "counted from the block that confirms" is approximate for 512-second time locks (median-time-past based).
- [mt-t1-nondiscriminating-row] status=open grade=N kind=test owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-r1.md#n6 :: the row added to the_row_uses_only_the_ruled_spellings passes on the base code too.
- [mt-t2-binary-psbt-no-echo-assert] status=open grade=N kind=test owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-r1.md#n7 :: the binary-PSBT control test does not assert that the secret is not echoed.
- [mt-verify-transaction-no-secret-guard] status=open grade=M kind=secret owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-r2.md#r2-m1 :: pre-existing: verify --transaction <file> (main.rs:1798-1818) sniffs the file without the §8.9 secret_guard; an ms1 file is refused under §8.2e with its first 8 bytes echoed (HRP, threshold, id; no payload). Call secret_guard before the sniff.
- [mt-t1-legend-width-wording] status=open grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-r2.md#r2-n1 :: mt-t1-legend-width says "shorten the spelling"; r1 said change the stated budget, and shortening pulls against mt-t1-legend-counts-from, which lengthens the line.
- [mt-t1-node-relative-answer] status=open grade=M kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-fable.md#f1 :: with a node, relative-lock rows ignore chain state (locktime.rs:312-325) while the no-node text and encode's warning promise a node answers "has the locktime passed?"; a relative-only tx with a node also lost its "current height N". Print the input coin's gettxout confirmations beside block locks and keep current height, or qualify the two texts for relative locks.
- [mt-t1-legend-group-inputs] status=open grade=M kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-fable.md#f2 :: one legend line per locked input repeats the same lock N times (5-UTXO sweep = 5 lines, ~185 chars to cut). Group equal locks (ON ALL INPUTS / ON INPUTS 0-4); decide with mt-t1-legend-counts-from before plates are cut with the per-input form.
- [mt-t1-json-relative-untested] status=open grade=M kind=test owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-fable.md#f3 :: the --json locktime.relative array and multi-line legend (report.rs:584-604, hand-built with format!) have no test; add an inspect --json test on a mixed blocks/seconds tx.
- [mt-t1-t2-unpinned-conditions] status=open grade=M kind=test owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-fable.md#f4 :: the bech32-charset clause in ms1_token_anywhere (validate.rs:1745-1748) and the coinbase skip (locktime.rs:141) have no test that fails if removed; add negative controls and a null-prevout row.
- [mt-t1-t2-changelog] status=open grade=M kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-fable.md#f5 :: no CHANGELOG mt-cli [Unreleased] entry for the new engraved legend spelling, --json key and wider ms1 refusal.
- [mt-t1-lock-methods-pub] status=open grade=N kind=code owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-fable.md#f6 :: Lock::legend/report_row/below_reference_warning stay pub (locktime.rs:219,267,284) though only correct via Locks; a later read_absolute(tx).legend() would reintroduce T1. Make them module-private.
- [mt-t1-report-row-width] status=open grade=N kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-fable.md#f7 :: the RELATIVE LOCK report row is 106 columns (locktime.rs:318-321) vs ~72 elsewhere.
- [mt-t1-dup-unit-arith] status=open grade=N kind=code owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-fable.md#f8 :: report.rs:594-598 recomputes value*512 that Relative::amount (locktime.rs:111) owns.
- [mt-t2-doc-head-check] status=open grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-fable.md#f9 :: ms1_token_anywhere doc (validate.rs:1732-1733) says the head check is "above" (it is below); explain why the looser 64-byte head rule still exists or fold it in with mt-t2-ms1-scan-forms.
- [mt-t1-from-lock-test-only] status=open grade=N kind=code owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-fable.md#f10 :: From<Lock> for Locks (locktime.rs:169-176) is test-only and silently claims no relative lock; gate it #[cfg(test)].
- [mt-spec-five-spellings-t2] status=open grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-fable.md#f11 :: SPEC_mt_v0_1.md still says "THESE FIVE ARE THE stderr REPORT'S SPELLINGS" after the amendment, and §8.9 does not record the whole-input ms1 scan or binary-PSBT exemption; fold into mt-spec-copy-drift-engrave.
- [mt-argv-guard-accept-warn] status=open grade=M kind=ux owner=after-w3 filed=2026-11-29 src=design/SPEC_repair_move.md#32 refs=toolkit-argv-guard-accept-warn repo=mnemonic-transaction :: mt's argv guard changes from refusing (8) a bearer string on argv (signed raw transaction, PSBT, mt1 string, mt1 prefix of any length) to accept + warn: used as given, normal output and exit code, stderr warning that never echoes the value plus the existing purge block (Brian 2026-11-29 Batch 5); in lockstep with the toolkit; the mt-7 unquoted group gets no join and a quote-the-set remedy line.
- [mt-argv-accept-warn] status=open grade=M kind=secret owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-me72-spec-r1-1130.md#i-1 refs=mt-argv-unquoted-groups repo=mt :: Brian 2026-11-29 Batch 5: mt's §8.2f guard moves from refuse (8) to accept and warn (normal output and exit, a warning that never echoes the value, the purge block and the `-`/`--in FILE` form), in lockstep with the toolkit's argv guard; closes the spec note SPEC_mt §8.2f "Accept and warn" (engrave) and decides the option-value case (I-5).
- [mt-legend-label-digit-rule] status=open grade=M kind=ux owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-me72-spec-r1-1130.md#i-3 repo=mt :: `shown_label` (validate.rs:1207) hides labels with a 16+ letter word ("internationalization"); the legend's TO line then prints "the --to-label value (argument 3, 56 characters)"; require a digit and a letter in the 16+ word (SPEC_mt §8.2f fold), RED rows the three `mt encode --to-label` commands in the report.
- [mt-allow-argv-option-value] status=open grade=M kind=input owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-me72-spec-r1-1130.md#i-5 repo=mt :: `--allow-argv-secret` strips a classified option value (`--in mt1strings…`) and clap then says "a value is required for '--in <PATH>' but none was supplied"; admit it as the option's value (SPEC_mt §8.2f fold).
- [mt-missing-value-empty-possible-values] status=open grade=M kind=ux owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-me72-spec-r1-1130.md#m-3 repo=mt :: a missing option value prints an empty "  [possible values: ]" line after clap's "a value is required" line (`mt repair --out`); print it only when the list is non-empty.
- [mt-legend-ragged-chunk-residual] status=open grade=M kind=secret owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-me72-spec-r1-1130.md#m-4 repo=mt :: the legend prints `--to`/`--to-label` holding an elided chunk in ragged groups under 16 symbols on stderr (SPEC_mt §8.2f stated residual), unfiled until now.
- [mt-purge-surface-override-before-verb] status=open grade=I kind=secret owner=none filed=2026-11-30 src=coordinator/agent-reports/pre-mt36-w3-1130.md#secret-i1 repo=mt :: refusal.rs Display builds the purge recipe as `{prog} {verb}` regardless of argv[1]; `mt --allow-argv-secret encode --in <dense path>` prints `sed '/\bmt encode\b/d'`, which matches nothing in that history line; use validate::purge_surface(prog, argv).
- [mt-argconflict-no-purge] status=open grade=M kind=secret owner=none filed=2026-11-30 src=coordinator/agent-reports/pre-mt36-w3-1130.md#m1 repo=mt :: clap ArgumentConflict ("cannot be used multiple times") passes through with no purge paragraph although a dense duplicated value is in history.
- [mt35-aarch64-musl-never-executed] status=open grade=M kind=tooling owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-mt35-1129.md#m1 repo=mt :: release.yml (~l.300): the aarch64-musl cross build is never executed or checked for static linking (only x86_64 gets the readelf check), so the aarch64 asset ships untested; inspect it by hand (`readelf -lW` on the downloaded artifact) on the first workflow_dispatch dry run.
- [mt35-readelf-pipefail-sigpipe] status=open grade=N kind=tooling owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-mt35-1129.md#m2 repo=mt :: release.yml l.301 `readelf -lW "$BIN" | grep -q` under `set -o pipefail` could report SIGPIPE (141) as "not matched"; replace with `readelf -lW "$BIN" > out; grep -q ... out` (latent only).
- [mt-help-lists-refused-flags] status=open grade=M kind=ux owner=after-w4 filed=2026-11-30 src=handoffs/project-handoff-1130b.md#g2 repo=mt :: mt --help lists flags that its verbs refuse. Show only the flags each verb accepts.
- [mt-argv-accept-warn] status=closed@52e6afb grade=M kind=secret owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-me72-spec-r1-1130.md#i-1 refs=mt-argv-unquoted-groups repo=mt :: Brian 2026-11-29 Batch 5: mt's §8.2f guard moves from refuse (8) to accept and warn (2026-12-01: shipped in 52e6afb, mt-cli-v0.3.0; SPEC_mt ported in mnemonic-engrave #79).
- [mt-legend-label-digit-rule] status=wontfix@brian-2026-12-01 grade=M kind=ux owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-me72-spec-r1-1130.md#i-3 repo=mt :: shown_label digit+letter rule (2026-12-01: Brian kept the built rule for --to-label; SPEC_mt §8.2f states it, mnemonic-engrave #79).
- [mt-legend-grouped-bearer] status=open grade=I kind=secret owner=none filed=2026-12-01 src=coordinator/agent-reports/rv-engrave-mtspec-port-1201.md#s-1 refs=mt-legend-ragged-chunk-residual repo=mt :: the encode legend prints a --to/--to-label holding an mt1 string or elided chunk split by spaces or dashes into groups under 16 (even groups too, after the argv warning names it); shown_label (validate.rs:1291) splits at whitespace and dashes before the 16-run test.
- [mt-argv-material-with-dash-silent] status=closed@f649b9e7cc589acf9afe1f9a3d3d9c79af6b0280 grade=M kind=input owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt21-r1.md#m1 :: all four verbs: --allow-argv-secret material plus the positional - reads the argv material and ignores stdin at exit 0 with no notice (measured encode/decode/verify/inspect at 90a8db9); product choice: refuse like T13's D1 or warn like argv_material_unused_warning. (2026-12-01: closed by mt#38, merge f649b9e)
- [mt-out-stream-alias-macos] status=open grade=I kind=input owner=none filed=2026-11-30 src=descriptor-mnemonic/design/FIX_md_macos_out_stdio_alias.md#8 refs=io-lib-stdio-alias-identity repo=mt :: macOS: crates/mt-cli/src/validate.rs:2318 same_file(output, [input]) with a stream-alias output (/dev/stdout, /dev/fd/N) onto the input is not refused, as md n9 was; untested; fixed by io-lib-stdio-alias-identity.
- [mt-refusal-mutation-timeout-margin] status=open grade=M kind=tooling owner=alpha-residue filed=2026-12-01 src=.github/workflows/ci.yml:23 repo=mt :: the job timeout is 60 min (ci.yml:23) and the refusal-mutation step (ci.yml:99) takes 8-10 min usually but 31 min in slow runs (a19916b green and its rerun, ci-rerun-mt-1130.md:19), and a cancelled run hit 60; raise the margin or shard the 106 entries. (reports: ci-rerun-mt-1130.md)
- [mt-release-assemble-slash-dispatch-ref] status=open grade=M kind=tooling owner=alpha-residue filed=2026-12-01 src=.github/workflows/release.yml:350 repo=mt :: the assemble step takes TAG from GITHUB_REF_NAME (:350) and derives VER from it (:406-407), which breaks for a workflow_dispatch rehearsal from a branch whose name contains "/"; sanitise the ref or take the tag from an input. (reports: fix-mt-direct-1130.md, rv-mt-direct-1130.md)
- [mt-readme-repair-stale-after-hide] status=open grade=M kind=docs owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-repair-hide-mt-1201.md:17 repo=mt :: README.md still presents mt repair as a live verb (lines 19 and 52) after mt#37 hid it; fix wording: `mt repair` is hidden and deprecated; use `mnemonic repair --mt1` (toolkit v0.109.0 or later).
- [mt-changelog-not-to-merge-gate-stale] status=open grade=N kind=docs owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-repair-hide-mt-1201.md:19 repo=mt :: CHANGELOG.md:30 still says "Not to merge before a toolkit release carries T1 (§6.2); this branch sits on PR #36's" though toolkit v0.109.0 exists and the PR merged; refresh the gate text.
- [mt-bh1119-c3-tmpdir-len] status=open grade=M kind=test owner=none filed=2026-12-02 src=agent-reports/review-mt45-1202.md repo=mt :: mt bh1119_mt_c3_{failed_new_file_leaves_nothing,failed_replacement_says_the_file_is_unchanged,missing_directory_says_nothing_was_written} fail on origin/main when TMPDIR is long (mutation-gate TMPDIR=/scratch/cache/mutation-gate/tmp: mt abbreviates the --out value as "argument 5, 55 characters"), which aborts the mutation gate baseline; build the expected text from the abbreviation rule or create the test tempdir under a short path.
- [mt-release-version-tag-check] status=open grade=M kind=supply owner=none filed=2026-12-02 src=C:agent-reports/review-mt46-s1-1202.md#m-2 repo=mt :: release.yml never checks that `mt --version` equals the `mt-cli-v*` tag's version, so a tag cut on a commit whose manifest was not bumped publishes signed archives named for one version holding a binary that reports another; add a step after the build smoke test that fails unless `"$BIN" --version` prints `mt ${TAG##*-v}`.
- [mt-cl040-usage-error-wording] status=open grade=M kind=docs owner=none filed=2026-12-02 src=C:agent-reports/review-mt46-s1-1202.md#m-1 repo=mt :: CHANGELOG 0.4.0 says "A usage error prints its error alone", but `mt repair --in F -` exits 64 and prints the deprecation note; only clap's own parse error (SPEC_repair_move §6.1) prints alone.
- [mt-iolib-caret-pin] status=open grade=M kind=supply owner=none filed=2026-12-04 src=coordinator/agent-reports/review-mt47-1204.md#minor repo=mt :: mt-cli Cargo.toml `mnemonic-io-lib = "0.1.5"` is a caret requirement; Cargo.lock holds 0.1.5 but a later `cargo update` may take 0.1.6+; decide whether to pin `=0.1.5`.
- [mt-pipe-0600-linux-only-wording] status=open grade=M kind=docs owner=none filed=2026-12-04 src=coordinator/agent-reports/build-iolib015-mnemonic-transaction-1204.md repo=mt :: tests/refusals.toml:317 and decode_verify.rs:1567/:1594 say an anonymous pipe is 0600, true on Linux only (macOS reports 0660 with st_nlink 0); correct the wording.
- [mt-iolib015-comment-width] status=open grade=N kind=docs owner=none filed=2026-12-04 src=coordinator/agent-reports/review-mt47-1204.md#nit repo=mt :: reworded comments at validate.rs:1615 and refusals.rs:1814 run over 100 columns.
- [mt-041-changelog-trailing-slash] status=open grade=M kind=docs owner=none filed=2026-12-04 src=coordinator/agent-reports/review-mt48-1204.md#minor repo=mt :: CHANGELOG 0.4.1 says "No flag or output changes" but io-lib 0.1.5 write.rs now refuses a target path ending in `/` before any temp file; probably unreachable through mt path validation (not traced); trace it and add a sentence if reachable.
- [mt-041-downstream-pins] status=open grade=M kind=supply owner=none filed=2026-12-04 src=coordinator/agent-reports/build-mt-rel-prep-041-1204.md repo=mt :: after the mt-cli-v0.4.1 tag, downstream pins naming mt-cli-v0.4.0 (mnemonic-gui pinned-upstream.toml, toolkit scripts/install.sh) need a bump to mt-cli-v0.4.1.
- [mt-bh1119-long-tmpdir] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-in-dash-stdin-mt-1208.md#findings repo=mt :: bh1119_mt_output_writes (11 tests) fail whenever TMPDIR makes the path 37+ characters because the argv-bearer heuristic redacts the path; pre-existing on 27d2dfe; fix: expected strings in those tests should use the shown form, or the tests should create their dirs under a short fixed prefix.
- [mt-in-dash-order-guard-unpinned] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-in-dash-stdin-mt-1208.md#findings repo=mt :: The D1 claims "argv-material order" and "output-is-input guard" for `--in -` are not pinned by a test that distinguishes `args.stdin_dash` being set (mutants F2/F3 survive, likely equivalent today); pin: `mt decode --offline --in - < FILE >> FILE` refused with the section 8.2i text, same as no-`--in`.
- [mt-in-dash-helper-dead-bool] status=open grade=N kind=tooling owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-in-dash-stdin-mt-1208.md#findings repo=mt :: The helper's `&mut bool stdin_dash` parameter is a throwaway in encode/decode/verify/inspect (each builds a local `dash`, then sets `args.stdin_dash` from the return value); returning only the bool or taking `&mut Option<String>` would remove the dead local and the F2 survivor.
- [mt-stdin-twice-clap-error] status=closed@11e13050 grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md repo=mt :: mt decode/verify/inspect/encode/repair - - exited 64 with clap's unexpected argument, --in - - with the §10.10 two-inputs text, and verify --transaction - with the strings on stdin failed at 2; all refused at 64 with the §6j J2 text (2026-12-10: fixed).
- [mt-read-verbs-silent-tty-wait] status=closed@11e13050 grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md refs=constellation-silent-tty-waits repo=mt :: mt decode, verify and inspect print the §6j J3 line before a stdin read at a terminal; the constellation item stays open for the other tools (2026-12-10: fixed).
- [mt-out-dash-is-file] status=closed@11e13050 grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md refs=constellation-out-dash-is-file repo=mt :: mt encode --out - and mt repair --out - are stdout, judged by §8.2h as stdout is (§6j J6); the constellation item stays open for the other tools (2026-12-10: fixed).
- [mt-out-replace-notice] status=closed@11e13050 grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md refs=constellation-out-replace-notice-unbuilt repo=mt :: mt encode/repair --out print mt: replaced <path> when they replace a file (§6j J8); encode drops stdin from the --out same-file check; repair keeps it (decision 1f, §6j exception) (2026-12-10: fixed).
- [mt-cannot-read-prints-path] status=closed@11e13050 grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md repo=mt :: an unreadable --in or --transaction file is named the --in file / the --transaction file, never by its path (§6j J9) (2026-12-10: fixed).
- [mt-stdio-j9-out-paths] status=open grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md repo=mt :: §6j J9 is not applied to the --out write failure, the §8.2i same-file refusals or the file-mode warning; they still print the path through shown_path.
- [mt-stdio-repair-no-tty-hint] status=open grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md#d6 repo=mt :: mt repair (hidden, deprecated) prints no §6j J3 line at a terminal; its reader is the library mnemonic repair --mt1 shares, so tk's J3 work owns it.
- [mt-encode-welcome-not-j3-text] status=open grade=N kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md#d7 repo=mt :: mt encode's terminal welcome (mt encode: reading a transaction from stdin. …) is kept in place of the §6j J3 one-line text.
- [mt-stdio-tk-pin-bump-inherits] status=open grade=M kind=docs owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md repo=tk :: when tk's mt-cli pin moves past FIX_stdio_contract, mnemonic repair --mt1 prints mnemonic: replaced <path> and cannot read the --in file (shared library); tk's tests and manual move with that bump, and its --out - still writes ./- (tk's J6).
- [mt-stdio-unit-test-dense-tmpdir] status=open grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mt-stdio-1210.md#m-1 repo=mt :: FIX_stdio_contract's replaced_line_prefix_follows_surface uses an absolute tempdir path, which is a dense value under a long TMPDIR and is then named by position, so the test must assert only the prefix.
- [mt-repair-j2-before-separator] status=open grade=N kind=ux owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mt-stdio-1210.md#n-1 repo=mt :: mt repair runs the J2 stdin-once check before the library's separator check, while the other verbs run their usage checks first; not logged with W6.
- [mt-in-file-dash-dash-remedy] status=open grade=N kind=ux owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mt-stdio-1210.md#n-2 repo=mt :: The §10.10 remedy "Drop `-` to read the file" given for --in FILE - - repeats the refusal if only one `-` is dropped.
- [mt-manual-exit-codes-stale] status=open grade=M kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mt-stdio-1210.md#design-concern repo=tk :: 47-mt.md "Exit codes" (lines 419-427 at tk 471fe0ed) still lists mt 0.2.0 codes (1 refused, 2 usage, 64 non-UTF-8 only), and lines 173 and 262 say decode/inspect refuse --transaction with exit 1; it is 64.
- [mt-stdio-r28-welcome-or-j3] status=open grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/review-mt50-s2-1210.md#m1 repo=mt :: R28's grep counts the encode welcome or the J3 line, so an encode that prints the J3 line instead of its welcome passes; split into two counts.
- [mt-stdio-repair-out-dash-8-2h-unpinned] status=open grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/review-mt50-s2-1210.md#m2 repo=mt :: no test pins mt repair --out - > f under umask 022 (exit 8, 8.2h, no ./-); only encode has R31.
- [mt-stdio-dashdash-ordinals-untested] status=open grade=N kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/review-mt50-s2-1210.md#n1 repo=mt :: positional_dash_ordinals handles a bare -- (not in FIX_stdio_contract) with no test; plant survived.
- [mt-test-tmpdir-dense-path] status=open grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/build-stdio-contract-mt-1210.md repo=mt :: with a TMPDIR of 38 characters 16 mt-cli tests fail on the base because the tempdir path is a dense value (37 or more letters and digits) that mt names by position; TMPDIR=/scratch/q passes 768/768.
- [mt-doc-tests-that-change-misses-bearer-echo] status=open grade=N kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/build-stdio-contract-mt-1210.md repo=mt :: FIX_stdio_contract's tests-that-change list omits refusals.rs unclassified_bearer_flag_values_are_never_echoed, whose --in and --transaction placements assert the position-naming phrase D16 removed.
- [mt-docs-provenance-in-sync-again] status=open grade=M kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-refresh-mt-1212.md#minor refs=mt-prefix-fix-provenance-row repo=mt :: design/PROVENANCE.md:7 still says "in sync again", which is now false (spec-copy drift); left for the owner at the spec resync.
- [mt-docs-readme-nine-criticals-count] status=open grade=N kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-refresh-mt-1212.md#nit repo=mt :: README:105 says "nine Criticals" against the five R-post-impl reports; the count is unchecked (the author listed it as unchecked).
- [mt-ci-code-docs-check-red-stdio-contract] status=open grade=M kind=tooling owner=none filed=2026-12-12 src=coordinator/agent-reports/followups-docs-refresh-1212.md#mt-ci repo=mt :: ci/code-docs-check.sh is red on main (release.yml only): FAIL design/FIX_stdio_contract.rows.tsv is named at crates/mt-cli/tests/stdio_contract.rs:19 (const ROWS include_str of that file), rc=1 when run in the mt worktree; protect the file with a `- ` rule in ci/docs-only-paths.txt or list the scanned file in ci/code-docs-exempt.txt.
- [mt-docs-provenance-in-sync-again] status=closed@16f5e46e grade=M kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-refresh-mt-1212.md#minor refs=mt-prefix-fix-provenance-row repo=mt :: design/PROVENANCE.md:7 still says "in sync again", which is now false (spec-copy drift); left for the owner at the spec resync. (2026-12-12: fixed in the merged docs followups PR, merge 16f5e46e)
- [mt-ci-code-docs-check-red-stdio-contract] status=closed@16f5e46e grade=M kind=tooling owner=none filed=2026-12-12 src=coordinator/agent-reports/followups-docs-refresh-1212.md#mt-ci repo=mt :: ci/code-docs-check.sh is red on main (release.yml only): FAIL design/FIX_stdio_contract.rows.tsv is named at crates/mt-cli/tests/stdio_contract.rs:19 (const ROWS include_str of that file), rc=1 when run in the mt worktree; protect the file with a `- ` rule in ci/docs-only-paths.txt or list the scanned file in ci/code-docs-exempt.txt. (2026-12-12: fixed in the merged docs followups PR, merge 16f5e46e)
- [mt-docs-readme-nine-criticals-count] status=wontfix@coordinator/agent-reports/docs-followups-mt-1212.md grade=N kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-refresh-mt-1212.md#nit repo=mt :: README:105 says "nine Criticals" against the five R-post-impl reports; the count is unchecked (the author listed it as unchecked). (2026-12-12: not a defect per the builder report)
- [mt-test-stdio-rows-copy-drift] status=open grade=N kind=tooling owner=none filed=2026-12-12 src=coordinator/agent-reports/docs-followups-mt-1212.md#mt-ci repo=mt :: crates/mt-cli/tests/fixtures/stdio_contract.rows.tsv is a hand-kept copy of design/FIX_stdio_contract.rows.tsv (identical at PR #52 head); nothing guards drift; add a one-line cmp in ci/ in a later change.
- [mt-docs-provenance-owner-unnamed] status=open grade=N kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-followups-mt-1212.md#n2 repo=mt :: design/PROVENANCE.md:10-11 says until the owner re-syncs it but names no owner and not that the spec deltas must first land in mnemonic-engrave (engrave-first rule); wording only.
- [stdio-runner-relative-bindir] status=open grade=M kind=test owner=none filed=2026-12-13 src=coordinator/agent-reports/review-fixdoc-mini-md-mt-1213.md#m-1 :: design/FIX_stdio_contract.run-rows.sh (md, mk, mt, ms, mr, me) cd's into the row dir before PATH="$bindir:$PATH", so a relative BIN_DIR (e.g. target/debug) names nothing and every row silently runs the installed binary from PATH; absolutize it (`bindir=$(cd "$2" && pwd) ... || exit 2`) so a wrong or relative BIN_DIR runs the build or stops
- [stdio-fixture-bash-func-export] status=closed@1952fd45 grade=I kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mini-mdmkmt-s1-1214.md repo=mnemonic-transaction :: closed for mnemonic-transaction by the Daybreak miniscript PR (fixture drops BASH_FUNC_* and pins SHELL/BASH_ENV; runner unset -f); still open for me, mr, ms (2026-12-14: per-repo record).
- [stdio-runner-bash-env-preamble] status=open grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mini-mdmkmt-s1-1214.md#m-1 refs=stdio-runner-relative-bindir,stdio-fixture-bash-func-export :: design/FIX_stdio_contract.run-rows.sh (md, mk, mt at the mini heads) runs the caller's BASH_ENV in its own shell before `unset -f`, so a BASH_ENV that exports and `readonly -f`-locks a function named like the binary, or enables expand_aliases and aliases `env`, makes every row run the installed binary (false PASS); re-exec without BASH_ENV first and fail closed on `unset -f`
- [stdio-pins-no-self-test] status=open grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mini-mdmkmt-s2-1214.md#m1 repo=mnemonic-transaction :: no committed row asserts the stdio fixture/runner pins: under bash with no BASH_ENV (CI) deleting any one pin still passes every row; a self-test that sets fish SHELL, BASH_ENV and an exported function in its own process and checks the row env is in the report (run on mt: GREEN at head, rc 100 per deleted pin).
- [mt-suite-long-tmpdir-15-fail] status=open grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/build-mini-mt-1213.md repo=mnemonic-transaction :: 15 mt tests fail when TMPDIR is a long path (the cargo-env standard /scratch/cache/tmp/<name>; also seen independently on 16c01b5a); the suite must pass under the standard env or the standard must say why not.
- [mt-same-file-text-omits-stream-alias] status=open grade=M kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mt54-s1-1214.md#m-1 refs=mt-out-stream-alias-macos repo=mt :: The §8.2i same-file refusal says "the same path, a symlink or a hard link" when the match came from a stream alias (`--out /dev/stdout 1<>F`); name a redirected stream as well.
- [mt-highfee-remedy-node-reachable] status=open grade=M kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mt54-s1-1214.md#m-2 refs=mt-raw-warning-node-reachable repo=mt :: The §8.2b high-fee refusal remedy (validate.rs:300-303) says "re-run with a node reachable" even when a node answered; branch it on node presence as N11 did for the RAW warning.
- [mt-raw-warning-fee-unknown-with-values] status=open grade=M kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mt54-s1-1214.md#m-3 repo=mt :: The RAW TRANSACTION warning says "THE FEE IS UNKNOWN ... Supply the values with --input-value" in a run where --input-value supplied every missing value and the report prints a CLAIMED fee.
- [mt-codec-error-enum-semver] status=open grade=M kind=docs owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mt54-s1-1214.md#m-4 repo=mt :: Daybreak P1 added InvalidTxid and InvalidSymbol to a non-non_exhaustive mt_codec::Error with no version bump and no CHANGELOG Unreleased entry for the P1 user-visible changes (MT-16 refusal, MT-02, MT-12/13 warnings).
- [mt-argconflict-purge-after-footer] status=open grade=N kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mt54-s1-1214.md#n-1 repo=mt :: On ArgumentConflict the purge paragraph prints after clap's "For more information, try '--help'." footer; the other clap-error path prints it before the footer.
- [mt-drop-stream-alias-copy] status=open grade=N kind=tooling owner=none filed=2026-12-14 src=coordinator/agent-reports/grade-daybreak-mt-1214.md#mt-01 refs=io-lib-stdio-alias-identity,mt-out-stream-alias-macos repo=mt :: when io-lib ships descriptor identity for stream aliases, mt-cli drops its stream_output_matches copy in validate.rs (Daybreak MT-01) and keeps the macOS stream-alias CI rows.
- [mt-ci-no-advisory-scan] status=open grade=M kind=supply owner=none filed=2026-12-14 src=coordinator/agent-reports/grade-daybreak-mt-1214.md#mt-23 repo=mt :: mt CI runs no RustSec advisory scan; serde_json 1.0.151 (RUSTSEC-2026-0649, -0650, -0659; patched >=1.0.157) and rustix 1.1.4 (RUSTSEC-2026-0486) were found by an outside review, not by CI.
- [mt-iolib-caret-pin] status=wontfix@grade-daybreak-mt-1214 grade=M kind=supply owner=none filed=2026-12-04 src=coordinator/agent-reports/review-mt47-1204.md#minor repo=mt :: mt-cli Cargo.toml `mnemonic-io-lib = "0.1.5"` is a caret requirement (2026-12-14: caret kept, as ms, md, mk and tk pin io-lib; Cargo.lock and --locked fix what is built, and every lock change is reviewed).
- [mt-out-stream-alias-macos] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=I kind=input owner=none filed=2026-11-30 src=descriptor-mnemonic/design/FIX_md_macos_out_stdio_alias.md#8 refs=io-lib-stdio-alias-identity repo=mt :: macOS: crates/mt-cli/src/validate.rs:2318 same_file(output, [input]) with a stream-alias output (/dev/stdout, /dev/fd/N) onto the input is not refused, as md n9 was; untested; fixed by io-lib-stdio-alias-identity. (2026-12-14: fixed by mt#54)
- [mt-argconflict-no-purge] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=secret owner=none filed=2026-11-30 src=coordinator/agent-reports/pre-mt36-w3-1130.md#m1 repo=mt :: clap ArgumentConflict ("cannot be used multiple times") passes through with no purge paragraph although a dense duplicated value is in history. (2026-12-14: fixed by mt#54)
- [mt-bh1119-c3-tmpdir-len] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=test owner=none filed=2026-12-02 src=agent-reports/review-mt45-1202.md repo=mt :: mt bh1119_mt_c3_{failed_new_file_leaves_nothing,failed_replacement_says_the_file_is_unchanged,missing_directory_says_nothing_was_written} fail on origin/main when TMPDIR is long (mutation-gate TMPDIR=/scratch/cache/mutation-gate/tmp: mt abbreviates the --out value as "argument 5, 55 characters"), which aborts the mutation gate baseline; build the expected text from the abbreviation rule or create the test tempdir under a short path. (2026-12-14: fixed by mt#54)
- [mt-bh1119-long-tmpdir] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-in-dash-stdin-mt-1208.md#findings repo=mt :: bh1119_mt_output_writes (11 tests) fail whenever TMPDIR makes the path 37+ characters because the argv-bearer heuristic redacts the path; pre-existing on 27d2dfe; fix: expected strings in those tests should use the shown form, or the tests should create their dirs under a short fixed prefix. (2026-12-14: fixed by mt#54)
- [mt-test-tmpdir-dense-path] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/build-stdio-contract-mt-1210.md repo=mt :: with a TMPDIR of 38 characters 16 mt-cli tests fail on the base because the tempdir path is a dense value (37 or more letters and digits) that mt names by position; TMPDIR=/scratch/q passes 768/768. (2026-12-14: fixed by mt#54)
- [mt-stdio-r28-welcome-or-j3] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/review-mt50-s2-1210.md#m1 repo=mt :: R28's grep counts the encode welcome or the J3 line, so an encode that prints the J3 line instead of its welcome passes; split into two counts. (2026-12-14: fixed by mt#54)
- [mt-in-dash-order-guard-unpinned] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-in-dash-stdin-mt-1208.md#findings repo=mt :: The D1 claims "argv-material order" and "output-is-input guard" for `--in -` are not pinned by a test that distinguishes `args.stdin_dash` being set (mutants F2/F3 survive, likely equivalent today); pin: `mt decode --offline --in - < FILE >> FILE` refused with the section 8.2i text, same as no-`--in`. (2026-12-14: fixed by mt#54)
- [mt-t2-binary-psbt-no-echo-assert] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=N kind=test owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-r1.md#n7 :: the binary-PSBT control test does not assert that the secret is not echoed. (2026-12-14: fixed by mt#54)
- [mt-in-dash-helper-dead-bool] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=N kind=tooling owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-in-dash-stdin-mt-1208.md#findings repo=mt :: The helper's `&mut bool stdin_dash` parameter is a throwaway in encode/decode/verify/inspect (each builds a local `dash`, then sets `args.stdin_dash` from the return value); returning only the bool or taking `&mut Option<String>` would remove the dead local and the F2 survivor. (2026-12-14: fixed by mt#54)
- [mt-stdio-dashdash-ordinals-untested] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=N kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/review-mt50-s2-1210.md#n1 repo=mt :: positional_dash_ordinals handles a bare -- (not in FIX_stdio_contract) with no test; plant survived. (2026-12-14: fixed by mt#54)
- [mt-encode-two-node-snapshots] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=funds owner=none filed=2026-11-22 src=coordinator/agent-reports/review-mt17-s1.md#m-2 :: encode asks getindexinfo and the own/parent questions twice (main.rs decision, then Report::build); when the index finishes between them one run prints W6 and exits 0 with strings while its stdout report says DEAD (seen on Core 31.1 during a txindex build); take one snapshot and pass it to both. (2026-12-14: fixed by mt#54)
- [mt-encode-silent-unknown-parent] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=funds owner=none filed=2026-11-22 src=coordinator/agent-reports/review-mt17-s1.md#m-1 :: encode proceeds with no node warning when an input is null and its parent reads NotFound without a synced -txindex (txindex off; by the code also a building index below the parent's block), while inspect on the same plate says UNKNOWN; seen on Core 31.1 regtest, txindex off, with a mined and a scrap plate (exit 0, strings, no node W-text; pre-existing, N9 "unchanged"). (2026-12-14: fixed by mt#54)
- [mt-race-own-mined-after-ask] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=N kind=funds owner=none filed=2026-11-22 src=coordinator/agent-reports/review-mt17-s1.md#n-2 :: own tx mined between its "not found" (synced index) and the input's gettxout still reads DEAD/§8.5 (r2 N-2 residual, architect-accepted); a re-ask of the own question after any DEAD verdict closes it for one more RPC. (2026-12-14: fixed by mt#54)
- [mt-w2-startup-hint] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/review-mt17-s1.md#m-3 :: W2's hint at blocks.rs:441 "(one that is still starting up refuses calls)" names a cause that cannot produce W2: a node in warm-up fails getblockcount, so Node::find returns None and the no-node warning prints instead; reached W2 on Core 31.1 via -rpcwhitelist (getrawtransaction -> HTTP 403, exit 1). (2026-12-14: fixed by mt#54)
- [mt-raw-warning-node-reachable] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/review-mt17-s1.md#m-4 :: the RAW TRANSACTION warning says "re-run with a node reachable so mt can fetch them" in runs where a node WAS reachable and every input read null or the own tx read confirmed (Core 31.1, plates T/Tp/T2/Tp2); re-running as told changes nothing (pre-existing text, outside the #17 diff). (2026-12-14: fixed by mt#54)
- [mt-no-dust-warning-low-fee-remedies] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=funds owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B031.md :: mt has no dust-output warning, and the low-fee warning (validate.rs:320) names only future remedies (CPFP, miner submission), never re-signing at a higher fee now or the parent fee and vsize that CPFP needs; fails at broadcast. (2026-12-14: fixed by mt#54)
- [mt-fee-qualifier-mixed] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m3 repo=mt :: Mixed-provenance fee prints "(CLAIMED — no input value verified)" though one input is TXID-BOUND (report.rs:465-470); say "at least one input value unverified". (2026-12-14: fixed by mt#54)
- [mt18-null-claimed-overflow-untested] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=test owner=none filed=2026-11-22 src=coordinator/agent-reports/review-mt18-merge-fix.md#m1 :: report.rs:275 Null-with-claimed input-sum overflow has no test (only :248 pinned); add a node stub answering null with E8_PSBT and assert FEE UNKNOWN. (2026-12-14: fixed by mt#54)
- [mt-codec-pad-over-4-bits] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=input owner=none filed=2026-11-23 src=coordinator/agent-reports/review-fix-bh-mt-decode-strictness-r1.md refs=mt-codec-decode-plan-check :: decode_chunk accepts a chunk whose trailing incomplete group is 5-7 bits (an extra pad symbol; probe: 1 byte in 3 body symbols -> Ok([165])); BIP-93 L224 says MUST be 4 bits or less and SPEC_mt_v0_1.md:3678-3681 pads only to the next 5-bit boundary; bytes stay correct, so a canonical-length refusal or a T18-style accept ruling is owed. (2026-12-14: fixed by mt#54)
- [mt-codec-encode-txid-unchecked] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m1 repo=mt :: mt_codec::encode parses only the first 5 chars of txid_display (pipeline.rs:23-28); "+1234" -> Ok(4660). Require a full 64-hex txid. (2026-12-14: fixed by mt#54)
- [mt-codec-encode5bit-panic] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m2 repo=mt :: bch::encode_5bit_to_string panics on a symbol > 31 (bch.rs:574-579) despite returning Result; reject out-of-range symbols. Sibling: mk-codec bch.rs:564. (2026-12-14: fixed by mt#54)
- [mt-fallback-prefix-spends-budget] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=input owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r2.md#m1 :: when the only full mt1 plate is unreadable, its typed prefix typos still spend every elided chunk's repair budget; a chunk with 4 repairs of its own refuses string N could not be read though its plate is in budget. (2026-12-14: fixed by mt#54)
- [mt-elided-length-refusal-restored-counts] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=ux owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r3.md#m5 :: The section 1.1e wrong-length refusal prints restored-string counts (string 3: 86 characters (expected 87)) for an elided plate whose engraved length is 75 (encode CUT now prints 76); delta correct, absolute numbers not the plate's. (2026-12-14: fixed by mt#54)
- [mt-limit-paragraph-inherited-symbol] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=ux owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r2.md#m2 :: the correction-limit paragraph tells the holder to re-cut an elided plate whose 4th counted symbol is the inherited prefix typo of the unreadable full plate. (2026-12-14: fixed by mt#54)
- [mt-prefix-fix-duplicate-copy-row] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=test owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r3.md#m7 :: No RED row pins the E1 duplicate sentence (full and elided copy of one chunk, CORRECTION rows count the kept copy's line); a header-index tag passes all 29 rows. (2026-12-14: fixed by mt#54)
- [mt-prefix-fix-multi-symbol-rows] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=test owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r2.md#m3 :: No RED row pins the multi-symbol, mixed or at-limit forms of the Q3 block (two inherited symbols under one string line; an own repair beside an inherited one; the correction-limit paragraph placement); suggested rows 30-31 on inputs A4/A5/A3 so a builder that filters all of a chunk's rows passes none of them. (2026-12-14: fixed by mt#54)
- [mt-docs-provenance-owner-unnamed] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=N kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-followups-mt-1212.md#n2 repo=mt :: design/PROVENANCE.md:10-11 says until the owner re-syncs it but names no owner and not that the spec deltas must first land in mnemonic-engrave (engrave-first rule); wording only. (2026-12-14: fixed by mt#54)
- [mt-prefix-fix-provenance-row] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=docs owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r3.md#m6 :: FIX spec re-sync (build step 6) must also update the design/SPEC_mt_v0_1.md source-commit row of design/PROVENANCE.md, which scripts/check-provenance.sh reads; the FIX never says so. (2026-12-14: fixed by mt#54)
- [mt-change-to-source-not-flagged] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=funds owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B030.md :: an output paying back to an input's own scriptPubKey (change to the source wallet, unreachable by the plate's premise) is not detected or shown (blocks.rs:214-221,281); product point open on whether mt flags it. (2026-12-14: fixed by mt#54)
- [mt-verify-transaction-no-secret-guard] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=secret owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-transaction-review-r2.md#r2-m1 :: pre-existing: verify --transaction <file> (main.rs:1798-1818) sniffs the file without the §8.9 secret_guard; an ms1 file is refused under §8.2e with its first 8 bytes echoed (HRP, threshold, id; no payload). Call secret_guard before the sniff. (2026-12-14: fixed by mt#54)
- [mt-stdio-repair-out-dash-8-2h-unpinned] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/review-mt50-s2-1210.md#m2 repo=mt :: no test pins mt repair --out - > f under umask 022 (exit 8, 8.2h, no ./-); only encode has R31. (2026-12-14: fixed by mt#54)
- [mt-prefix-fix-inspect-json-control] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=N kind=test owner=mt-prefix-corrected filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mt23-r2.md#n1 :: No inspect --json control row for input A; ruling (d) covers both verbs but only decode is pinned; add row 29b with the same eight-element warnings array. (2026-12-14: fixed by mt#54)
- [mt54-n20-margin-negatives] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=I kind=test owner=mt-daybreak-p1 filed=2026-12-14 src=coordinator/agent-reports/review-mt54-s2-1214.md#i1 repo=mt :: N20 margin advice: add the two negative tests (elided plate with no prefix repair says Re-cut it; full plate with a prefix repair says Re-cut it); both branches survive plants.
- [mt54-mt12-output-index] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=test owner=mt-daybreak-p1 filed=2026-12-14 src=coordinator/agent-reports/review-mt54-s2-1214.md#m1 repo=mt :: MT-12 headline output index and bound-over-claimed precedence unpinned; add the refusals.rs test from proposed-tests.rs.
- [mt54-n9-synced-index-negative] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=test owner=mt-daybreak-p1 filed=2026-12-14 src=coordinator/agent-reports/review-mt54-s2-1214.md#m2 repo=mt :: N9 negative unpinned: missing parent with a synced txindex must not warn UNKNOWN.
- [mt54-mt10-unanswered-recheck] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=test owner=mt-daybreak-p1 filed=2026-12-14 src=coordinator/agent-reports/review-mt54-s2-1214.md#m3 repo=mt :: MT-10 Unanswered own recheck unpinned in encode and report (mapped to refusal / DEAD under a plant).
- [mt54-mt08-readings-cache] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=test owner=mt-daybreak-p1 filed=2026-12-14 src=coordinator/agent-reports/review-mt54-s2-1214.md#m4 repo=mt :: MT-08 Readings cache bypass for txout and is_confirmed survives; add node_tristate test.
- [mt54-n13-text-boundary] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=test owner=mt-daybreak-p1 filed=2026-12-14 src=coordinator/agent-reports/review-mt54-s2-1214.md#m5 repo=mt :: N13 low-fee exactly 10 sat/vB, fee/vb order, one decimal, and dust output index/value/threshold unpinned.
- [mt54-mt03-purge-verb] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=test owner=mt-daybreak-p1 filed=2026-12-14 src=coordinator/agent-reports/review-mt54-s2-1214.md#m6 repo=mt :: MT-03 conflict-path purge recipe could name bare mt instead of the typed verb; assert the recipe names mt decode.
- [mt54-mt01-alias-input] status=closed@a8060929b1692121e6766f03f1262d491f519318 grade=M kind=test owner=mt-daybreak-p1 filed=2026-12-14 src=coordinator/agent-reports/review-mt54-s2-1214.md#m7 repo=mt :: MT-01 stream alias given as an input (not an output) must not resolve to fd 1; add the bh1119 test.
- [mt54-changelog-unreleased] status=open grade=M kind=docs owner=mt-daybreak-p1 filed=2026-12-14 src=coordinator/agent-reports/review-mt54-s2-1214.md#m8 repo=mt :: mt#54 adds no CHANGELOG entry under mt-cli [Unreleased] for MT-16 stricter decode, new N13/N20/MT-12 warnings and the verify refusal.
- [mt54-test-nits] status=open grade=N kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mt54-s2-1214.md#n2 repo=mt :: Nits: first-bad-symbol test (cdc-symbol-last), circular dense_value expectation in exit_codes.rs, mt19-plural wording, mt20 equivalent mutants, macOS stream-alias job not run on PRs, mt15-site1 unreachable overflow.
- [mt-bip360-one-leaf-read-as-unsigned] status=open grade=M kind=input owner=none filed=2026-12-22 src=build-md-mt-reader-tests-1222#M1 repo=mnemonic-transaction :: mt encode refuses a one-leaf BIP-360 spend with a 64-byte signature as carrying no signature, because a one-byte control block is not taken for a script path.
- [mt-new-leaf-version-read-as-unsigned] status=open grade=N kind=input owner=none filed=2026-12-22 src=build-md-mt-reader-tests-1222#N1 repo=mnemonic-transaction :: a control block with a leaf version other than 0xc0 is read as segwit v0 and the signature is not seen.
- [md-reader-tests-cite-unmerged-rows] status=open grade=M kind=test owner=none filed=2026-12-22 src=review-md-mt-reader-tests-1222#M1 repo=mnemonic-transaction :: reader_new_key_kinds.rs skips 132, 324 and 548 bytes on witness version 2 for a bughunt.rs row that is only on fix/pq-protect; the md file of the same name cites reader_unknown_field.rs, also only there.
- [mt-refusal-exempt-reason-names-no-entry] status=open grade=M kind=docs owner=none filed=2026-12-22 src=review-md-mt-reader-tests-1222#M2 repo=mnemonic-transaction :: the four reader_new_key_kinds EXEMPT reasons do not name the refusals.toml entry that covers the refusal.
- [mt-pr55-body-names-a-case-not-pinned] status=open grade=M kind=docs owner=none filed=2026-12-22 src=review-md-mt-reader-tests-1222#M3 repo=mnemonic-transaction :: the mt#55 PR body says a one-leaf BIP-360 spend with a new-size signature is read as unsigned; the test row uses a 64 or 65 byte signature (and also pins a new leaf version).
- [mt-reader-test-comment-one-accepted-set] status=open grade=N kind=docs owner=none filed=2026-12-22 src=review-md-mt-reader-tests-1222#N1 repo=mnemonic-transaction :: reader_new_key_kinds.rs line 215 says "and one it accepts"; 8 of the 16 sets are accepted.
- [mt-refusal-mutation-timeout-margin] status=open grade=M kind=tooling owner=alpha-residue filed=2026-12-01 src=.github/workflows/ci.yml:23 repo=mt :: job limit of test (rust) is now 120 min (mt#57), sharding still not built; the serial step checks 119 refusals (101-106 on 11-30 to 12-08) at 22 to 38 s each by run: 2571 s (run 51095920225), 3437 s (49446075392), cancelled at the 60 min limit with 4-5 left (51096072861, 51148588521), 4518 s (51162294756). (2026-12-22)
- [mt-repair-unread-elide-ignored] status=open grade=M kind=ux owner=none filed=2026-12-22 src=agent-reports/fold-versioning-B-1222.md repo=mt :: with an unread string in the batch `mt repair --elide-prefix` prints every string in full; add the stderr line `mt: repair: --elide-prefix was not applied; every string is printed in full` with mt's next change
- [mt-purge-surface-override-before-verb] status=wontfix@f649b9e grade=I kind=secret owner=none filed=2026-11-30 src=coordinator/agent-reports/pre-mt36-w3-1130.md#secret-i1 repo=mt :: refusal.rs builds the purge recipe as `{prog} {verb}` regardless of argv[1]. (2026-12-24: unreachable since mt#38, --allow-argv-secret is per-verb and clap refuses it before the verb)
- [mt-legend-grouped-bearer] status=wontfix@brian-2026-12-01 grade=I kind=secret owner=none filed=2026-12-01 src=coordinator/agent-reports/rv-engrave-mtspec-port-1201.md#s-1 refs=mt-legend-ragged-chunk-residual repo=mt :: the encode legend prints a --to/--to-label holding a bearer string split into groups under 16. (2026-12-24: Brian kept the 16-character rule 12-01; SPEC_mt 8.2f states it)
- [v0-one-element-witness-reads-as-taproot-keypath] status=open grade=I kind=input owner=none filed=2026-12-24 src=design/FOLLOWUPS.md#86 repo=mnemonic-transaction :: a one-element v0 P2WSH witness of 64 or 65 bytes is read as a Schnorr signature (crates/mt-cli/src/validate.rs:2078-2080, 2036-2039), so the no-signature guard passes it; needs a crafted witnessScript; accepted as a residual under QA1.
- [v0-one-element-witness-reads-as-taproot-keypath] status=closed@0099d82da872 grade=I kind=input owner=none filed=2026-12-24 src=design/FOLLOWUPS.md#86 repo=mnemonic-transaction :: refused from a PSBT, for P2SH-wrapped raw hex, and for raw hex where the node names the spent script; native raw hex without that answer cannot be decided and is warned about (2026-12-24: fixed).
- [mt-half-signed-multisig-accepted] status=open grade=M kind=input owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fix-ci-mt-s1-1224.md repo=mnemonic-transaction :: mt encode accepts a wsh 2-of-3 with one signature (witness "", sig, "", script), as Core writes it with complete:false; testmempoolaccept rejects it. Older than PR 61, and spec 8.2 accepts well-formed but invalid. A count of filled slots against the script's threshold could warn.
- [mt-verify-transaction-ignores-psbt-spent-script] status=open grade=M kind=input owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fix-ci-mt-s1-1224.md refs=v0-one-element-witness-reads-as-taproot-keypath repo=mnemonic-transaction :: inputs_without_signature (crates/mt-cli/src/validate.rs) passes no spent script, so mt verify --transaction with a PSBT still reads a lone 64-byte v0 script as a signature; from the code, verify still fails, with a different message.
- [mt-no-signature-text-keyed-script] status=open grade=N kind=docs owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fix-ci-mt-s1-1224.md repo=mnemonic-transaction :: The 8.6 refusal explains only a keyless branch; for a keyed script that was never signed it should also say to finish signing in the wallet.
- [mt-one-element-script-undefined-opcode] status=open grade=M kind=input owner=none filed=2026-12-24 src=design/FOLLOWUPS.md repo=mnemonic-transaction :: validate.rs reads a lone 64/65-byte witness element as a v0 script only when every opcode is at most 0xb9; a hand-made script with an undefined opcode in an untaken branch is taken for a signature, with no warning and no node question. No known wallet writes such a script.
- [mt-witness-utxo-script-not-checked-with-node] status=open grade=M kind=input owner=none filed=2026-12-24 src=design/FOLLOWUPS.md repo=mnemonic-transaction :: a PSBT whose witness_utxo claims a taproot script the coin does not have is believed; with a node the amount is compared with the chain but the script is not. mt checks the shape of a signature, not the signature, so a false PSBT can pass either way.
