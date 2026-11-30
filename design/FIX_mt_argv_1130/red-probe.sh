#!/usr/bin/env bash
# RED probe for design/FIX_mt_argv_1130.md: runs every CLI row of §5 against a
# built `mt` and prints, per row, the exit status, stdout's line count and
# stderr's first lines, then whether stderr echoes 16+ characters of any
# argv value. Run from the repository root:
#
#   cargo build --locked -p mt-cli
#   bash design/FIX_mt_argv_1130/red-probe.sh target/debug/mt > /scratch/cache/mt-argv-red.log 2>&1
#
# Inputs are the public vectors in crates/mt-codec/src/test_vectors/mt1_v1.json
# ("even"), written 0600 into a fresh directory under /scratch/cache.
# Rows AW23-AW25 were added by fold-fix-mt-argv-b-1130 (architect rulings);
# AW26-AW28 by fold-fix2-mt-argv-b-1130 (review rv-fix-mt-argv-b-1130).
# WHAT THIS DOES NOT COVER: it asserts nothing (it prints; the FIX's rows in
# tests/argv_accept_warn.rs assert); it needs no node (every node verb runs
# with --offline); it does not run the history_purge pty tests.
set -uo pipefail
mt=$(realpath "$1")
root=$(git rev-parse --show-toplevel)
w=$(mktemp -d -p /scratch/cache mt-argv-red.XXXXXX)
chmod 700 "$w"
python3 -I - "$root/crates/mt-codec/src/test_vectors/mt1_v1.json" "$w" <<'PY'
import json, sys, os
d = json.load(open(sys.argv[1]))
v = [x for x in d["vectors"] if x["label"] == "even"][0]
for name, body in (("even.hex", v["raw_hex"]), ("even.mt1", "\n".join(v["strings"])),
                   ("even.elided", "\n".join(v["strings_elided"]))):
    p = os.path.join(sys.argv[2], name)
    with open(os.open(p, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), "w") as f:
        f.write(body + "\n")
PY
cd "$w" || exit 1
H=$(cat even.hex)
mapfile -t S < even.mt1
mapfile -t E < even.elided
row() {
  local id=$1; shift
  printf '=== %s\n' "$id"
  "$mt" "$@" < "${STDIN:-/dev/null}" 2> e.txt | cat > o.txt
  local rc=${PIPESTATUS[0]}
  printf 'rc=%s stdout_lines=%s\n' "$rc" "$(wc -l < o.txt)"
  head -n "${N:-2}" e.txt | cut -c1-160
  local echoed=no a
  for a in "$@"; do
    [ ${#a} -ge 16 ] || continue
    grep -qF -- "${a:0:16}" e.txt && echoed=yes
  done
  printf 'echoes_a_value=%s\n' "$echoed"
}
row AW01 encode --offline --input-value 0:50 "$H"
row AW02 decode --offline "${S[@]}"
row AW03 verify "${S[@]}"
row AW04 inspect --offline "${S[@]}"
row AW05 repair "${S[@]}"
row AW06 decode --offline "${E[@]}"
row AW07 encode --offline --input-value 0:50 "cHNidP8BAHECAAAAAQ$(printf 'A%.0s' {1..80})"
row AW08 decode --offline "$H"
row AW09 encode --offline --input-value 0:50 "${S[0]}"
row AW10 "${S[0]}"
row AW11 encode --offline --input-value 0:50 --in even.hex --to-label "${S[0]}"
row AW12 decode --offline --in "${S[0]}"
row AW13 decode --offline --allow-argv-secret "${S[@]}"
row AW14 repair mt1p 9h8j qq9q qqqq
row AW15 decode --offline mt1abc
STDIN=even.mt1 row AW16 decode --offline -
row AW16b decode --offline --in even.mt1
row AW17 decode --offline --in even.mt1 "${S[0]}"
printf '%s\n' "${S[@]:1}" > even.rest
row AW23 encode --offline --input-value 0:50 --in even.hex "$H"
STDIN=even.hex row AW24 encode --offline --input-value 0:50 - "$H"
row AW25 repair --in even.rest "${S[0]}"
row AW26 encode --offline --group-size "${S[0]}"
row AW27 decode --offline "${S[@]:0:5}"
row AW28 verify --in even.mt1 --transaction "$H"
printf '=== reference: file forms\n'
row REF01 encode --offline --input-value 0:50 --in even.hex
row REF02 decode --offline --in even.mt1
if cmp -s <("$mt" encode --offline --input-value 0:50 --in even.hex 2>/dev/null | cat) \
          <("$mt" encode --offline --input-value 0:50 "$H" 2>/dev/null | cat); then
  echo "AW01 stdout == REF01 stdout: yes"
else
  echo "AW01 stdout == REF01 stdout: no"
fi
rm -f even.hex even.mt1 even.elided even.rest e.txt o.txt
cd / && rmdir "$w"
