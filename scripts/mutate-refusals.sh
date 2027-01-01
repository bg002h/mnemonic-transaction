#!/usr/bin/env bash
# Prove every refusal test can FAIL.
#
# For each entry in crates/mt-cli/tests/refusals.toml this neuters the named
# `check` -- returning a neutral value at the top of its body -- runs ONLY that
# refusal's test, and asserts it goes RED. Then it restores the source.
#
# WHY THIS EXISTS. "Each refusal must be shown to fail when the refusal is
# removed" is a thing a person does once and nobody re-runs. A refusal test that
# passes against code with the check deleted is testing nothing, and this
# constellation has paid for that lesson twice.
#
# IT FAILS LOUDLY IF A MUTATION DOES NOT APPLY. A sed that matches nothing
# leaves the code intact, the test passes, and the run reports success -- a
# VACUOUS control, which has already happened twice in this cycle alone. Each
# mutation asserts the file changed before the test runs. One baseline run
# requires every named test to pass exactly once on the unmodified tree.
# Between mutations the entire source must match that baseline byte for byte.
#
# WHAT IT DOES NOT COVER, stated because a gate that hides its blind spot is
# worse than no gate:
#   - It proves the test NOTICES the check. It does not prove the check is
#     CORRECT, that the message is right, or that the refusal fires on every
#     input it should. Those belong to a reviewer's execution pass.
#   - A `check` shared by two entries is neutered twice, once per entry. Both
#     runs are still valid controls; neither is redundant, since they run
#     different tests.
#   - It says nothing about the OTHER refusal tests while a mutation is live.
#     Each entry runs only its own test, by design: the point is that this test
#     notices this check.
# ─────────────────────────────────────────────────────────────────────────────
# THIS SCRIPT OWNS THE WORKING TREE WHILE IT RUNS.
#
# Between every entry it does `rm -rf <crate>/src` and restores from a copy, so
# for the whole run the tree is not yours. DO NOT EDIT, FORMAT, COMMIT OR STASH
# anything in this repository until it exits.
#
# What happens if you do (observed 2026-08-24): a restore lands on top of your
# edit and reverts it, silently and partially -- other changes in the same file
# survive, so the tree still compiles and nothing announces the loss. Worse, the
# run reports a FAILURE that is not real, because the tree it tested was half
# your edit and half its own restore, and "the test is RED before any mutation"
# looks identical whether the cause is a broken test or a corrupted checkout.
#
# Safest is to run it against a COPY of the repo, where it cannot reach your
# working files at all.
# ─────────────────────────────────────────────────────────────────────────────
set -euo pipefail

cd "$(dirname "$0")/.."
TOML=crates/mt-cli/tests/refusals.toml
CRATE=crates/mt-cli
[ -f "$TOML" ] || { echo "FAIL: $TOML not found"; exit 1; }

# RESTORE FROM A BYTE COPY, not from git. `git checkout -- src` would discard
# uncommitted work, which makes the gate unrunnable at exactly the moment it is
# most useful -- mid-fold, before the commit. A copy also means the script does
# not care whether this is a git repository at all.
BACKUP="$(mktemp -d)"
cp -a "$CRATE/src" "$BACKUP/src"
# TOUCH AFTER RESTORING. `cp -a` preserves mtimes, so the restored sources look
# OLDER than the artifacts built from the mutated ones -- cargo decides nothing
# changed, skips the rebuild, and the NEXT entry runs against the PREVIOUS
# entry's mutated binary. That is worse than a missing control: it reports a
# test as red for a mutation that is no longer in the file. Observed here, on
# the first run of this script: three entries reported "RED before any
# mutation" while passing individually.
restore() {
  rm -rf "$CRATE/src"
  cp -a "$BACKUP/src" "$CRATE/src"
  diff -qr "$BACKUP/src" "$CRATE/src" || {
    echo "FAIL — source differs from the backup after restore" >&2
    exit 1
  }
  find "$CRATE/src" -name '*.rs' -exec touch {} +
}
# REBUILD ON THE WAY OUT. Restoring the SOURCE is not the same as restoring the
# BINARY, and the difference is a false measurement waiting to happen: the last
# entry's `cargo nextest` links `target/debug/mt` from the MUTATED tree, and
# nothing after it rebuilds. The tree is then clean, `git status` says so -- and
# `./target/debug/mt` is a program with a refusal deleted.
#
# Observed 2026-08-27, and it cost a measurement: with the last entry in
# refusals.toml naming `world_readable_stdout_guard`, running the binary
# straight after this script showed `mt encode` writing 796 bytes to a mode-0644
# stdout at exit 0 -- looking exactly like a shipped defect, on a tree whose
# whole suite was green.
#
# It goes in `cleanup` rather than after the loop so the FAILED path and an
# interrupt are covered too. Its own status is discarded: this script reports on
# refusal tests, and a build failure here must not be mistaken for one.
cleanup() {
  restore
  rm -rf "$BACKUP"
  cargo build --locked >/dev/null 2>&1 || true
}
trap cleanup EXIT

# Write the ledger first. A parser error in process substitution would otherwise
# look like a successful mapfile with only some of the rows.
python3 - "$TOML" >"$BACKUP/entries" <<'PY'
import re, sys
text = open(sys.argv[1]).read()
blocks = text.split("[[refusal]]")[1:]
if not blocks:
    sys.exit("FAIL — no refusals in the ledger")
for b in blocks:
    f = dict(re.findall(r'^\s*(spec|test|check)\s*=\s*"([^"]+)"', b, re.M))
    if not re.fullmatch(r'[a-zA-Z0-9_]+', f.get("test", "")) or not (f.get("spec") and f.get("check")):
        sys.exit(f"FAIL — incomplete or invalid refusal: {f.get('test', '<missing test>')}")
    print(f"{f['spec']}\t{f['test']}\t{f['check']}")
PY
mapfile -t ENTRIES <"$BACKUP/entries"
echo "mutate-refusals: ${#ENTRIES[@]} refusals to check"
echo

# Ask for one uncoloured status line per test, with no retries or final recap.
# A successful command alone cannot establish which names ran. A nonzero
# status alone cannot distinguish a test failure from a broken build, either.
run_tests() {
  STATUS=0
  cargo nextest run --locked --color never --status-level pass --final-status-level none \
    --success-output never --failure-output never --retries 0 --no-fail-fast \
    --no-tests fail -E "$1" >"$BACKUP/results" 2>&1 || STATUS=$?
}

# The name filter is exact across ALL test binaries. Count every matching
# result, including a second test of the same name in a different binary.
cut -f2 "$BACKUP/entries" | LC_ALL=C sort -u >"$BACKUP/names"
run_tests "test(/^($(paste -sd '|' "$BACKUP/names"))$/)"
python3 - "$BACKUP/names" "$BACKUP/results" "$STATUS" <<'PY'
import collections, re, sys
names = set(open(sys.argv[1]).read().splitlines())
seen = collections.defaultdict(list)
for line in open(sys.argv[2], errors="replace"):
    m = re.fullmatch(r'\s*(PASS|FAIL)\s+\[[^]]+\]\s+\(\s*\d+/\d+\)\s+\S+\s+(\S+)\s*', line)
    if m:
        seen[m[2]].append(m[1])
failed = False
for name in sorted(names | seen.keys()):
    if name not in names or seen[name] != ["PASS"]:
        print(f"FAIL — {name} before any mutation: expected one PASS, got {seen[name]}")
        failed = True
if int(sys.argv[3]) != 0 or failed:
    sys.exit(f"FAIL — baseline failed (nextest exit {sys.argv[3]})")
print(f"mutate-refusals: {len(names)} distinct tests passed once before any mutation")
PY

FAILED=0
for e in "${ENTRIES[@]}"; do
  IFS=$'\t' read -r SPEC TEST CHECK <<<"$e"
  FILE="$CRATE/${CHECK%%::*}"
  FN="${CHECK##*::}"
  printf '%-8s %-56s ' "$SPEC" "$FN"

  if [ ! -f "$FILE" ]; then
    echo "FAIL — no such file: $FILE"; FAILED=1; continue
  fi

  # 2. Neuter the named check, and ASSERT THE FILE CHANGED.
  if ! python3 - "$FILE" "$FN" <<'PY'
import sys
path, fn = sys.argv[1], sys.argv[2]
lines = open(path).read().split("\n")
start = None
for i, l in enumerate(lines):
    s = l.strip()
    if s.startswith(f"fn {fn}(") or s.startswith(f"pub fn {fn}("):
        start = i
        break
if start is None:
    sys.exit(f"no `fn {fn}(` in {path}")
# THE NEUTRAL RETURN, chosen by the signature. A guard is neutered by making it
# NOT FIRE, and what that looks like depends on how it reports: a refusing guard
# returns success, an advisory one returns `None`. The two parent readers
# return types without Default. Give the caller one unknown coin per input
# or a dummy transaction, respectively, so that the test can actually run.
sig = "\n".join(lines[start:start + 12])
neutral = "None" if "-> Option<" in sig else "Ok(Default::default())"
if path.endswith("/src/parents.rs") and fn == "of":
    neutral = "Ok(Parents { coins: tx.input.iter().map(|_| None).collect(), warnings: vec![] })"
elif path.endswith("/src/parents.rs") and fn == "read":
    neutral = ("Ok(Transaction { version: bitcoin::transaction::Version::TWO, "
               "lock_time: bitcoin::absolute::LockTime::ZERO, input: vec![], output: vec![] })")
# The body opens at the first following line ending in `{`.
for j in range(start, min(start + 25, len(lines))):
    if lines[j].rstrip().endswith("{"):
        indent = " " * (len(lines[j]) - len(lines[j].lstrip()) + 4)
        lines.insert(j + 1, f"{indent}return {neutral}; // MUTATED by mutate-refusals.sh")
        open(path, "w").write("\n".join(lines))
        sys.exit(0)
sys.exit(f"could not find the body of `{fn}` in {path}")
PY
  then
    echo "FAIL — mutation did not apply"; FAILED=1; restore; continue
  fi
  if cmp -s "$FILE" "$BACKUP/${FILE#"$CRATE/"}"; then
    echo "FAIL — mutation reported success but the file is unchanged"; FAILED=1; restore; continue
  fi

  # 3. Require nextest's test-failure status AND the named test's failure.
  # A build error, missing test, timeout or other runner error is not evidence.
  run_tests "test(=$TEST)"
  if [ "$STATUS" -eq 0 ]; then
    echo "FAIL — VACUOUS: the test still passes with the check removed"
    FAILED=1
  elif [ "$STATUS" -eq 100 ] && awk -v test_name="$TEST" '
    $1 == "FAIL" && $NF == test_name { failures++ }
    $1 == "PASS" || $1 == "FAIL" { total++ }
    END { exit !(total == 1 && failures == 1) }
  ' "$BACKUP/results"; then
    echo "ok — red without the check"
  else
    echo "FAIL — expected one failing test $TEST (nextest exit $STATUS)"
    FAILED=1
  fi
  restore
done

echo
if [ "$FAILED" -ne 0 ]; then
  echo "mutate-refusals: FAILED"
  exit 1
fi
echo "mutate-refusals: all ${#ENTRIES[@]} refusal tests go red when their check is removed"
