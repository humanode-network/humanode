# Report

The changes that matter to us in the step from `polkadot-v0.9.43` to `polkadot-v1.0.0`.
[`METHOD.md`](../METHOD.md) says what "matter" means; everything else is in the indexes.

**Read so far:** Substrate S001 to S020 of 171; Frontier none of 55.
**Of the 20:** 2 matter, 6 change an API we use with no change in behaviour, 1 is in our base
already, 11 are noise.

## Behaviour changes in the systems we run

### S006: the syncing engine waits two minutes before it evicts inactive peers

A node drops a peer, with a reputation penalty, when no block announcement went to or from it
for 30 seconds. From this commit the rule does not apply for the first two minutes after the
node starts.

- **Where it meets us:** every node runs this engine; we have no code in this path.
- **Why it matters:** the rule itself is the concern, and it is in our base already. When the
  chain produces no blocks for over 30 seconds, every node drops and reconnects all of its
  peers over and over, when the connectivity is needed most. This commit only delays the
  start of it.
- **How sure:** the change is read from the diff; the effect on a stalled chain is reasoning
  from the code and was not run.
- **To follow:** whether a later commit of the range changes the 30 seconds rule.

[Note](substrate/001-020.md#s006)

## Silent changes

None so far.

## Fixes that retire a workaround of ours

None so far. The register is in [`workarounds.md`](../workarounds.md), 15
entries.

## New capabilities and directions

### S009, S012: the genesis building moves towards the runtime wasm

The genesis code of the pallets is compiled into the runtime wasm from S009 on, and S012
renames the genesis config of the runtime to `RuntimeGenesisConfig`, with the old name kept
as an alias. Upstream names the aim: a genesis that the runtime builds, with no native
runtime.

- **Where it meets us:** the `build` of 11 of our pallets becomes a part of our wasm; the node
  builds the genesis from the native runtime and uses the native executor today.
- **Why it matters:** nothing changes for us at these commits. It is the start of a thread
  that ends with the native runtime gone, which changes how our node builds its chain specs.
- **How sure:** read from the diffs; that our 11 pallets build for the wasm is checked for
  three of them by reading and is to be confirmed by the bump.

[Notes](substrate/001-020.md#s009)

## Changes that break the build and nothing else

Not findings; listed so that the bump PR has them in one place.

- **S002:** `HoldIdentifier` becomes `RuntimeHoldReason` in the config of `pallet_balances`:
  our runtime and 12 mocks.
