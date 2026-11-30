# FIX: mt's argv guard moves from refuse (8) to accept + warn (Brian Batch 5/5b)

Track: small fix, after W3. FOLLOWUPS: `mt-argv-guard-accept-warn` (line 419)
and its duplicate `mt-argv-accept-warn` (line 420); the unquoted-group part
touches `mt-argv-unquoted-groups` (line 319). Branch `fix/mt-argv-1130` from
`origin/main` c74ace5. Author: Claude Opus 5.5 (claude-opus-5-5), FIX
document only; the build follows on this branch.

**Status: NOT BUILDABLE YET. Six holder-visible points are open (§11,
S1-S6).** Everything else below is decided by the binding sources in §2. Rows
whose GREEN expectation depends on an open point say so.

## 1. Finding (at c74ace5, each run by the author)

`mt` refuses, with exit 8 and before clap, any argv token that §8.2f's
classifier names (`Carrier::Transaction`, `Carrier::Mt1`,
`Carrier::ElidedMt1`), unless `--allow-argv-secret` is on the command line,
in which case the token is stripped and handed to the verb as `--in`
content. Brian's Batch 5 ruling replaces the refusal with accept + warn.

Every code path the guard covers (grep `command_line_guard\|argv_intake\|
argv_carrier\|argv_material_unused_warning\|purge_surface` over `src/`):

| site | what it does today |
|---|---|
| `crates/mt-cli/src/cli.rs:634` | `main` calls `validate::argv_intake(&argv)` on raw argv (the override's own parse) |
| `crates/mt-cli/src/cli.rs:654` | `main` calls `validate::command_line_guard(&intake.argv)`; an `Err` prints the refusal and exits 8 |
| `crates/mt-cli/src/cli.rs:680` | `clap_error_text(&e, &argv)`: the redacted clap error (64), purge block from 16 characters; unchanged by this FIX |
| `crates/mt-cli/src/cli.rs:835` | `encode`: `--in` and admitted material both present: `argv_material_unused_warning`, `--in` wins |
| `crates/mt-cli/src/cli.rs:1768` | `decode`/`verify`/`inspect` input: same two-source rule |
| `crates/mt-cli/src/cli.rs:732` (`Command::Repair` arm) and `src/repair.rs:196` | `repair` receives `intake.material` as `RepairRequest::material` |
| `crates/mt-cli/src/validate.rs:762` | `argv_intake`: early return when the override is absent (line 764), else strips the override and every `argv_carrier` token (line 787), keeps a `--flag` of `--flag=<material>` (line 798), joins `admitted_form` values with `\n` |
| `crates/mt-cli/src/validate.rs:815` | `argv_material_unused_warning` (text names `--allow-argv-secret`) |
| `crates/mt-cli/src/validate.rs:890` | `purge_surface`: `mt` plus argv[1] when it is one of `VERBS` |
| `crates/mt-cli/src/validate.rs:897` | `command_line_guard`: the §8.2f refusal (exit 8, text at lines 953-995) |
| `crates/mt-cli/src/validate.rs:1230`, `:1263` | `admitted_form`, `argv_carrier`: unchanged by this FIX (exported as `mt_cli::argv`, `src/argv.rs:28`, used in-process by the toolkit) |
| `crates/mt-cli/src/cli.rs:108-123`, `:291-306`, `:392-396` | `--allow-argv-secret` help on decode/verify/inspect, encode, repair |
| `crates/mt-cli/src/cli.rs:172-174` | `encode --in` help: "Never a command-line argument: §8.2f refuses that, …" |

The current behaviour of every row in §5 was captured by the committed probe
`design/FIX_mt_argv_1130/red-probe.sh` on a clean c74ace5 build (log
`/scratch/cache/fix-mt-argv-1130.red.log`). Baseline full suite at c74ace5:
`715 tests run: 715 passed` (log `/scratch/cache/fix-mt-argv-1130.base.log`).

## 2. Rulings (binding, quoted)

Brian, Batch 5 (2026-11-29, `coordinator/memory/brian-pr-rulings-1129.md`):

> A bearer string on argv (signed raw transaction, finalized PSBT, mt1 string,
> an mt1 prefix of any length) is processed as given, normal result and exit
> code; stderr gets a warning that never echoes the value, plus the existing
> purge block and the `-` / `--in FILE` form. […] Unquoted groups (mt-7): no
> silent join […]; the warning fires on the mt1 group and the parse failure of
> a continuation group names the remedy (quote the set). mt's existing code
> and the toolkit's existing argv guard change as separate small fixes.

Batch 5b (2): unparsable groups keep the parse error + "quote them as one
argument" remedy. Coordinator, 2026-11-30 (in the toolkit spec): lines read
from `-` / `--in` are not in shell history and are never warned about.

Text source: mnemonic-toolkit `design/SPEC_repair_move.md` §3.2 items 2, 5
and 8, and §3.3, on origin/master 6295452d; mirrored exactly where it applies.
mt's own spec owner, mnemonic-engrave `design/SPEC_mt_v0_1.md` §8.2f on
origin/master, adds: the elided chunk is in scope; the classifier is unchanged
by the ruling; a classified token that is the value of an option is used as
that option's value, unchanged, with the warning (I-5).

## 3. Behaviour after the fix (decided)

1. **No §8.2f refusal remains.** `command_line_guard` is removed; no argv
   token is refused with 8 for its shape. Every other refusal keeps its exit.
2. **Which tokens warn.** Every token after argv[0] that `argv_carrier`
   names (unchanged classifier, same raw token, same `--flag=value` split)
   gets one warning, in argument order. Plus the any-length `mt1` prefix rule
   of S4 once ruled. A line read from `-` or `--in` never warns.
3. **What happens to a warned token** ("used as given"):
   - a token that is the value of an option the typed verb defines as taking
     a value (the argument after it, or the value of `--option=value`; the
     list is read from the verb's clap definition: every argument whose
     `get_action().takes_values()` is true, clap_builder 4.6.7) stays
     in argv unchanged and clap gives it to that option (engrave I-5). Every
     other warned token is stripped from the argv clap sees and handed to the
     verb as `--in` content, by `admitted_form`, newline-joined in argument
     order, exactly as `--allow-argv-secret` admits it today; a `--flag` of a
     `--flag=<material>` whose flag takes no value is kept, as today;
   - precedence is today's: `--in PATH` beats admitted material (with the
     two-source warning, S3); admitted material beats `-` and stdin.
4. **Exit status and stdout** are the verb's normal ones for the input it
   read; the warning adds no exit bit. `encode <hex>` prints exactly what
   `encode --in FILE` prints for the same bytes (stdout byte-identical).
5. **The warning text** (toolkit §3.2 item 2, verbatim), one line per warned
   argument, N its 0-based position in the raw command line (argv[0] is 0, as
   `clap_error_text` counts), L the raw argument's `chars().count()` (the whole
   token, `--flag=` included), the value never printed:

       warning: argument N (L characters) looks like a bearer string (a signed transaction, a PSBT or an mt1 string); it is now in your shell history. <ENDING>

   `<ENDING>` (toolkit wording): **"It was taken as mt1 input."** when the
   token was handed to a reader of mt1 strings (see S1 for which mt cases
   this is); otherwise, by kind, **"It was not taken as mt1 input; the channel
   below names what reads it."** (Mt1, ElidedMt1) or **"It was not taken as a
   transaction or PSBT; the channel below names what reads it."**
   (Transaction). Every warning of a call whose clap parse fails, that names
   no verb, or that is refused before any read, takes the "not taken" ending.
   The ending for a Transaction handed to `encode` is S1.
6. **Order on stderr** (toolkit §3.2 item 5): all warnings first, before any
   other output of the call; then, once, the channel block (S2); then a blank
   line and `mnemonic_io_lib::remedy::history_purge_block(&purge_surface(argv))`
   exactly as returned (unindented), then one blank line; then everything the
   call prints otherwise (clap's error, the verb's warnings, report and
   refusals); the S5 remedy line, if any, last of all. The warnings are
   printed after clap's parse is known (to choose the ending) and before
   anything else is written.
7. **`--quiet` and `--json` do not suppress it** (help text today: "Warnings
   and refusals are never suppressed"). It is stderr only.
8. **Nothing is echoed**: no warning, block, clap error or verb message prints
   16 or more consecutive characters of a warned token (each row asserts it).

## 4. Holder-visible texts

Decided: the warning line and its three endings (§3 item 5); the purge block
(unchanged shared text, surface from `purge_surface`); the channel header
`  Use a private channel next time:` (toolkit §3.2 item 5, exactly, two
spaces). Open: the mt channel lines (S2), the Transaction-to-encode ending
(S1), the `--allow-argv-secret` help and the two-source warning (S3), the
remedy line's verb (S5).

Removed texts: the §8.2f refusal (`validate.rs:953-995`: "<what> was passed as
a command-line argument (N characters)", its body and "Then re-run:  mt
<verb> < file").

## 5. RED rows

New file `crates/mt-cli/tests/argv_accept_warn.rs` (test binary
`mt-cli::argv_accept_warn`), public vector `even` (6 strings of 87, raw hex
444; elided set: 87 then five of 76). Node verbs run `--offline`; `repair`'s
stdout is a pipe. "Today" is c74ace5's output from the probe (rc, then
stderr's first line). Every row also asserts stdout's line count and
"echoes nothing" (§3 item 8).

| row (test fn) | command (`mt …`) | today (c74ace5) | GREEN |
|---|---|---|---|
| `mt_argv_aw_01_encode_positional_hex_used_and_warned` | `encode --offline --input-value 0:50 <hex>` | rc 8, 0 lines; `mt encode: REFUSED — §8.2f, a transaction was passed as a command-line argument (444 characters)` | rc 0, 6 lines, stdout byte-identical to `encode --offline --input-value 0:50 --in FILE`; stderr line 1 the warning, N=5, L=444, ending per S1 |
| `mt_argv_aw_02_decode_positional_set_used_and_warned` | `decode --offline <s1> … <s6>` | rc 8, 0 lines; `mt decode: REFUSED — §8.2f, an mt1 set was passed as a command-line argument (87 characters)` | rc 0, 1 line (the hex); six warnings N=3..8, L=87, "It was taken as mt1 input." |
| `mt_argv_aw_03_verify_positional_set_used_and_warned` | `verify <s1> … <s6>` | rc 8; `mt verify: REFUSED — §8.2f, an mt1 set …(87 characters)` | rc 0; six warnings N=2..7; then `mt verify: OK — 6 chunks, set 0x2dcf2, transaction re-derives.` |
| `mt_argv_aw_04_inspect_positional_set_used_and_warned` | `inspect --offline <s1> … <s6>` | rc 8; `mt inspect: REFUSED — §8.2f, …(87 characters)` | rc 0, 11 report lines; six warnings N=3..8 |
| `mt_argv_aw_05_repair_positional_set_used_and_warned` | `repair <s1> … <s6>` | rc 8; `mt repair: REFUSED — §8.2f, …(87 characters)` | rc 0, 6 lines (the set); six warnings N=2..7; then `mt repair: no correction applied — …` |
| `mt_argv_aw_06_decode_elided_set_used_and_warned` | `decode --offline <e1> … <e6>` | rc 8; `mt decode: REFUSED — §8.2f, an mt1 set …(87 characters)` | rc 0, 1 line; six warnings (L=87, then 76 x5), "It was taken as mt1 input." |
| `mt_argv_aw_07_encode_psbt_shape_used_and_warned` | `encode --offline --input-value 0:50 cHNidP8BAHECAAAAAQ` + 80 `A` | rc 8; `mt encode: REFUSED — §8.2f, a transaction … (98 characters)` | rc 2; warning N=5, L=98 (ending per S1); then `mt encode: REFUSED — §8.2e, input carries the PSBT magic but does not parse` |
| `mt_argv_aw_08_decode_positional_hex_used_and_warned` | `decode --offline <hex>` | rc 8; `mt decode: REFUSED — §8.2f, a transaction … (444 characters)` | rc 2; warning N=3, L=444 (ending per S1); then `mt decode: REFUSED — §1.1e, this input is not an mt1 set (1 line(s), none of them mt1)` |
| `mt_argv_aw_09_encode_positional_mt1_used_and_warned` | `encode --offline --input-value 0:50 <s1>` | rc 8; `mt encode: REFUSED — §8.2f, an mt1 set … (87 characters)` | rc 2; warning N=5, L=87 (ending per S1); then ``mt encode: REFUSED — §8.2e, input is 1 `mt1` string — that is mt encode's OUTPUT, not its input`` |
| `mt_argv_aw_10_no_verb_warns_not_taken` | `<s1>` (no verb) | rc 8; `mt encode: REFUSED — §8.2f, an mt1 set … (87 characters)` | rc 64; warning N=1, L=87, "It was not taken as mt1 input; the channel below names what reads it."; purge surface `mt`; then clap's missing-subcommand help |
| `mt_argv_aw_11_label_value_used_and_warned` | `encode --offline --input-value 0:50 --in FILE --to-label <s1>` | rc 8; `mt encode: REFUSED — §8.2f, an mt1 set … (87 characters)` | rc 0, 6 lines; warning N=8, L=87, "It was not taken as mt1 input; …"; the legend names the label by position |
| `mt_argv_aw_12_in_value_used_and_warned` | `decode --offline --in <s1>` | rc 8; `mt decode: REFUSED — §8.2f, an mt1 set … (87 characters)` | rc 32; warning N=4, L=87, "not taken" ending; then `cannot read the --in value (argument 4, 87 characters)` with no value printed |
| `mt_argv_aw_13_override_still_reads_and_now_warns` | `decode --offline --allow-argv-secret <s1> … <s6>` | rc 0, 1 line, no warning | per S3 |
| `mt_argv_aw_14_unquoted_groups_warn_and_name_the_remedy` | `repair mt1p 9h8j qq9q qqqq` | rc 64; `error: unexpected argument 3 (4 characters) found` | per S4 and S5 |
| `mt_argv_aw_15_short_mt1_prefix_positional` | `decode --offline mt1abc` | rc 64; `error: argument 3 (6 characters) is not a value mt accepts for '[-]'` | per S4 |
| `mt_argv_aw_16_stdin_and_in_lines_never_warn` (guard) | `decode --offline - < FILE`; `decode --offline --in FILE` | rc 0, 1 line, no warning (both) | unchanged: PASS today and GREEN |
| `mt_argv_aw_17_in_beats_argv_material_and_warns` | `decode --offline --in FILE <s1>` | rc 8; `mt decode: REFUSED — §8.2f, an mt1 set … (87 characters)` | rc 0, 1 line; warning N=5, L=87; the two-source warning per S3 |

Command for the rows (builder, RED then GREEN, once to a file):

    cargo nextest run --locked -j 6 -p mt-cli --test argv_accept_warn --no-fail-fast

Expected RED: 17 run, 1 passed (aw_16), 16 failed, each at its rc or warning
assertion. GREEN: 17 passed.

## 6. Tests that change

Machine-enumerated: a scratch run with `argv_intake`'s early return disabled
(every classified token admitted, no refusal) failed exactly these 18 of 715
(log `/scratch/cache/fix-mt-argv-1130.neuter.log`). Each is rewritten to the
accept + warn expectation (normal exit, the warning, the purge block, nothing
echoed); the five `refusals.rs` rows move to `argv_accept_warn.rs` under the
names given, since they no longer test a refusal:

- `crates/mt-cli/tests/refusals.rs::refuses_a_transaction_passed_as_a_command_line_argument` -> `argv_accept_warn.rs::mt_argv_aw_18_transaction_on_argv_is_used_and_warned`
- `refusals.rs::a_real_mt1_string_on_the_command_line_is_still_refused` -> `mt_argv_aw_19_a_real_mt1_string_on_argv_still_warns`
- `refusals.rs::no_spelling_of_a_bearer_argument_reaches_stderr` -> `mt_argv_aw_20_no_spelling_of_a_bearer_argument_reaches_stderr`
- `refusals.rs::grouped_and_elided_mt1_on_argv_is_refused_and_never_echoed` -> `mt_argv_aw_21_grouped_and_elided_mt1_on_argv_warns_and_never_echoes`
- `refusals.rs::reader_spellings_on_argv_are_refused_and_never_echoed` -> `mt_argv_aw_22_reader_spellings_on_argv_warn_and_never_echo`
- `crates/mt-cli/tests/encode.rs::there_is_no_way_to_pass_a_transaction_as_an_argument` (asserts failure; becomes: succeeds with the warning)
- `crates/mt-cli/tests/exit_codes.rs::bearer_material_on_argv_is_refused` (5 verbs, `Some(REFUSED)`; becomes each verb's normal exit for `s[0]` alone)
- `crates/mt-cli/tests/history_purge.rs::{the_emitted_zsh_recipe_purges_the_line_that_leaked_it, the_emitted_fish_recipe_purges_the_line_that_leaked_it, the_emitted_recipes_are_the_shared_crates_and_not_a_copy, history_d_is_named_as_a_warning_and_offered_as_no_recipe, the_fish_recipe_costs_the_whole_session_and_mts_text_says_so}` (helper `mt_stderr` keys on `§8.2f`; it keys on the warning's `looks like a bearer string` instead; the recipes still run as printed)
- `crates/mt-cli/tests/lib_repair.rs::l1_the_exported_classifier_is_the_one_mt_refuses_with` -> renamed `l1_the_exported_classifier_is_the_one_mt_warns_with`
- `lib_repair.rs::l1_the_binary_refuses_exactly_what_the_classifier_names` -> renamed `l1_the_binary_warns_on_exactly_what_the_classifier_names`
- `crates/mt-cli/tests/repair.rs::repair_r0_argv_material_is_refused_naming_mt_repair` (becomes: warns, purge surface `mt repair`)
- `crates/mt-cli/tests/tx_record.rs::a_failing_run_contributes_nothing_to_stdout` (its argv-material case now succeeds: drop that case from the failing list)
- `crates/mt-cli/tests/arg_intake.rs::secmn_mt_u1_after_command_line_guard_purge_recipe` (rc 8 -> 64 from the UTF-8 refusal; the warning and purge block still print first)
- `crates/mt-cli/tests/bh1119_mt_input_parsing.rs::bh1119_mt_i20_argv_classifier_refuses_long_key_base64` (becomes: warned and read, the verb's own result)

Also changing: `crates/mt-cli/tests/refusals.toml` drops its five `§8.2f`
entries (lines 129-133, 269-273, 282-286, 293-297, 304-308) and
`scripts/check-refusal-coverage.sh` drops `"§8.2f"` from `REQUIRED` with a
`# REMOVED 2026-11-30` comment naming this FIX (the list's own convention);
`scripts/mutate-refusals.sh` then has five fewer entries (no edit).
`validate.rs` unit tests on `argv_carrier`/`admitted_form` are unchanged.
Rows that use `--allow-argv-secret` today (17 sites in `refusals.rs`, one each
in `arg_intake.rs`, `lib_repair.rs`, `repair.rs`) pass the neuter run; under
S3 they may change.

## 7. Spec, README, help and CHANGELOG delta

The spec copy has already diverged from engrave (`design/PROVENANCE.md`),
and fixes edit it here; the engrave port is a proposed FOLLOWUP (§12).

- `design/SPEC_mt_v0_1.md` §8.2f (line 2711 on): the heading becomes "A PSBT,
  transaction or mt1 string passed as a COMMAND-LINE ARGUMENT → used as given,
  with a warning"; the refusal sample (2719-2737) is replaced by the warning,
  channel block and purge block of §3; "What the refusal recognises" becomes
  "What the warning recognises"; the `--allow-argv-secret` paragraphs (2888,
  2893) per S3; the "Accept and warn" note's "still describes mt as built"
  sentence is dropped. Line 1213 (repair: "refused before any parse (§8.2f,
  8)") becomes "used as given with the §8.2f warning". Lines 3742 and 4031
  ("never a command-line argument (§8.2f)") become "a file or stdin; a
  command-line argument is used with a warning (§8.2f)". Line 1389: "so
  `mnemonic` warns on the same tokens".
- `README.md` line 10 ("why it never takes a transaction as a command-line
  argument") becomes "and why it warns when a transaction is given as a
  command-line argument"; line 35 drops "bearer material on the command line,"
  from 8's list; line 45 becomes "Input comes from a **file or stdin**; an
  argument is used, with a warning, because it lands in shell history and in
  `ps` for every user on the machine, and this material is bearer."
- `CHANGELOG.md` `## mt-cli [Unreleased]` gains under `### Changed`: "**§8.2f:
  bearer material on argv is used, with a warning** (Brian, 2026-11-29, Batch
  5). A signed transaction, a PSBT, an `mt1` string or an elided chunk given
  as an argument is no longer refused (8): the verb reads it and exits as it
  would for the same input in a file, and stderr carries one warning per such
  argument (position and length, never the value), the private-channel lines
  and the purge recipe." Lines 51 and 87 drop "argv material" / "bearer
  material on argv (§8.2f)" from the 8 lists.
- `--help`: `encode --in` (cli.rs:172-174) "Never a command-line argument:
  §8.2f refuses that, because …" becomes "A transaction given as a
  command-line argument is used with a warning (§8.2f), because …"; the
  `--allow-argv-secret` help per S3. The top-level exit-status line is the
  shared table text and is unchanged.
- Toolkit manual: none (mt has no manual chapter, ruling O1).

## 8. Build order

1. Commit 1 (RED): `tests/argv_accept_warn.rs` rows aw_01-aw_17 and the
   rewritten 18 tests of §6; run §5's command and the full suite once each to
   a file; quote "17 run, 1 passed, 16 failed" in the message.
2. Commit 2 (GREEN): `validate.rs` (`argv_intake` admits without the
   override, skips option values; `command_line_guard` replaced by a
   function returning the warnings; `argv_material_unused_warning` per S3),
   `cli.rs` (warnings printed per §3 item 6, help texts), refusals.toml,
   check-refusal-coverage.sh, SPEC, README, CHANGELOG.
3. Gate (§10) once to a file; counts in the GREEN commit message.

## 9. Coverage map (rule -> rows)

§3.1 -> aw_01-12, aw_17, aw_18-22. §3.2 -> aw_02 (several), aw_06 (elided),
aw_16 (lines), aw_14/15 (S4). §3.3 option value -> aw_11, aw_12; strip ->
aw_01-10; precedence -> aw_17. §3.4 -> aw_01 (byte-identical), aw_02-05.
§3.5 endings -> aw_02 (taken), aw_10/11/12 (not taken), aw_01/07/08/09 (S1).
§3.6 order -> aw_10 (before clap), aw_07 (before the verb's refusal), aw_14
(remedy last). §3.7 -> aw_02 run again with `--quiet` (one assertion in aw_02).
§3.8 -> every row.

## 10. Gate

`coordinator/scripts/build-gate.sh <worktree> origin/main --rows
'binary(argv_accept_warn)' --rows-expect 22 --no-mutation` (section
`[mnemonic-transaction]`: fmt, clippy, nextest, build, shells,
refusal-coverage, refusal-mutation, journeys; exit 3 alone is a pass). Plus
`cargo test --locked --workspace --doc` and `bash ci/docs-only.test.sh`.
Expected nextest total: 715 + 17 new rows; 0 failed.

## 11. STOP points (holder-visible, not decided by §2's sources)

- **S1. The ending when mt reads the token.** The toolkit never reads a
  transaction, so it has no "taken" sentence for one. Cases: a Transaction
  handed to `encode` (aw_01, aw_07); a Transaction handed to an mt1 verb
  (aw_08: it reaches the mt1 reader, which rejects it); an Mt1 handed to
  `encode` (aw_09: encode's reader rejects it as its own output).
  Recommended: `encode` + Transaction -> new sentence "It was taken as
  transaction or PSBT input."; mt1 verb + any token -> "It was taken as mt1
  input."; `encode` + Mt1 -> "It was taken as transaction or PSBT input."
  (it was, and failed). Alternative: kind-mismatch cases take the "not taken"
  ending although the token was read.
- **S2. mt's channel lines** under "  Use a private channel next time:".
  Brian: "the `-` / `--in FILE` form". Recommended, one line per warned kind,
  8 spaces, sorted, deduplicated, `<verb>` the typed verb:
  `mt <verb> --in FILE   (or mt <verb> < FILE)`; with no verb typed (aw_10):
  `mt encode --in FILE   (or mt encode < FILE)` for a Transaction and
  `mt decode --in FILE   (or mt decode < FILE)` for an mt1 kind. Open: the
  exact strings, and whether a kind-mismatched token (aw_08, aw_09) names its
  own kind's verb instead.
- **S3. `--allow-argv-secret`.** It governs nothing else on mt. Options:
  (a) still accepted, changes nothing (the toolkit's ms1 rule, §3.2 item 6),
  help rewritten; (b) as (a) and it silences the warnings; (c) hidden, or
  removed (64). And the two-source warning (`validate.rs:815`, "--allow-argv-secret
  admitted N bytes on argv, and --in was given too.") needs new text when no
  override was typed. Recommended: (a); help "Accepted for compatibility; it
  changes nothing (a bearer string on argv is used with a warning, §8.2f)";
  two-source headline "argument N (L characters) was not read: --in was given
  too. mt read <--in>." with today's body minus the override.
- **S4. "An mt1 prefix of any length" on mt.** Brian's Batch 5 lists it; the
  engrave note says the classifier is unchanged; the toolkit applies it to
  positionals on its four HRP-routing verbs only (item 8), and
  `mt_cli::argv::argv_carrier` is exported to the toolkit, so widening it
  changes the toolkit too. Open: does mt warn (and read) a short positional
  `mt1…`/`mtl…`/`mti…` (aw_15, aw_14's `mt1p`), on which verbs, positionals
  only? Recommended: yes, positionals only, on decode/verify/inspect/repair,
  by a rule in `cli.rs` that leaves `argv_carrier` as exported.
- **S5. Unquoted continuation groups** (`mt repair mt1p 9h8j qq9q qqqq`).
  Open: are later unclassified positionals (a) read as further lines of the
  same set (the toolkit's repair, Batch 5b (2)), giving the reader's parse
  error (2), or (b) left to clap's redacted error (64)? And the remedy line:
  mirror "if these are groups of one string, quote them as one argument: mt
  <verb> '<group> <group> …'" with the typed mt1 verb (`mt repair` when the
  verb reads no mt1)? Recommended: (a), with that text, printed once, last.
- **S6. The no-verb call** (aw_10). After the token is stripped clap prints
  its missing-subcommand help (64). Open: confirm 64 with the help, rather
  than routing a lone mt1 argument to a verb. Recommended: 64, as decided
  for clap errors (§3 item 5).

## 12. FOLLOWUPS (listed in the author's report, not appended here)

See the report `coordinator/agent-reports/fix-mt-argv-1130.md`.
