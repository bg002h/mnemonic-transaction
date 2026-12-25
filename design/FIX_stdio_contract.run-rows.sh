#!/bin/bash
# run-rows.sh ROWS BIN_DIR OUT
# ROWS: one row per line, "ID<TAB>command". Each command runs under bash -c in a fresh empty dir with the
# repo's debug binaries first on PATH, so a row names a binary by its bare name (`mt`), exactly as
# the FIX doc prints it. Prints per row: the command, exit code, stdout and stderr (each capped at 12 lines).
# A row that needs a terminal makes one itself with script(1) (util-linux) under timeout; the runner gives none.
# Every row's stdin is /dev/null and the rows file is read on fd 3: on fd 0 (the ms runner's form) two rows after
# a pty row went missing in a measured run (2026-12-09); copied from descriptor-mnemonic md#99. Does not cover: timing under heavy load (pty rows sleep 1-4 s).
# The caller's BASH_ENV has already run in this shell, and can lock a function named like the binary or
# alias `env`: start again without it.
if [ -n "${BASH_ENV+x}" ]; then exec /usr/bin/env -u BASH_ENV bash "$0" "$@"; exit 2; fi
rows=$1 bindir=$2 out=$3
unset -f $(compgen -A function) || exit 2  # an exported function named like the binary would shadow it
# Each row runs in its own directory, so a relative BIN_DIR would name nothing there.
# CDPATH would send a relative name to another directory of that name.
unset CDPATH
[ -n "$bindir" ] && bindir=$(cd -- "$bindir" >/dev/null && pwd) || exit 2
# A directory without the build would leave every row to the installed binary on PATH.
[ -f "$bindir/mt" ] && [ -x "$bindir/mt" ] || { echo "run-rows: no mt binary in $bindir" >&2; exit 2; }
: > "$out"
while IFS=$'\t' read -r -u 3 id cmd; do
  [ -z "$id" ] && continue
  case "$id" in \#*) continue ;; esac
  mkdir -p "${ROWTMP:-/scratch/cache/tmp/run-rows}" && d=$(mktemp -d "${ROWTMP:-/scratch/cache/tmp/run-rows}/row.XXXXXX") || exit 2
  ( cd "$d" && PATH="$bindir:$PATH" env -u DISPLAY -u WAYLAND_DISPLAY -u BASH_ENV SHELL=/bin/bash bash -c "$cmd" >"$d.out" 2>"$d.err"; echo $? >"$d.rc" ) </dev/null
  {
    echo "### $id"
    echo "\$ $cmd"
    echo "exit=$(cat "$d.rc")"
    echo "--- stdout"; head -12 "$d.out"
    echo "--- stderr"; head -12 "$d.err"
  } >>"$out"
  rm -r -- "$d" "$d.out" "$d.err" "$d.rc"
done 3<"$rows"
