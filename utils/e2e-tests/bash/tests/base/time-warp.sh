#!/bin/bash
set -euo pipefail

# This test runs a fresh dev chain in the time warp mode, as if the chain stopped some time ago,
# and checks that the time of the chain starts in the past, advances faster than the real time,
# and then continues at the pace of the real time once it catches up.

RPC_URL_HTTP="http://127.0.0.1:9944"

# The storage key of the `Timestamp::Now`.
TIMESTAMP_NOW_STORAGE_KEY="0xf0c365c3cf59d671eb72da0e7a4113c49f1f0515f462cdcf84e0f1d6045dfcbb"

# The slot duration of the chain, in milliseconds.
SLOT_DURATION_MS=6000

# The warp factor to run with.
WARP_FACTOR=12

# How long ago the chain "stopped", in milliseconds.
GAP_MS=600000

# Calls an RPC method with the given JSON params and prints the result.
# Fails if the result is null.
rpc() {
  local METHOD="$1"
  local PARAMS="$2"
  curl \
    --silent \
    --fail \
    --header 'Content-Type: application/json' \
    --data "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"$METHOD\",\"params\":$PARAMS}" \
    "$RPC_URL_HTTP" |
    jq --raw-output --exit-status '.result'
}

# Prints the real time, in milliseconds.
real_time_ms() {
  date +%s%3N
}

# Prints the number of the best block.
best_block_number() {
  local NUMBER_HEX
  NUMBER_HEX="$(rpc chain_getHeader '[]' | jq --raw-output '.number')"
  printf "%d" "$NUMBER_HEX"
}

# Prints the time of the chain at the block with the given number, in milliseconds.
block_timestamp_ms() {
  local BLOCK_NUMBER="$1"
  local BLOCK_HASH
  local VALUE
  local VALUE_BE=""
  local I

  BLOCK_HASH="$(rpc chain_getBlockHash "[$BLOCK_NUMBER]")"
  VALUE="$(rpc state_getStorage "[\"$TIMESTAMP_NOW_STORAGE_KEY\", \"$BLOCK_HASH\"]")"

  # The value is a little-endian number in hex, so the order of its bytes is reversed.
  VALUE="${VALUE#0x}"
  for ((I = ${#VALUE} - 2; I >= 0; I -= 2)); do
    VALUE_BE+="${VALUE:I:2}"
  done

  printf "%d" "0x$VALUE_BE"
}

# Waits until the block with the given number is produced.
wait_block_with_timeout() {
  local BLOCK_NUMBER="$1"
  local TIMEOUT_SEC="$2"
  local ANCHOR="$SECONDS"

  until [[ "$(best_block_number 2>/dev/null || printf "0")" -ge "$BLOCK_NUMBER" ]]; do
    if (("$SECONDS" - "$ANCHOR" >= TIMEOUT_SEC)); then
      printf "Block %d was not produced within %d seconds\n" "$BLOCK_NUMBER" "$TIMEOUT_SEC" >&2
      exit 1
    fi
    sleep 1
  done
}

# Make temporary test directory.
TEMPDIR="$(mktemp -d)"
trap 'rm -rf "$TEMPDIR"; pkill -P "$$"' EXIT

REVIVE_TIMESTAMP_MS="$(real_time_ms)"
FORK_TIMESTAMP_MS="$(("$REVIVE_TIMESTAMP_MS" - "$GAP_MS"))"

# Run the node in the time warp mode.
"$HUMANODE_PEER_PATH" \
  --dev \
  --base-path "$TEMPDIR" \
  --time-warp-fork-timestamp "$FORK_TIMESTAMP_MS" \
  --time-warp-revive-timestamp "$REVIVE_TIMESTAMP_MS" \
  --time-warp-factor "$WARP_FACTOR" &

# The first blocks are produced in the warped time.
wait_block_with_timeout 2 60

FIRST_BLOCK_TIMESTAMP_MS="$(block_timestamp_ms 1)"
SECOND_BLOCK_TIMESTAMP_MS="$(block_timestamp_ms 2)"
printf "Fork timestamp: %d\n" "$FORK_TIMESTAMP_MS" >&2
printf "Revive timestamp: %d\n" "$REVIVE_TIMESTAMP_MS" >&2
printf "First block timestamp: %d\n" "$FIRST_BLOCK_TIMESTAMP_MS" >&2
printf "Second block timestamp: %d\n" "$SECOND_BLOCK_TIMESTAMP_MS" >&2

# The time of the chain starts at the fork timestamp, which is well in the past.
if (("$FIRST_BLOCK_TIMESTAMP_MS" < "$FORK_TIMESTAMP_MS")); then
  printf "The first block is before the fork timestamp\n" >&2
  exit 1
fi
if (("$FIRST_BLOCK_TIMESTAMP_MS" > "$REVIVE_TIMESTAMP_MS" - 60000)); then
  printf "The first block is not in the past\n" >&2
  exit 1
fi

# The time of the chain advances by the warp factor: the blocks that are a slot of the real time
# apart are a warp factor of slots apart in the time of the chain.
# Half of that is required here to leave room for the timing jitter.
MIN_WARPED_STEP_MS="$(("$SLOT_DURATION_MS" * "$WARP_FACTOR" / 2))"
if (("$SECOND_BLOCK_TIMESTAMP_MS" - "$FIRST_BLOCK_TIMESTAMP_MS" < "$MIN_WARPED_STEP_MS")); then
  printf "The time of the chain does not advance by the warp factor\n" >&2
  exit 1
fi

# The time of the chain gains on the real time at the warp factor minus one, so this is how long
# it takes to catch up; a few more slots are added for the chain to settle at the real time.
CATCH_UP_MS="$(("$GAP_MS" / ("$WARP_FACTOR" - 1) + 3 * "$SLOT_DURATION_MS"))"
while (("$(real_time_ms)" < "$REVIVE_TIMESTAMP_MS" + "$CATCH_UP_MS")); do
  sleep 1
done

# The time of the chain is the real time now.
BEST_BLOCK_NUMBER="$(best_block_number)"
BEST_BLOCK_TIMESTAMP_MS="$(block_timestamp_ms "$BEST_BLOCK_NUMBER")"
REAL_TIME_MS="$(real_time_ms)"
printf "Best block: %d\n" "$BEST_BLOCK_NUMBER" >&2
printf "Best block timestamp: %d\n" "$BEST_BLOCK_TIMESTAMP_MS" >&2
printf "Real time: %d\n" "$REAL_TIME_MS" >&2

MAX_DRIFT_MS="$((5 * "$SLOT_DURATION_MS"))"
if (("$BEST_BLOCK_TIMESTAMP_MS" > "$REAL_TIME_MS" + "$MAX_DRIFT_MS")); then
  printf "The time of the chain is ahead of the real time\n" >&2
  exit 1
fi
if (("$BEST_BLOCK_TIMESTAMP_MS" < "$REAL_TIME_MS" - "$MAX_DRIFT_MS")); then
  printf "The time of the chain did not catch up with the real time\n" >&2
  exit 1
fi

# The chain keeps producing blocks at the real time.
wait_block_with_timeout "$(("$BEST_BLOCK_NUMBER" + 2))" 60

printf "Test succeeded\n" >&2
