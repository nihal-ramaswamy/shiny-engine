#!/usr/bin/env bash
# Runs an SPRT between two engine binaries with fastchess and exits 0 only if H1 is accepted.
# Used by .github/workflows/sprt.yml, but works locally too:
#
#   scripts/sprt_ci.sh <new-binary> <base-binary> <book.epd> <fastchess>
#
# Settings (environment variables, all optional):
#   ELO0, ELO1      SPRT bounds                    (default 0 5)
#   TC              time control                   (default 8+0.08)
#   CONCURRENCY     games played at the same time  (default: number of cores)
#   TIME_LIMIT      stop after this long; no verdict by then counts as a fail (default 330m)
#   OUT_DIR         where games.pgn and fastchess.log go (default sprt-out)
set -uo pipefail

NEW=$1
BASE=$2
BOOK=$3
FASTCHESS=$4

ELO0=${ELO0:-0}
ELO1=${ELO1:-5}
TC=${TC:-8+0.08}
CONCURRENCY=${CONCURRENCY:-$(nproc)}
TIME_LIMIT=${TIME_LIMIT:-330m}
OUT_DIR=${OUT_DIR:-sprt-out}

mkdir -p "$OUT_DIR"
LOG="$OUT_DIR/fastchess.log"

echo "SPRT new vs base, bounds [$ELO0, $ELO1], tc $TC, concurrency $CONCURRENCY, limit $TIME_LIMIT"

timeout --signal=INT "$TIME_LIMIT" "$FASTCHESS" \
    -engine cmd="$NEW" name=new \
    -engine cmd="$BASE" name=base \
    -each tc="$TC" proto=uci \
    -openings file="$BOOK" format=epd order=random \
    -rounds 50000 -repeat -concurrency "$CONCURRENCY" -recover \
    -sprt elo0="$ELO0" elo1="$ELO1" alpha=0.05 beta=0.05 \
    -pgnout file="$OUT_DIR/games.pgn" \
    -config outname="$OUT_DIR/config.json" 2>&1 | tee "$LOG" | grep --line-buffered -E '^(Elo|Games|LLR|SPRT)'

# The last results block fastchess printed
RESULT=$(grep -E '^(Elo:|LLR:|Games:|Ptnml|SPRT)' "$LOG" | tail -n 5)

if grep -q 'H1 was accepted' "$LOG"; then
    VERDICT="PASSED: H1 accepted"
    STATUS=0
elif grep -q 'H0 was accepted' "$LOG"; then
    VERDICT="FAILED: H0 accepted"
    STATUS=1
else
    VERDICT="FAILED: no verdict within $TIME_LIMIT (inconclusive)"
    STATUS=1
fi

echo
echo "$RESULT"
echo "$VERDICT"

if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
    {
        echo "### SPRT [$ELO0, $ELO1] at $TC: $VERDICT"
        echo '```'
        echo "$RESULT"
        echo '```'
    } >> "$GITHUB_STEP_SUMMARY"
fi

exit $STATUS
