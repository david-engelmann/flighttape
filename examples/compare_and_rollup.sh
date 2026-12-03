#!/bin/sh
# Convert the two committed example sessions, then validate, digest,
# verify, compare, rollup, slice, and screen. The work directory is
# always /tmp/flighttape-examples so the rollup "directory" field is
# stable across runs.

set -eu

SCRIPT_DIR=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
REPO_ROOT=$(CDPATH='' cd -- "$SCRIPT_DIR/.." && pwd)

resolve_flighttape() {
  if [ -n "${FLIGHTTAPE_BIN:-}" ]; then
    [ -x "$FLIGHTTAPE_BIN" ] || {
      printf 'error: FLIGHTTAPE_BIN is not executable: %s\n' "$FLIGHTTAPE_BIN" >&2
      exit 1
    }
    printf '%s\n' "$FLIGHTTAPE_BIN"
    return 0
  fi
  if [ -x "$REPO_ROOT/target/debug/flighttape" ]; then
    printf '%s\n' "$REPO_ROOT/target/debug/flighttape"
    return 0
  fi
  if [ -x "$REPO_ROOT/target/release/flighttape" ]; then
    printf '%s\n' "$REPO_ROOT/target/release/flighttape"
    return 0
  fi
  if command -v flighttape >/dev/null 2>&1; then
    command -v flighttape
    return 0
  fi
  printf 'error: flighttape binary not found; run "cargo build --locked" first\n' >&2
  exit 1
}

FLIGHTTAPE=$(resolve_flighttape)

WORKDIR=/tmp/flighttape-examples
rm -rf "$WORKDIR"
mkdir -p "$WORKDIR/tapes"

"$FLIGHTTAPE" convert "$REPO_ROOT/examples/session-a.jsonl" -o "$WORKDIR/tapes/run-a.tape.json"
"$FLIGHTTAPE" convert "$REPO_ROOT/examples/session-b.jsonl" -o "$WORKDIR/tapes/run-b.tape.json"

printf '[1/7] validate run-a:  '
"$FLIGHTTAPE" validate "$WORKDIR/tapes/run-a.tape.json"

printf '[2/7] digest run-a:    '
"$FLIGHTTAPE" digest "$WORKDIR/tapes/run-a.tape.json"

DIGEST=$("$FLIGHTTAPE" digest "$WORKDIR/tapes/run-a.tape.json")
printf '[3/7] verify run-a:    '
"$FLIGHTTAPE" verify "$WORKDIR/tapes/run-a.tape.json" "$DIGEST"

printf '[4/7] compare a vs b:\n'
"$FLIGHTTAPE" compare "$WORKDIR/tapes/run-a.tape.json" "$WORKDIR/tapes/run-b.tape.json"

printf '[5/7] rollup tapes:\n'
"$FLIGHTTAPE" rollup "$WORKDIR/tapes"

printf '[6/7] slice events 2-3, then play:\n'
"$FLIGHTTAPE" slice --from 2 --to 3 -o "$WORKDIR/slice.tape.json" "$WORKDIR/tapes/run-a.tape.json"
"$FLIGHTTAPE" validate "$WORKDIR/slice.tape.json"
"$FLIGHTTAPE" play "$WORKDIR/slice.tape.json"

printf '[7/7] screen run-a:\n'
"$FLIGHTTAPE" screen "$WORKDIR/tapes/run-a.tape.json"
