#!/bin/bash
# Usage: ./verify.sh rattle/try5
# Needs: RATTLE (path to the rattle binary) and LOGIC_ARGS_FILE (a file with the
# --checked-logic / --logic-hashes / --logic name=dir flags for your Rattle checkout, one per line).
set -euo pipefail
DIR="${1:?usage: ./verify.sh rattle/tryN}"
: "${RATTLE:?set RATTLE to the rattle binary}"
: "${LOGIC_ARGS_FILE:?set LOGIC_ARGS_FILE}"
mapfile -t LOGIC_ARGS < "$LOGIC_ARGS_FILE"
OUT="$DIR/out"; rm -rf "$OUT"; mkdir -p "$OUT"
"$RATTLE" contracts --crate-name bank --output "$OUT/bank.contracts" --threads 8 --untracked "${LOGIC_ARGS[@]}" "$DIR/src/main.rt"
"$RATTLE" theorem --crate-name bank --output "$OUT/bank.theorem" --threads 8 --untracked --contracts "$OUT/bank.contracts" --antt Lib.antt="$DIR/proofs/Lib.antt" "${LOGIC_ARGS[@]}" "$DIR/src/main.rt"
"$RATTLE" typing --crate-name bank --output "$OUT/bank.typing" --threads 8 "${LOGIC_ARGS[@]}" "$OUT/bank.theorem"
"$RATTLE" verdict --crate-name bank --output "$OUT/bank_verified" --threads 8 "${LOGIC_ARGS[@]}" "$OUT/bank.theorem"
echo "VERIFIED: $OUT/bank_verified"
