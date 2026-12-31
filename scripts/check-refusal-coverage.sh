#!/usr/bin/env bash
# The exhaustiveness gate: refusals.toml and the tests are a BIJECTION.
#
# A refusal cannot be added and silently go untested, and a refusal test cannot
# exist without an entry saying which rule it proves.
#
# THE INPUT IS A COMMITTED LIST, NOT A PARSER OVER §8, and that is three
# findings with one cause:
#
#   - §8's numbering contains NON-refusals. §8.2 (script validity, removed) and
#     §8.8 are numbered items that are not v0.1 refusals; §8.7 and §8.7c are
#     pointers to deferred `mt qr` material. A script counting `^\d+[a-z]?\. `
#     in §8 would demand tests for four things that cannot fire.
#   - A REAL REFUSAL LIVES OUTSIDE §8's NUMBERING. §6a's value-mismatch refusal
#     is normative and is not a numbered §8 item, so a §8-numbering script is
#     STRUCTURALLY UNABLE TO SEE IT -- the one class this gate exists to prevent.
#   - The spec is in a DIFFERENT REPOSITORY, so a parser had no file to read.
#
# WHAT THIS DOES NOT COVER. It cannot tell whether the LIST is complete against
# the spec -- only a human comparing it to §8 can, and the list was seeded from
# the implementation plan for exactly that reason. It checks the coupling, not
# the ruling.
set -euo pipefail
cd "$(dirname "$0")/.."

TOML=crates/mt-cli/tests/refusals.toml

python3 - "$TOML" <<'PY'
import re, sys, os

toml_path = sys.argv[1]
text = open(toml_path).read()
entries = []
for b in text.split("[[refusal]]")[1:]:
    f = dict(re.findall(r'^\s*(spec|test|check|class)\s*=\s*"([^"]+)"', b, re.M))
    missing = {"spec", "test", "check", "class"} - set(f)
    if missing:
        sys.exit(f"FAIL: an entry is missing {sorted(missing)}:\n{b.strip()[:200]}")
    entries.append(f)

if not entries:
    sys.exit("FAIL: refusals.toml lists no refusals")

# EVERY suite, not one file. Scanning only refusals.rs meant a refusal test
# placed one file away was invisible -- and one already was:
# encode.rs::refuses_a_hex_encoded_psbt_by_name, a genuine §8.2e refusal that
# went the whole of P5 with no entry and no mutation control. An independent
# review proved the gap by adding an undeclared test to encode.rs and watching
# this gate report no problem.
import glob
declared = {}          # test name -> file it lives in
for path in sorted(glob.glob("crates/*/tests/*.rs")):
    body = open(path).read()
    for m in re.finditer(r"^fn ([a-z0-9_]+)\(\)(?:.|\n)*?(?=\n#\[test\]|\n/// |\Z)", body, re.M):
        declared[m.group(1)] = (path, m.group(0))

# Exempt by NAME, and only with a stated reason that a reader can check. An
# exemption list is safer than a cleverer heuristic: it is visible in the diff.
EXEMPT = {
    "mt_half_signed_multisig_verify_fast_path":
        "verify's second call of multisig_complete_guard; mt_half_signed_multisig_accepted is the entry for the check",
    "mt_half_signed_bare_multisig_verify_fast_path":
        "verify's second call of bare_signatures_complete_guard; mt_half_signed_bare_multisig_is_refused is the entry for the check",
    "mt_verify_half_signed_refusal_keeps_the_other_findings":
        "the warnings beside verify's §8.1 refusal; mt_half_signed_multisig_accepted is the entry for the check",
    "mt_verify_bare_refusal_keeps_the_sighash_finding":
        "the warnings beside verify's §8.6 refusal; mt_half_signed_bare_multisig_is_refused is the entry for the check",
    "mt_legend_label_newline":
        "a usage refusal (64) of a flag value, judged before any input; not a §8 refusal of a transaction",
    "a1mt1_ms1_written_forms_are_refused":
        "pins further written forms against the §8.9 ms1 refusal of refusals.toml; adds no guard",
    "sighash_explanation_distinguishes_input_and_output_scope":
        "pins the wording of refusals.toml entry refuses_a_signature_that_is_not_sighash_all (§8.6a) per flag; adds no guard",
    "reader_unknown_signature_size_is_refused_as_unsigned":
        "pins refusals.toml entry refuses_a_satisfaction_carrying_no_signature (§8.6b) on unknown signature sizes; adds no guard",
    "in_dash_r8_empty_stdin_text":
        "pins an existing refusal reached through `--in -` or `--transaction -` (FIX_in_dash_stdin); adds no guard",
    "stdio_r15_in_file_and_dash_still_two_inputs":
        "pins or re-words an existing refusal (FIX_stdio_contract); adds no guard",
    "stdio_r16_in_file_before_j2":
        "pins or re-words an existing refusal (FIX_stdio_contract); adds no guard",
    "stdio_r18_transaction_unsupported_before_j2":
        "pins or re-words an existing refusal (FIX_stdio_contract); adds no guard",
    "stdio_r19_repair_in_file_and_dash_dash_two_inputs":
        "pins or re-words an existing refusal (FIX_stdio_contract); adds no guard",
    "stdio_r31_out_dash_world_readable_refused":
        "pins or re-words an existing refusal (FIX_stdio_contract); adds no guard",
    "stdio_r34_encode_json_out_dash_refused":
        "pins or re-words an existing refusal (FIX_stdio_contract); adds no guard",
    "stdio_r52_in_equals_out_still_refused":
        "pins or re-words an existing refusal (FIX_stdio_contract); adds no guard",
    "stdio_r53_out_dev_stdin_still_refused":
        "pins or re-words an existing refusal (FIX_stdio_contract); adds no guard",
    "stdio_r54_stdout_same_as_stdin_still_refused":
        "pins or re-words an existing refusal (FIX_stdio_contract); adds no guard",
    "stdio_r61_decode_cannot_read_the_in_file":
        "pins or re-words an existing refusal (FIX_stdio_contract); adds no guard",
    "stdio_r62_encode_cannot_read_the_in_file":
        "pins or re-words an existing refusal (FIX_stdio_contract); adds no guard",
    "stdio_r63_verify_cannot_read_the_transaction_file":
        "pins or re-words an existing refusal (FIX_stdio_contract); adds no guard",
    "stdio_r64_verify_inspect_repair_cannot_read_the_in_file":
        "pins or re-words an existing refusal (FIX_stdio_contract); adds no guard",
    "stdio_r65_dense_in_named_by_flag":
        "pins or re-words an existing refusal (FIX_stdio_contract); adds no guard",
    "stdio_r66_dot_slash_dash_cannot_read_the_in_file":
        "pins or re-words an existing refusal (FIX_stdio_contract); adds no guard",
    "in_dash_r11_encode_in_dash_beside_argument_remedy":
        "pins an existing refusal reached through `--in -` or `--transaction -` (FIX_in_dash_stdin); adds no guard",
    "in_dash_r12_transaction_dash_read_failure":
        "pins an existing refusal reached through `--in -` or `--transaction -` (FIX_in_dash_stdin); adds no guard",
    "mt_argv_aw_07_encode_psbt_shape_used_and_warned":
        "asserts the verb's own existing refusal after the §8.2f warning (the 11-30 argv fix); adds no guard",
    "mt_argv_aw_08_decode_positional_hex_used_and_warned":
        "asserts the verb's own existing refusal after the §8.2f warning (the 11-30 argv fix); adds no guard",
    "mt_argv_aw_09_encode_positional_mt1_used_and_warned":
        "asserts the verb's own existing refusal after the §8.2f warning (the 11-30 argv fix); adds no guard",
    "mt_argv_aw_14_unquoted_groups_warn_and_name_the_remedy":
        "asserts the verb's own existing refusal after the §8.2f warning (the 11-30 argv fix); adds no guard",
    "mt_argv_aw_15_short_mt1_prefix_positional":
        "asserts the verb's own existing refusal after the §8.2f warning (the 11-30 argv fix); adds no guard",
    "mt_argv_aw_27_five_whole_strings_get_no_quote_remedy":
        "asserts the verb's own existing refusal after the §8.2f warning (the 11-30 argv fix); adds no guard",
    "mt_argv_aw_28_verify_transaction_value_warns_with_verify_channel":
        "asserts the verb's own existing refusal after the §8.2f warning (the 11-30 argv fix); adds no guard",
    "material_on_argv_beside_an_in_file_is_the_two_inputs_refusal":
        "the same guard as refusals.toml entry mt_argv_aw_23_encode_argv_with_in_is_two_inputs, through the override",
    "i22_unfinalized_psbt_remedy_names_hex_field":
        "remedy-text pin; the guard is covered by refusals.toml entry refuses_an_unfinalized_psbt",
    "i22_txid_remedy_names_hex_field":
        "remedy-text pin; the guard is covered by refusals.toml entry refuses_a_pasted_txid_by_name",
    "i22_txid_remedy_reading_verbs_point_to_inspect":
        "remedy-text pin; the guard is covered by refusals.toml entry a_pasted_txid_is_named_on_every_verb",
    "bh1119_mt_g_verify_mismatch_prints_no_ok":
        "asserts notice/verdict ordering around an existing refusal; adds no guard",
    "bh1119_mt_g_verify_missing_transaction_prints_no_ok":
        "asserts notice/verdict ordering around an existing refusal; adds no guard",
    "bh1119_mt_g_verify_refusal_keeps_the_notices":
        "asserts notice/verdict ordering around an existing refusal; adds no guard",
    "ordinary_amounts_parse":
        "the CONTROL for §8.2c's amount parser -- it asserts a legitimate amount "
        "is NOT refused, so it names a §-refusal in order to check its absence",
    "refuses_beyond_the_budget":
        "mt-codec BCH t=4 correction limit, not a §8 refusal -- it matches the "
        "naming convention by coincidence and asserts on a codec error",
    "bughunt_mt_04_cli_count_mismatch_refusal":
        "mt-codec's chunk-count check (Error::CountMismatch, bughunt #4), "
        "reached through explain_failure's generic §1.1 fallback like "
        "SetIdMismatch -- there is no CLI guard fn for mutate-refusals.sh to "
        "neuter; the codec check is held by the codec row "
        "bughunt_mt_04_count_mismatch_variant_and_text and the mutation gate",
    "bughunt_mt_01b_keyless_scriptpath_refusal_text":
        "bughunt #1 witness shape that must reach §8.6b's has_signature_guard; the guard is held in refusals.toml by refuses_a_satisfaction_carrying_no_signature, and this row pins the shape that once bypassed it",
    "bughunt_mt_01c_keyless_scriptpath_with_annex_refused":
        "bughunt #1 witness shape that must reach §8.6b's has_signature_guard; the guard is held in refusals.toml by refuses_a_satisfaction_carrying_no_signature, and this row pins the shape that once bypassed it",
    "bughunt_mt_01e_p2wsh_keyless_64_byte_script_refused":
        "bughunt #1 witness shape that must reach §8.6b's has_signature_guard; the guard is held in refusals.toml by refuses_a_satisfaction_carrying_no_signature, and this row pins the shape that once bypassed it",
    "bughunt_mt_01f_p2wsh_keyless_65_byte_script_refused":
        "bughunt #1 witness shape that must reach §8.6b's has_signature_guard; the guard is held in refusals.toml by refuses_a_satisfaction_carrying_no_signature, and this row pins the shape that once bypassed it",
    "bughunt_mt_01i_p2wsh_keyless_65_byte_script_ending_01_refused":
        "bughunt #1 witness shape that must reach §8.6b's has_signature_guard; the guard is held in refusals.toml by refuses_a_satisfaction_carrying_no_signature, and this row pins the shape that once bypassed it",
    "bughunt_mt_01j_two_element_scriptpath_der_shaped_script_refused":
        "bughunt #1 witness shape that must reach §8.6b's has_signature_guard; the guard is held in refusals.toml by refuses_a_satisfaction_carrying_no_signature, and this row pins the shape that once bypassed it",
    "bughunt_mt_02b_64_byte_ecdsa_sighash_none_refusal_text":
        "bughunt #2/#3 signature shape that must reach §8.6a's sighash_all_guard; the guard is held in refusals.toml by refuses_a_signature_that_is_not_sighash_all, and this row pins the shape that once bypassed it",
    "bughunt_mt_02c_73_byte_ecdsa_sighash_none_still_refused":
        "bughunt #2/#3 signature shape that must reach §8.6a's sighash_all_guard; the guard is held in refusals.toml by refuses_a_signature_that_is_not_sighash_all, and this row pins the shape that once bypassed it",
    "bughunt_mt_03b_p2sh_op0_sighash_none_still_refused":
        "bughunt #2/#3 signature shape that must reach §8.6a's sighash_all_guard; the guard is held in refusals.toml by refuses_a_signature_that_is_not_sighash_all, and this row pins the shape that once bypassed it",
    "bughunt_mt_01k_p2wsh_keyless_der_shaped_64_byte_script_refused":
        "bughunt #1 witness shape that must reach §8.6b's has_signature_guard; the guard is held in refusals.toml by refuses_a_satisfaction_carrying_no_signature, and this row pins the shape that once bypassed it",
    "bughunt_mt_01m_taproot_scriptpath_65_byte_none_refused":
        "bughunt #2/#3 signature shape that must reach §8.6a's sighash_all_guard; the guard is held in refusals.toml by refuses_a_signature_that_is_not_sighash_all, and this row pins the shape that once bypassed it",
    "bughunt_mt_03g_truncated_pushdata4_refused":
        "bughunt #1 witness shape that must reach §8.6b's has_signature_guard; the guard is held in refusals.toml by refuses_a_satisfaction_carrying_no_signature, and this row pins the shape that once bypassed it",
    "s2_a_taproot_65_byte_sighash_none_refused":
        "bughunt #2/#3 signature shape that must reach §8.6a's sighash_all_guard; the guard is held in refusals.toml by refuses_a_signature_that_is_not_sighash_all, and this row pins the shape that once bypassed it",
    "bughunt_mt_07d_second_full_line_supplies_the_prefix":
        "the main path's §1.1 unreadable-string refusal, reached through "
        "explain_failure (it returns Refusal, so mutate-refusals.sh has no "
        "neutral return for it) once a later full line supplies the elided "
        "prefix (QC2 option c); the choice of line is held by row 07d itself",
    "c1_decode_refuses_recut_set_in_index_order":
        "mt-codec's §3b balanced-split check (Error::ChunkLengthMismatch, "
        "bh-mt-I18), reached through explain_failure's generic §1.1 fallback "
        "like CountMismatch -- there is no CLI guard fn for mutate-refusals.sh "
        "to neuter; the codec check is held by the codec rows r1-r8 of "
        "crates/mt-codec/tests/bh1119_mt_decode_strictness.rs",
    "c2_decode_refuses_recut_set_reversed":
        "mt-codec's §3b balanced-split check (Error::ChunkLengthMismatch, "
        "bh-mt-I18), reached through explain_failure's generic §1.1 fallback "
        "like CountMismatch -- there is no CLI guard fn for mutate-refusals.sh "
        "to neuter; the codec check is held by the codec rows r1-r8 of "
        "crates/mt-codec/tests/bh1119_mt_decode_strictness.rs",
    "c3_verify_refuses_recut_set":
        "mt-codec's §3b balanced-split check (Error::ChunkLengthMismatch, "
        "bh-mt-I18), reached through explain_failure's generic §1.1 fallback "
        "like CountMismatch -- there is no CLI guard fn for mutate-refusals.sh "
        "to neuter; the codec check is held by the codec rows r1-r8 of "
        "crates/mt-codec/tests/bh1119_mt_decode_strictness.rs",
    "repair_r5_partial_lengths_no_encoder_writes_are_2":
        "mt-codec's partial-set length rule (Error::PartialChunkLength, "
        "the v0.1 spec decision 1f), reached through explain_failure's "
        "generic §1.1 fallback like ChunkLengthMismatch -- there is no CLI "
        "guard fn for mutate-refusals.sh to neuter; the codec check is held "
        "by crates/mt-codec/tests/partial.rs",
    "c4_inspect_refuses_recut_set":
        "mt-codec's §3b balanced-split check (Error::ChunkLengthMismatch, "
        "bh-mt-I18), reached through explain_failure's generic §1.1 fallback "
        "like CountMismatch -- there is no CLI guard fn for mutate-refusals.sh "
        "to neuter; the codec check is held by the codec rows r1-r8 of "
        "crates/mt-codec/tests/bh1119_mt_decode_strictness.rs",
    "one_element_bip360_witness_is_refused":
        "pins §8.6b refuses_a_satisfaction_carrying_no_signature on new key kinds; adds no guard",
    "one_leaf_bip360_with_known_signature_is_warned":
        "pins §8.6b refuses_a_satisfaction_carrying_no_signature on new key kinds; adds no guard",
    "lone_new_signature_under_a_control_block_is_refused_wanted":
        "pins §8.6b refuses_a_satisfaction_carrying_no_signature on new key kinds; adds no guard",
    "lone_new_signature_without_a_control_block_is_refused_wanted":
        "pins §8.6b refuses_a_satisfaction_carrying_no_signature on new key kinds; adds no guard",
}

problems = []

# 1. Every listed test EXISTS.
for e in entries:
    if e["test"] not in declared:
        problems.append(f"{e['spec']}: no test named `{e['test']}` in any crates/*/tests/*.rs")

# 2. Every listed check RESOLVES to a real function in a real file.
for e in entries:
    rel, _, fn = e["check"].partition("::")
    path = os.path.join("crates/mt-cli", rel)
    if not os.path.isfile(path):
        problems.append(f"{e['spec']}: check names {path}, which does not exist")
        continue
    body = open(path).read()
    if not re.search(rf"^\s*(pub )?fn {re.escape(fn)}\(", body, re.M):
        problems.append(f"{e['spec']}: {path} has no `fn {fn}(`")
        continue
    # The mutation shape mutate-refusals.sh relies on.
    sig = re.search(rf"^\s*(pub )?fn {re.escape(fn)}\((?:.|\n)*?\)\s*->\s*([^{{]+)\{{", body, re.M)
    # The shapes mutate-refusals.sh can neuter: a REFUSING guard
    # (`Result<T: Default, Refusal>`) and an ADVISORY one (`Option<Refusal>`).
    # One mutation concept -- make the check not fire -- with the spelling chosen
    # by the signature, so a genuine refusal is never kept OUT of this ledger
    # because of the shape of its return type.
    ret = sig.group(2).strip() if sig else "?"
    ok_shape = ("Refusal>" in ret) and ("Result<" in ret or ret.startswith("Option<"))
    if not ok_shape:
        problems.append(
            f"{e['spec']}: `{fn}` returns `{ret}`, which mutate-refusals.sh has no "
            "neutral return for -- it handles `Result<T: Default, Refusal>` "
            "(`Ok(Default::default())`) and `Option<Refusal>` (`None`)"
        )

# 3. THE SEEDED SET. These twelve are the implementation plan's own list, put
#    here rather than derived from the implementer's reading of §8 -- an
#    exhaustiveness gate whose input is the implementer's reading checks only
#    that they were self-consistent. §8.2b rules FOUR checks under one number
#    (inputs>=outputs, absurd fee, no duplicate outpoints, vin non-empty), so a
#    spec reference may carry several entries; the TEST is the unique key.
# REMOVED 2026-11-30: "§8.2f" (design/FIX_mt_argv_1130.md). A bearer string on
# argv is now used with a warning, not refused, so no entry claims §8.2f; its
# rows live in tests/argv_accept_warn.rs.
REQUIRED = [
    "§8.1", "§8.2b", "§8.2d", "§8.2e", "§8.3",
    "§8.5", "§8.6a", "§8.6b", "§8.6c", "§8.7b", "§8.9",
    "§6a",   # normative, and OUTSIDE §8's numbering -- see the header.
    "§6b",   # Bitcoin Core's answer on the signatures: normative, outside §8 as §6a is.
    # FOUND BY WIDENING THIS GATE TO EVERY SUITE. The seeded list came from the
    # plan's §8 table, so it could only ever contain §8 refusals plus the one
    # §6a entry someone remembered. These two are refusals mt actually emits,
    # each with a test that existed and an entry that did not:
    "§3b",    # all-elided input: no prefix to restore from, and mt will not guess
    "§8.2c",  # input values: required when a PSBT lacks them, and PER INPUT
    "§1.1",   # the reassembled transaction must re-derive the content id
    "§1.1e",  # a MISSING or EXTRA character, named as such rather than as a lost plate
    "§10.10", # a pasted txid, named rather than reported as unparseable hex
    # ADDED 2026-08-24 by the Goal 1 journey walk (F-244). This one did NOT come
    # from a widening -- the refusal did not exist until the walk found that mt
    # warned about the INPUT file's mode and then wrote the strings to an output
    # file it never mentioned again.
    "§8.2h",  # stdout is a world-readable FILE: warn on input, refuse on output
    "§8.2i",  # the output is one of the inputs (FIX_bh1119_mt_output_writes)
    # REMOVED 2026-08-27, P1 step 1. `SPEC_engrave §2.2` was seeded 2026-08-25
    # with the `me tx` -> `mt encode --record` graft, and RETIRED when
    # `--record`/`--raw`/`--chunks` collapsed into a single `--qr`: `--chunks`
    # turned out to be a byte-for-byte no-op, so the form choice had one side
    # and the guard had nothing to guard. The reasoning was written into
    # tests/refusals.toml at the point of retirement and this list was not
    # updated with it, so the gate has been RED -- and INVISIBLE, because CI
    # fails at `cargo fmt --check` first and reports every later step skipped.
    # `the_retired_record_family_is_unknown_to_the_parser` (tests/tx_record.rs)
    # is what holds that line now.
]
cited = {e["spec"] for e in entries}
for r in REQUIRED:
    if r not in cited:
        problems.append(f"the seeded list rules {r} and no entry claims it")
for c in sorted(cited - set(REQUIRED)):
    problems.append(
        f"{c} is cited but is not in the seeded set -- either the plan's list "
        "changed and this gate was not updated, or the reference is a typo"
    )

# 5. EVERY ROW MAPS TO ITS EXIT-CODE CLASS (exit-code spec R13). The class is
#    the row's `class`; its test must assert it BY NAME (tests/common/mod.rs
#    `exit::<CLASS>`), in an ASSERTING position: `Some(CLASS)` (compared with
#    the exit code), or as an argument of one of the helpers below, each of
#    which `assert_eq!`s its class argument against the exit code. A name and
#    not a number, so `Some(2)` beside an unrelated `2` cannot pass; comments
#    and string literals are stripped first, so `/* INVALID */` or
#    "REFUSED —" does not count (review 2026-11-26 M2).
CLASSES = {"NO", "INVALID", "REFUSED", "IO", "USAGE"}
# name -> the test files whose definition of it `assert_eq!`s the class. A
# helper of the same name in any other file does not count (tx_validity.rs's
# `refused` only formats a line).
ASSERTING_HELPERS = {
    "assert_refused": {"refusals.rs"},
    "assert_refused_with": {"bughunt.rs", "tx_validity.rs"},
    "assert_same_file_refusal": {"bh1119_mt_output_writes.rs"},
    "assert_refusal": {"arg_intake.rs"},
    "refused": {"bh1119_mt_input_parsing.rs", "bh1119_mt_inspect_routing.rs"},
    "assert_newline_separator_refused": {"arg_intake.rs"},  # via assert_refusal
}

def strip(src):
    """Comments and string literals out, so only code is matched."""
    src = re.sub(r"'(?:[^'\\\n]|\\.)'", "' '", src)        # char literals ('"')
    src = re.sub(r'(?<![A-Za-z0-9_])r(#*)"(?:.|\n)*?"\1', '""', src)  # raw strings
    src = re.sub(r'"(?:[^"\\]|\\.)*"', '""', src, flags=re.S)
    src = re.sub(r"/\*(?:.|\n)*?\*/", " ", src)            # block comments
    src = re.sub(r"//[^\n]*", "", src)                     # line comments
    return src

def call_args(body, names):
    """(name, argument text) of every call to one of `names`; the name may be a
    macro (`assert_ne!`)."""
    out = []
    for m in re.finditer(r"\b(" + "|".join(re.escape(n) for n in names) + r")\s*\(", body):
        depth, i = 1, m.end()
        while i < len(body) and depth:
            depth += {"(": 1, ")": -1}.get(body[i], 0)
            i += 1
        out.append((m.group(1), body[m.end():i - 1], m.start(), i))
    return out

def helper_args(body, path):
    """The argument text of every call to a helper that asserts its class in
    this file."""
    here = os.path.basename(path or "")
    names = [n for n, files in ASSERTING_HELPERS.items() if here in files]
    return [a for _, a, _, _ in call_args(body, names)] if names else []

def without_negations(body):
    """`assert_ne!(.., Some(CLASS))` asserts the class is NOT the code: cut
    every `assert_ne!` out before looking for an asserted class."""
    for _, _, start, end in reversed(call_args(body, ["assert_ne!"])):
        body = body[:start] + body[end:]
    return body

for e in entries:
    if e["class"] not in CLASSES:
        problems.append(f"{e['test']}: class {e['class']!r} is not one of {sorted(CLASSES)}")
        continue
    path, raw = declared.get(e["test"], (None, ""))
    body = without_negations(strip(raw))
    args = helper_args(body, path)
    def asserted(cls):
        return bool(re.search(rf"Some\(\s*{cls}\s*\)", body)) or any(
            re.search(rf"\b{cls}\b", a) for a in args
        )
    if not asserted(e["class"]):
        problems.append(
            f"{e['test']}: refusals.toml says class {e['class']}, and the test "
            f"never asserts `{e['class']}` (as `Some({e['class']})` or a "
            f"helper's class argument)"
        )
    for other in CLASSES - {e["class"]}:
        if asserted(other):
            problems.append(
                f"{e['test']}: refusals.toml says class {e['class']}, and the "
                f"test asserts `{other}`"
            )
    if re.search(r"Some\(\s*\d+\s*\)", body):
        problems.append(
            f"{e['test']}: compares with a numeric `Some(<n>)`; name the class"
        )

seen = {}
for e in entries:
    seen.setdefault(e["test"], []).append(e["spec"])
for k, v in seen.items():
    if len(v) > 1:
        problems.append(f"duplicate test {k!r}, claimed by {v}")

# 4. THE OTHER DIRECTION, which is the half that catches a new refusal: a test
#    that LOOKS like a refusal test but is in no entry. Named by convention --
#    `refuses_*` -- so adding one without an entry is caught.
listed = {e["test"] for e in entries}
for t, (path, body) in sorted(declared.items()):
    if t in listed or t in EXEMPT:
        continue
    # TWO signals, so the check cannot be dodged by renaming: the convention,
    # and the thing a §8 refusal test actually does.
    why = []
    if t.startswith("refuses_"):
        why.append("named refuses_*")
    if "REFUSED — §" in body:
        why.append("asserts on a §-refusal message")
    if "assert_refused(" in body:
        why.append("calls assert_refused")
    if why:
        problems.append(
            f"`{t}` ({path}) {' and '.join(why)}, but has no entry in "
            "refusals.toml -- add one, or add it to EXEMPT with a reason"
        )

if problems:
    print("check-refusal-coverage: FAILED")
    for p in problems:
        print(f"  - {p}")
    sys.exit(1)

print(f"check-refusal-coverage: {len(entries)} refusal tests over "
      f"{len(cited)} ruled refusals, each with a test that exists and a check "
      "that resolves")
for e in entries:
    print(f"  {e['spec']:<7} {e['class']:<8} {e['test']}")
PY
