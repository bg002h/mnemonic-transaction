# FIX: mt's argv guard moves from refuse (8) to accept + warn (Brian Batch 5/5b)

Track: small fix, after W3. FOLLOWUPS: `mt-argv-guard-accept-warn` (line 419)
and its duplicate `mt-argv-accept-warn` (line 420); the unquoted-group part
touches `mt-argv-unquoted-groups` (line 319). Branch `fix/mt-argv-1130` from
`origin/main` c74ace5. Author: Claude Opus 5.5 (claude-opus-5-5), FIX
document only; the build follows on this branch. Folded 2026-11-30 by
fold-fix-mt-argv-b-1130 (Claude Sonnet 5.5, claude-sonnet-5-5) from the
architect's rulings, `coordinator/agent-reports/architect-argv-batch5-1130.md`
section A.

**Status: BUILDABLE. The six points the first draft left open (S1-S6) are
ruled by the architect; §11 maps each to its ruling.** Everything below is
decided by the binding sources in §2 and those rulings.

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
| `crates/mt-cli/src/cli.rs:835` | `encode`: `--in` and admitted material both present: `argv_material_unused_warning`, `--in` wins; becomes the §10.10 refusal (§3 item 3) |
| `crates/mt-cli/src/cli.rs:1768` | `decode`/`verify`/`inspect` input: same two-source rule; becomes one set (§3 item 3) |
| `crates/mt-cli/src/cli.rs:732` (`Command::Repair` arm) and `src/repair.rs:196` | `repair` receives `intake.material` as `RepairRequest::material` |
| `crates/mt-cli/src/validate.rs:762` | `argv_intake`: early return when the override is absent (line 764), else strips the override and every `argv_carrier` token (line 787), keeps a `--flag` of `--flag=<material>` (line 798), joins `admitted_form` values with `\n` |
| `crates/mt-cli/src/validate.rs:815` | `argv_material_unused_warning` (text names `--allow-argv-secret`); DELETED by this FIX |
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

Decided by Brian's Batch 5/5b and by `agent-reports/architect-argv-batch5-1130.md`
(architect, Claude Opus 5.5, claude-opus-5-5; "ruling S1".."S6" below cite its
section A). The architect's texts are the binding ones; where this section
differs from the first draft of this FIX, the architect's ruling wins.

1. **No §8.2f refusal remains.** `command_line_guard` is removed; no argv
   token is refused with 8 for its shape. Every other refusal keeps its exit.
   The one new refusal is the §10.10 two-inputs refusal on `encode` (item 3).
2. **Which tokens warn.** Every token after argv[0] that `argv_carrier`
   names (unchanged classifier, same raw token, same `--flag=value` split)
   gets one warning, in argument order. Also (ruling S4): on
   decode/verify/inspect/repair only, a positional for which the toolkit's
   `mt1_prefixed` (toolkit `argv_shape.rs:352-372`, "an mt1 prefix of any
   length") is true gets the same warning and is taken as mt1 input; the
   function is copied into `cli.rs` with its seven test rows, and
   `argv_carrier` stays exactly as exported (the toolkit uses it in-process,
   tk#239 pins the exports: `argv_carrier`, `admitted_form`, `dense_value`,
   `repair::run`; this FIX must not change them). Not on `encode`, not on an
   option's value. A line read from `-` or `--in` never warns.
3. **What happens to a warned token** ("used as given"):
   - a token that is the value of an option the typed verb defines as taking
     a value (the argument after it, or the value of `--option=value`; the
     list is read from the verb's clap definition: every option (an argument
     with a long name) whose `get_action().takes_values()` is true, clap_builder 4.6.7) stays in argv
     unchanged and clap gives it to that option (engrave I-5); it is warned
     with a "not taken" ending (item 5);
   - every other warned token is stripped from the argv clap sees and handed
     to the verb as input content, in argument order, newline-joined
     (`admitted_form` for a token `argv_carrier` names; the token as typed for
     an `mt1_prefixed` one); a `--flag` of a `--flag=<material>` whose flag
     takes no value is kept, as today;
   - **decode/verify/inspect/repair (rulings S3, S5): the argv material and
     the `-` / `--in` lines form ONE set**, argv material first in argument
     order, then the stdin or file lines. mt's reader orders chunks by index,
     duplicates are accepted by decode and resolved by repair, and a mixed
     set is refused 2 "chunk set id mismatch", so a join is never a wrong
     answer. Once any positional of such a call is warned, every positional
     except a bare `-` is a line of the set (an unclassified one is not
     warned, toolkit §2.1 L251); when the reader then refuses (2), the
     remedy line of item 6 follows. With `-` omitted and argv material present, stdin is not read (today's `(None, Some(material))` arm); `input_endpoint` (`cli.rs:796`) returns `Stdin` when `-` is typed beside argv material, so `same_file_guard` still sees stdin as an input. No `--in`-wins precedence and no
     two-source warning remain: `argv_material_unused_warning`
     (`validate.rs:815`) and its two call sites (`cli.rs:835`, `cli.rs:1768`)
     are DELETED;
   - **encode (ruling S3)**: one transaction is read, so argv material
     together with `--in` or with `-` is mt's existing §10.10 two-inputs
     refusal, exit 64, before any read (a silent or warned pick could cut a
     plate of the wrong transaction). Text, with ({S}, {D}, {F}) =
     (`--in`, `` `--in` names a file``, `the file`) or (`` `-` ``,
     `` `-` names standard input``, `standard input`):
     headline `{S} and argument N name two different inputs`; body
     `{D} and argument N (L characters) is a transaction typed on the command line, and mt reads exactly one input. Picking either one silently could give you the answer for the input you did not mean, at exit 0.`
     then a blank line and `mt refuses rather than choosing for you.`; remedy
     `Drop argument N to read {F}, or drop {S} to read argument N.` The
     warnings, channel lines and purge block print first (the warning takes
     the "not taken" ending). `in_with_dash_guard` (`--in` with `-`, no argv
     material) is unchanged.
4. **Exit status and stdout** are the verb's normal ones for the input it
   read; the warning adds no exit bit. `encode <hex>` prints exactly what
   `encode --in FILE` prints for the same bytes (stdout byte-identical).
   `mt <mt1>` with no verb (ruling S6): the token is stripped, the warning
   prints, then clap's missing-subcommand help, exit 64; no routing.
5. **The warning text** (toolkit §3.2 item 2, verbatim), one line per warned
   argument, N its 0-based position in the raw command line (argv[0] is 0, as
   `clap_error_text` counts), L the raw argument's `chars().count()` (the whole
   token, `--flag=` included), the value never printed:

       warning: argument N (L characters) looks like a bearer string (a signed transaction, a PSBT or an mt1 string); it is now in your shell history. <ENDING>

   `<ENDING>` is chosen by the READER the token was handed to, whatever the
   token's kind (ruling S1; "taken" is true once it is handed over, whatever
   follows): on decode/verify/inspect/repair, a stripped token (a hex token
   too) gets **"It was taken as mt1 input."**; on `encode`, a stripped token
   (an mt1 token too) gets the NEW sentence **"It was taken as transaction or
   PSBT input."** A token not handed over (an option's value, a call with no
   verb, a clap error, a refusal before any read such as §10.10) gets, by
   kind: **"It was not taken as mt1 input; the channel below names what reads
   it."** (Mt1, ElidedMt1, `mt1_prefixed`) or **"It was not taken as a
   transaction or PSBT; the channel below names what reads it."**
   (Transaction).
6. **Order on stderr** (toolkit §3.2 item 5; ruling S2): all warnings first,
   before any other output of the call; then, once, the header
   `  Use a private channel next time:` (two spaces), then one line per warned
   KIND at 8 spaces, sorted, deduplicated:
   - mt1 kinds, on decode|verify|inspect|repair: `mt <verb> --in FILE   (or mt <verb> < FILE)`;
   - mt1 kinds, on `encode` or with no verb: `mt decode --in FILE   (or mt decode < FILE)`;
   - Transaction kind: on `verify` when the token is the `--transaction` value, `mt verify --transaction FILE --in SET   (or mt verify --transaction FILE < SET)`; on any other verb or none, `mt encode --in FILE   (or mt encode < FILE)`;

   (three spaces before `(or`; every line runs as printed with FILE replaced);
   then a blank line and
   `mnemonic_io_lib::remedy::history_purge_block(&purge_surface(argv))` exactly
   as returned (unindented, mt's existing layout), then one blank line; then
   everything the call prints otherwise (clap's error, the verb's warnings,
   report and refusals). **Remedy line, last of all (ruling S5)**, printed only
   when the reader refused (2) and the call holds a warned positional AND at least one later positional that was NOT warned (not named by `argv_carrier` and not `mt1_prefixed`: a continuation group): `if these are groups of one string, quote them as one argument: mt <verb> '<group> <group> …'` (`<verb>` the typed mt1 verb). The warnings (ending "not taken") print once clap's parse is known (to choose the ending) and before anything else is written, including the UTF-8 refusal of `validate.rs` `utf8_argv_guard`, which runs before clap (row `secmn_mt_u1` assumes this).

   A message that names a value this call already warned about (the §1.1e/§1.1 `cannot read the --in/--transaction value (argument N, L characters)` refusal, and `clap_error_text` for that argument) prints without its own purge block and without its 'mt does not print that value back. If it held ... purge it as below ...' paragraph: the warning's channel lines and purge block have run (toolkit SPEC_repair_move §2.1 L262 as extended by the architect). One purge block per call.
7. **`--quiet` and `--json` do not suppress it** (help text today: "Warnings
   and refusals are never suppressed"). It is stderr only.
8. **Nothing is echoed**: no warning, block, clap error or verb message prints
   16 or more consecutive characters of a warned token (each row asserts it).
   A dense path value a message must show reads `the --in value (argument N, L
   characters)` (the built form of mt's `shown_path`).
9. **`--allow-argv-secret` (ruling S3)** stays accepted on all five verbs and
   changes nothing: no behaviour, no silencing of the warning.

## 4. Holder-visible texts

All decided: the warning line and its endings (§3 item 5); the channel header
and the three channel lines (§3 item 6); the purge block (unchanged shared
text, surface from `purge_surface`); the §10.10 encode refusal (§3 item 3);
the remedy line (§3 item 6); the `--allow-argv-secret` help, exactly (ruling S3), on decode/verify/inspect (`cli.rs:108-123`), encode (`:291-306`) and
repair (`:392-396`):

    Accepted for compatibility; it changes nothing. A transaction, PSBT or mt1 string given as an argument is used as given, with a warning (§8.2f).

Removed texts: the §8.2f refusal (`validate.rs:953-995`: "<what> was passed as
a command-line argument (N characters)", its body and "Then re-run:  mt
<verb> < file"), and the two-source warning ("--allow-argv-secret admitted N
bytes on argv, and --in was given too. mt read <path>.", its body).


## 5. RED rows

New file `crates/mt-cli/tests/argv_accept_warn.rs` (test binary
`mt-cli::argv_accept_warn`), public vector `even` (6 strings of 87, raw hex
444; elided set: 87 then five of 76). Node verbs run `--offline`; `repair`'s
stdout is a pipe. "Today" is c74ace5's output from the probe (rc, then
stderr's first line). Every row also asserts stdout's line count and
"echoes nothing" (§3 item 8); every GREEN row that warns also asserts the
channel header, its line(s) (§3 item 6; the per-row lines named below), the
blank line and the purge block (surface per `purge_surface`), in that order
after the warnings. The "today" column of the three NEW rows and of
aw_08/09/10/14/15/17 was re-run on origin/main 915b917 by
fold-fix-mt-argv-b-1130 (`design/FIX_mt_argv_1130/red-probe.sh`, log
`/scratch/cache/fold-mt-argv-b.red.log`) and agrees.

| row (test fn) | command (`mt …`) | today (c74ace5) | GREEN |
|---|---|---|---|
| `mt_argv_aw_01_encode_positional_hex_used_and_warned` | `encode --offline --input-value 0:50 <hex>` | rc 8, 0 lines; `mt encode: REFUSED — §8.2f, a transaction was passed as a command-line argument (444 characters)` | rc 0, 6 lines, stdout byte-identical to `encode --offline --input-value 0:50 --in FILE`; warning N=5, L=444, "It was taken as transaction or PSBT input."; channel line `mt encode --in FILE   (or mt encode < FILE)` |
| `mt_argv_aw_02_decode_positional_set_used_and_warned` | `decode --offline <s1> … <s6>` | rc 8, 0 lines; `mt decode: REFUSED — §8.2f, an mt1 set was passed as a command-line argument (87 characters)` | rc 0, 1 line (the hex); six warnings N=3..8, L=87, "It was taken as mt1 input." |
| `mt_argv_aw_03_verify_positional_set_used_and_warned` | `verify <s1> … <s6>` | rc 8; `mt verify: REFUSED — §8.2f, an mt1 set …(87 characters)` | rc 0; six warnings N=2..7; then `mt verify: OK — 6 chunks, set 0x2dcf2, transaction re-derives.` |
| `mt_argv_aw_04_inspect_positional_set_used_and_warned` | `inspect --offline <s1> … <s6>` | rc 8; `mt inspect: REFUSED — §8.2f, …(87 characters)` | rc 0, 11 report lines; six warnings N=3..8 |
| `mt_argv_aw_05_repair_positional_set_used_and_warned` | `repair <s1> … <s6>` | rc 8; `mt repair: REFUSED — §8.2f, …(87 characters)` | rc 0, 6 lines (the set); six warnings N=2..7; then `mt repair: no correction applied — …` |
| `mt_argv_aw_06_decode_elided_set_used_and_warned` | `decode --offline <e1> … <e6>` | rc 8; `mt decode: REFUSED — §8.2f, an mt1 set …(87 characters)` | rc 0, 1 line; six warnings (L=87, then 76 x5), "It was taken as mt1 input." |
| `mt_argv_aw_07_encode_psbt_shape_used_and_warned` | `encode --offline --input-value 0:50 cHNidP8BAHECAAAAAQ` + 80 `A` | rc 8; `mt encode: REFUSED — §8.2f, a transaction … (98 characters)` | rc 2; warning N=5, L=98, "It was taken as transaction or PSBT input."; the encode channel line; then `mt encode: REFUSED — §8.2e, input carries the PSBT magic but does not parse` |
| `mt_argv_aw_08_decode_positional_hex_used_and_warned` | `decode --offline <hex>` | rc 8; `mt decode: REFUSED — §8.2f, a transaction … (444 characters)` | rc 2; warning N=3, L=444, "It was taken as mt1 input."; channel line `mt encode --in FILE   (or mt encode < FILE)`; then `mt decode: REFUSED — §1.1e, this input is not an mt1 set (1 line(s), none of them mt1)` |
| `mt_argv_aw_09_encode_positional_mt1_used_and_warned` | `encode --offline --input-value 0:50 <s1>` | rc 8; `mt encode: REFUSED — §8.2f, an mt1 set … (87 characters)` | rc 2; warning N=5, L=87, "It was taken as transaction or PSBT input."; channel line `mt decode --in FILE   (or mt decode < FILE)`; then ``mt encode: REFUSED — §8.2e, input is 1 `mt1` string — that is mt encode's OUTPUT, not its input`` |
| `mt_argv_aw_10_no_verb_warns_not_taken` | `<s1>` (no verb) | rc 8; `mt encode: REFUSED — §8.2f, an mt1 set … (87 characters)` | rc 64; warning N=1, L=87, "It was not taken as mt1 input; the channel below names what reads it."; channel line `mt decode --in FILE   (or mt decode < FILE)`; purge surface `mt`; then clap's missing-subcommand help (`The mt CLI — …`) |
| `mt_argv_aw_11_label_value_used_and_warned` | `encode --offline --input-value 0:50 --in FILE --to-label <s1>` | rc 8; `mt encode: REFUSED — §8.2f, an mt1 set … (87 characters)` | rc 0, 6 lines; warning N=8, L=87, "It was not taken as mt1 input; …"; the legend names the label by position |
| `mt_argv_aw_12_in_value_used_and_warned` | `decode --offline --in <s1>` | rc 8; `mt decode: REFUSED — §8.2f, an mt1 set … (87 characters)` | rc 32; warning N=4, L=87, "not taken" ending; then `cannot read the --in value (argument 4, 87 characters)` with no value printed; stderr contains `TO PURGE WHAT ALREADY LEAKED` exactly once and no `as below` |
| `mt_argv_aw_13_override_is_accepted_and_changes_nothing` | `decode --offline --allow-argv-secret <s1> … <s6>` | rc 0, 1 line, no warning | rc 0, same stdout; six warnings N=4..9, "It was taken as mt1 input." (the override does not silence them) |
| `mt_argv_aw_14_unquoted_groups_warn_and_name_the_remedy` | `repair mt1p 9h8j qq9q qqqq` | rc 64; `error: unexpected argument 3 (4 characters) found` | rc 2; one warning N=2, L=4, taken as mt1 input (the other three are lines of the set, unwarned); channel line `mt repair --in FILE   (or mt repair < FILE)`; then `mt repair: REFUSED — §3b, the full string is only 4 characters`; last line `if these are groups of one string, quote them as one argument: mt repair '<group> <group> …'` |
| `mt_argv_aw_15_short_mt1_prefix_positional` | `decode --offline mt1abc` | rc 64; `error: argument 3 (6 characters) is not a value mt accepts for '[-]'` | rc 2; warning N=3, L=6, "It was taken as mt1 input."; then `mt decode: REFUSED — §3b, the full string is only 6 characters` |
| `mt_argv_aw_16_stdin_and_in_lines_never_warn` (guard) | `decode --offline - < FILE`; `decode --offline --in FILE` | rc 0, 1 line, no warning (both) | unchanged: PASS today and GREEN |
| `mt_argv_aw_17_in_file_and_argv_material_are_one_set` | `decode --offline --in FILE <s1>` (FILE = s2..s6) | rc 8; `mt decode: REFUSED — §8.2f, an mt1 set … (87 characters)` | rc 0, 1 line; warning N=5, L=87, taken; no two-source warning (the set is s1 plus FILE's five; a duplicated set also gives rc 0) |
| `mt_argv_aw_23_encode_argv_with_in_is_two_inputs` (NEW) | `encode --offline --input-value 0:50 --in even.hex <hex>` | rc 8; `mt encode: REFUSED — §8.2f, a transaction was passed as a command-line argument (444 characters)` | rc 64; warning N=7, L=444, "It was not taken as a transaction or PSBT; the channel below names what reads it."; encode channel line; purge block; then `mt encode: REFUSED — §10.10, --in and argument 7 name two different inputs` |
| `mt_argv_aw_24_encode_argv_with_dash_is_two_inputs` (NEW) | `encode --offline --input-value 0:50 - <hex>`, stdin even.hex | rc 8; same §8.2f line | rc 64; warning N=6, "not taken"; then ``mt encode: REFUSED — §10.10, `-` and argument 6 name two different inputs`` |
| `mt_argv_aw_25_repair_in_file_and_argv_material_are_one_set` (NEW) | `repair --in FILE <s1>` (FILE = s2..s6) | rc 8; `mt repair: REFUSED — §8.2f, an mt1 set … (87 characters)` | rc 0, 6 lines (index order); warning N=4, L=87, taken |
| `mt_argv_aw_26_group_size_value_warns_and_is_not_a_number` (NEW) | `encode --offline --group-size <s1>` | rc 8; `mt encode: REFUSED — §8.2f, an mt1 set was passed as a command-line argument (87 characters)` | rc 64; warning N=4, L=87, "not taken" ending; decode channel line; one purge block; then `error: argument 4 (87 characters) is not a value mt accepts for '--group-size <N>'`; `TO PURGE` exactly once |
| `mt_argv_aw_27_five_whole_strings_get_no_quote_remedy` (NEW) | `decode --offline <s1> … <s5>` | rc 8; `mt decode: REFUSED — §8.2f, an mt1 set was passed as a command-line argument (87 characters)` | rc 2; five warnings N=3..7, taken; `mt decode: REFUSED — §1.1, the set does not verify`; no `quote them as one argument` line |
| `mt_argv_aw_28_verify_transaction_value_warns_with_verify_channel` (NEW) | `verify --in FILE --transaction <hex>` | rc 8; `mt verify: REFUSED — §8.2f, a transaction was passed as a command-line argument (444 characters)` | rc 32; warning N=5, L=444, "It was not taken as a transaction or PSBT; the channel below names what reads it."; channel line `mt verify --transaction FILE --in SET   (or mt verify --transaction FILE < SET)`; one purge block; then `mt verify: REFUSED — §1.1, cannot read the --transaction value (argument 5, 444 characters)` |

Command for the rows (builder, RED then GREEN, once to a file):

    cargo nextest run --locked -j 6 -p mt-cli --test argv_accept_warn --no-fail-fast

Expected RED: 28 run (aw_01-28), aw_16 passes, each other row fails at its rc or warning assertion (the moved rows aw_18-22 assert the warning line, absent today); GREEN: 28 passed. (aw_18-22 are the moved rows of §6; `--rows-expect 28`.)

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
- `lib_repair.rs::l1_the_binary_refuses_exactly_what_the_classifier_names` -> renamed, see the next list
- `crates/mt-cli/tests/repair.rs::repair_r0_argv_material_is_refused_naming_mt_repair` (becomes: warns, purge surface `mt repair`)
- `crates/mt-cli/tests/tx_record.rs::a_failing_run_contributes_nothing_to_stdout` (its argv-material case now succeeds: drop that case from the failing list)
- `crates/mt-cli/tests/arg_intake.rs::secmn_mt_u1_after_command_line_guard_purge_recipe` (rc 8 -> 64 from the UTF-8 refusal; the warning and purge block still print first)
- `crates/mt-cli/tests/bh1119_mt_input_parsing.rs::bh1119_mt_i20_argv_classifier_refuses_long_key_base64` (becomes: warned and read, the verb's own result)
- `crates/mt-cli/tests/refusals.rs::material_on_argv_beside_an_in_file_is_warned_about_not_dropped` (the two-source warning is deleted: `encode --allow-argv-secret <hex> --in FILE` becomes the §10.10 refusal, exit 64, text of §3 item 3; assert it, and that no `--in was given too` prints). Not in the neuter list: found by the architect's ruling S3, the builder runs the full suite once after GREEN and rewrites any other row that asserts a silent stderr under `--allow-argv-secret` (it now also warns).

Also changing: `crates/mt-cli/tests/refusals.toml` drops its five `§8.2f`
entries (lines 129-133, 269-273, 282-286, 293-297, 304-308) and
`scripts/check-refusal-coverage.sh` drops `"§8.2f"` from `REQUIRED` with a
`# REMOVED 2026-11-30` comment naming this FIX (the list's own convention);
`scripts/mutate-refusals.sh` then has five fewer entries (no edit).
`validate.rs` unit tests on `argv_carrier`/`admitted_form` are unchanged.
Rows that use `--allow-argv-secret` today (17 sites in `refusals.rs`, one each
in `arg_intake.rs`, `lib_repair.rs`, `repair.rs`) pass the neuter run; under
ruling S3 the flag is accepted and changes nothing, so they keep their exit
status and stdout and now also carry the warning on stderr.
`the_argv_override_is_documented_on_every_verb` keeps passing (the help still
names the flag, with the §4 text). Unit tests for the copied `mt1_prefixed`
(seven rows, from the toolkit) are added in `cli.rs`.

- `refusals.rs::unclassified_bearer_spellings_reach_clap_and_are_never_echoed`: the spelling `five confusables` is `mt1_prefixed`; on decode/verify/inspect/repair it is warned (W-b, taken) and read by the verb, so it leaves this grid for those four verbs (it stays on encode); the grid becomes 7x1 + 6x4 rows.
- `lib_repair.rs::l1_the_binary_refuses_exactly_what_the_classifier_names` -> `l1_the_binary_warns_on_what_the_classifier_or_the_mt1_prefix_names`: `mt verify <t>` warns iff `argv_carrier(t).is_some()` or t is in a literal list in the test of the seven mt1-prefixed tokens (`five confusables`, `mt1-2026-08-23-cold-storage-transfer-copy-for-the-bank-box`, `mt1-plates-scanned-twenty-third-august-at-the-bank`, `mtl-transfer-to-the-cold-wallet-at-the-safe-deposit`, `MTL quarterly payment …`, `mt1 quarterly payment …`, `m t 1 quarterly payment …`; no new export).
- After GREEN the builder runs the full suite once and lists every other row that changed, with its reason, in the GREEN commit.

## 7. Spec, README, help and CHANGELOG delta

The spec copy has already diverged from engrave (`design/PROVENANCE.md`),
and fixes edit it here; the engrave port is a proposed FOLLOWUP (§12).

- `design/SPEC_mt_v0_1.md` §8.2f (line 2711 on): the heading becomes "A PSBT,
  transaction or mt1 string passed as a COMMAND-LINE ARGUMENT → used as given,
  with a warning"; the refusal sample (2719-2737) is replaced by the warning,
  channel block and purge block of §3; "What the refusal recognises" becomes
  "What the warning recognises"; the `--allow-argv-secret` paragraphs (2888,
  2893) become "accepted for compatibility; it changes nothing" (§4); the
  two-source text (`--in` wins, the warning naming the override) is replaced by
  the one-set rule and the encode §10.10 refusal (§3 item 3); the S4 rule (an
  `mt1` prefix of any length, positionals of the four mt1 verbs) and the S5
  remedy line are added; the "Accept and warn" note's "still describes mt as built"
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
  `--allow-argv-secret` help of §4 (exact text). The top-level exit-status line is the
  shared table text and is unchanged.
- Toolkit manual: NOT in this repo and not edited here. The earlier "none (ruling
  O1)" was wrong: toolkit master has `docs/manual/src/40-cli-reference/47-mt.md`
  (202bd700), L33, L40-58, L92 state the refusal. The architect's replacement
  texts go to the toolkit lane, in the toolkit PR after mt-cli 0.3.0 (tk#233
  carries the mt chapter): L33 `From \`--in <PATH>\` or stdin. A transaction or an mt1 string given as an argument is used as given, with a warning on stderr (below).`
  plus the rest of the cell unchanged; L40 heading `### Bearer material on argv is used, with a warning {#mt-argv-guard}`;
  L42-53 the transcript re-captured from mt-cli 0.3.0 (`mt verify <s1>` ... `$ echo $?` `0`);
  L55-60 `The warning never prints the argument back; it names the private channel and prints a per-shell recipe to purge the leaked line from history. \`--allow-argv-secret\` is accepted and changes nothing.`;
  L92 `Accepted for compatibility; it changes nothing (see [above](#mt-argv-guard))`;
  L170, L207, L257: `Accepted for compatibility; it changes nothing` (the L92 text without the link); L298: drop `an argument carrying bearer material, ` (the exit table's renumbering is the exit-spec lane's). The proposed FOLLOWUPS line tk-manual-mt-argv-accept-warn spans `L33, L40-60, L92, L170, L207, L257, L298`.
  Waived until W4: the re-captured transcript needs the unreleased mt-cli 0.3.0 build.

## 8. Build order

1. Commit 1 (RED): `tests/argv_accept_warn.rs` rows aw_01-aw_17, aw_23-28, the moved rows aw_18-22 and
   the rewritten tests of §6; run §5's command and the full suite once each to
   a file; quote "28 run, 1 passed, 27 failed" and the log path in the message.
2. Commit 2 (GREEN): `validate.rs` (`argv_intake` admits without the
   override, skips option values; `command_line_guard` replaced by a
   function returning the warnings; `argv_material_unused_warning` deleted),
   `cli.rs` (warnings printed per §3 item 6, the one-set join, the encode §10.10
   refusal, `mt1_prefixed` with its seven rows, help texts), refusals.toml,
   check-refusal-coverage.sh, SPEC, README, CHANGELOG.
3. Gate (§10) once to a file; counts in the GREEN commit message.

## 9. Coverage map (rule -> rows)

§3.1 -> aw_01-12, aw_17, aw_18-22, aw_25. §3.2 -> aw_02 (several), aw_06 (elided),
aw_16 (lines), aw_14/15 (S4). §3.3 option value -> aw_11, aw_12; strip ->
aw_01-10; one set -> aw_17, aw_25; encode two inputs -> aw_23, aw_24; override changes nothing -> aw_13. §3.4 -> aw_01 (byte-identical), aw_02-05.
§3.5 endings -> aw_02 (taken), aw_10/11/12 (not taken), aw_01/07/08/09 (S1), aw_23/24 (refusal before any read).
§3.6 order -> aw_10 (before clap), aw_07 (before the verb's refusal), aw_14
(remedy last). §3.7 -> aw_02 run again with `--quiet` (one assertion in aw_02).
§3.6 one purge block -> aw_12, aw_26, aw_28; remedy condition -> aw_14, aw_27; verify channel line -> aw_28. §3.8 -> every row.

## 10. Gate

`coordinator/scripts/build-gate.sh <worktree> origin/main --rows
'binary(argv_accept_warn)' --rows-expect 28 --no-mutation` (section
`[mnemonic-transaction]`: fmt, clippy, nextest, build, shells,
refusal-coverage, refusal-mutation, journeys; exit 3 alone is a pass). Plus
`cargo test --locked --workspace --doc` and `bash ci/docs-only.test.sh`.
Expected nextest total: 715 + 23 new rows (aw_01-17 and aw_23-28 are new, the five moved rows aw_18-22 are net 0) + 1 unit test (`mt1_prefix_any_length_and_confusables` in `cli.rs`) = 739; 0 failed.

## 11. The first draft's STOP points, each closed by a ruling

All six are ruled by the architect (`coordinator/agent-reports/architect-argv-batch5-1130.md`
section A); no point is open. None needs Brian.

| point | closed by | where it is now |
|---|---|---|
| S1 the ending when mt reads the token | ruling S1 (the ending names the reader; encode gets the NEW "It was taken as transaction or PSBT input.") | §3 item 5; rows aw_01, 07, 08, 09 |
| S2 mt's channel lines | ruling S2 (three lines, verb-keyed, kind-mismatch names the reader's kind line as in §3 item 6) | §3 item 6; rows aw_01, 08, 09, 10, 14 |
| S3 `--allow-argv-secret`, its help, the two-source warning | ruling S3 (accepted, changes nothing; exact help; two-source warning DELETED; one set on the mt1 verbs; §10.10 refusal on encode) | §3 items 3 and 9, §4; rows aw_13, 17, 23, 24, 25 |
| S4 "an mt1 prefix of any length" | ruling S4 (`mt1_prefixed` copied into cli.rs; positionals of decode/verify/inspect/repair only; `argv_carrier` unchanged) | §3 item 2; rows aw_14, 15 |
| S5 unquoted continuation groups, remedy verb | ruling S5 (once any positional is warned every positional except bare `-` is a line of the set; remedy line with `mt <verb>`, last) | §3 items 3 and 6; row aw_14 |
| S6 the no-verb call | ruling S6 (64 with clap's missing-subcommand help after the warning; no routing) | §3 item 4; row aw_10 |

Library exports are unchanged (`argv_carrier`, `admitted_form`,
`dense_value`, `repair::run`; tk#239 pins them).

## 12. FOLLOWUPS (listed in the author's report, not appended here)

See the report `coordinator/agent-reports/fix-mt-argv-1130.md`.
