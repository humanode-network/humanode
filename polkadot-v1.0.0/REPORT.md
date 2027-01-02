# Report

The changes that matter to us in the step from `polkadot-v0.9.43` to `polkadot-v1.0.0`.
[`METHOD.md`](../METHOD.md) says what "matter" means; everything else is in the indexes.

**Read so far:** Substrate, the diffs of all 171 commits, and not their PRs yet, so this
report is from the diffs alone and is to be revised when the PRs are read; Frontier, none of 55.
**Of the 171:** 17 matter (8 change the behaviour of a system we run, 3 are silent changes, 2 are fixes, 4 are new capabilities or directions), 27 change an API we use with
no change in behaviour, 4 are in our base already, 123 are noise.

Nothing here was built or run against the new release: each entry says what is read from
the code and what is reasoning.

## At a glance

One line each, the weightiest first. The entries are below, by kind.

1. **S169** (silent): a runtime call gets no keystore and no transaction pool unless its caller registers them; our set keys RPC compiles and fails at run time, and a wrong value in the node setup silently stops the heartbeats or the equivocation reports.
2. **S107** (silent): the base weight of an extrinsic, which we take from upstream, grows by 9.5 %; a transfer costs about 3 % more and the fee tests fail until the baseline is refitted.
3. **S138** (behaviour): the benchmarks run in the wasm only, where ours run natively today; all our weights move at the next run.
4. **S093** (behaviour): `pallet_im_online` changes the heartbeat and its storage, with a migration that we have to list by hand and that the build does not ask for.
5. **S054** (behaviour): the transaction pool reports `Finalized` after the finality jumps by more than 20 blocks; in our base the watchers, our bioauth flow RPC among them, never get it.
6. **S030** (behaviour): a commit titled as documentation replaces the documentation of every call in the runtime metadata with a one line reference.
7. **S165** (behaviour): an upstream regression hidden in a dependency swap; the GRANDPA gossip keeps a message twice. Small effect.
8. **S137** (fix): the mDNS discovery answers with no addresses in our base; fixed here, in part.
9. **S006** (behaviour): the syncing engine evicts the peers that are silent for 30 seconds, which on a stalled chain is all of them; this range only delays the start of it by two minutes.
10. **S128** (fix): the try-runtime snapshots lost data, so a migration check from a snapshot could fail for no reason of ours; the old snapshot files are rejected.
11. **S169** (behaviour): the node never executes the native runtime; our e2e tests and `--dev` move to the wasm.
12. **S009, S012** (direction): the genesis building moves into the runtime wasm, over several commits of this range.
13. **S135** (silent): the reference hardware figures of `benchmark machine` change.
14. **S140** (new): the V15 metadata is stable; our runtime reports the versions 14 and 15.
15. **S082** (behaviour): the transaction priority takes the proof size into account; no effect for us while we have no limit on it.
16. **S057** (behaviour): `system.remark` accepts any origin; no other origin reaches it in our runtime.
17. **S033**, **S142** (new): `derive_impl` with the default configs, and a wrapper for the versioned migrations; both fit what we write by hand, neither is for this step.

## Silent changes

The build passes, and the result is different.

### S107: the base weight of an extrinsic, which we take from upstream, grows by 9.5 %

The upstream benchmark bot regenerated the weights on slower hardware. Two constants of
`frame-support` that our runtime uses through `BlockWeights::with_sensible_defaults` change
their values with no change in the code: `ExtrinsicBaseWeight` goes from 113_638 to 124_414
nanoseconds, and `BlockExecutionWeight` from 392_184 to 390_584. The weights of
`pallet_session`, which our runtime takes from upstream as well, grow by about 15 %.

- **Where it meets us:** `crates/humanode-runtime/src/lib.rs:251` (the block weights) and
  `:352` (the session weights); `WEIGHT_TO_FEE_BASELINE` in
  `crates/humanode-runtime/src/constants.rs:98` is fitted to a transfer fee of 1 HMND with
  the old base weight in it.
- **Why it matters:** the build passes and the fees change. Every signed extrinsic costs
  about 0.03 HMND more, a transfer about 3 % more, and about 3.5 % fewer transfers fit a
  block. The transfer fee tests in `crates/humanode-runtime/src/tests/fees.rs` allow 0.5 %
  and fail. The constant needs a refit, to about 2_725_000_000 with the length fee we have now.
- **How sure:** the values and the path from the constants to our fees are read from the
  code; the amounts are arithmetic on them; the test failure is reasoning and was not run.
- **To follow:** the refit in the bump PR; whether to measure the two base weights and the
  session weights for our own runtime, so that they stop moving with the upstream hardware.

[Note](substrate/097-115.md#s107)

### S135: the reference hardware that `benchmark machine` checks against changes

The values of `SUBSTRATE_REFERENCE_HARDWARE` change under the same name: the minimums for the
hashing, the signature verification and the memory copy go down by 16% to 24%, and the
minimums for the disk writes go up 2.1 times.

- **Where it meets us:** `crates/humanode-peer/src/cli/run.rs:227` passes this constant to
  `benchmark machine`; the node does not check the hardware at the start.
- **Why it matters:** the command gives another verdict on the same machine after the bump.
  It is an operator tool and nothing on the chain depends on it. The values are the ones of
  the reference machine of Polkadot; the command takes the requirements as an argument, so a
  set of our own can be passed.
- **How sure:** read from the diff and from our code.
- **To follow:** whether we tell the validators to run this command, and what we expect of it.

[Note](substrate/135-153.md#s135)

### S169: the runtime calls get no keystore and no transaction pool by default

Until this commit the client gave every runtime call its extensions: a call made from an RPC
ran with the keystore, the transaction pool and the offchain database of the node, and the
offchain workers were started by `sc-service` with all of them. Now a runtime call gets none,
and the caller registers what the call needs. The commit is four PRs in one; this is
substrate#14387.

- **Where it meets us:** our `author_ext_setKeys` RPC (`crates/author-ext-rpc/src/lib.rs:106`)
  calls a runtime API of ours that signs with the bioauth key of the keystore. It compiles
  unchanged and fails at run time. The node service (`crates/humanode-peer/src/service/mod.rs`
  `:180`, `:358`, `:555`) breaks the build in three places, and each of them is repaired by
  passing the keystore or the transaction pool by hand, where a `None`, a `false` or the new
  `RejectAllTxPool` compiles as well.
- **Why it matters:** with `author_ext_setKeys` broken, a validator cannot register or rotate
  its session keys. With the offchain workers set up without the keystore, the pool, the
  offchain database or `is_validator`, no im-online heartbeat is sent, the validators that
  author no block in a session are reported as unresponsive, and our offences pallet acts on
  the report. With the pool left out of BABE or GRANDPA, the equivocation reports are dropped.
  None of these shows at build time.
- **How sure:** the removal of the extensions, the panic of the signing host function with no
  keystore, and our call sites are read from the code. That the RPC fails is not run.
- **To follow:** the bump PR registers `KeystoreExt` in `author-ext-rpc`, and passes the real
  keystore, offchain database, pool and role to `OffchainWorkerOptions`, `ImportQueueParams`
  and `GrandpaParams`. A local network run checks the set keys call, the heartbeats of every
  validator and an equivocation report.

[Note](substrate/154-171.md#s169)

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
- **To follow:** no later commit of this range changes the 30 seconds rule; it is to follow
  in the next steps.

[Note](substrate/001-020.md#s006)

### S030: the documentation of the calls is gone from the runtime metadata

A commit titled as documentation for the fast unstake pallet changes the pallet macro for
every pallet: the variants of the generated `Call` enum no longer carry the doc comments of
their dispatchables, and carry the one line ``See [`Pallet::name`].`` each. These are the docs
that the metadata holds for the calls.

- **Where it meets us:** the metadata of our runtime, for the calls of all the pallets in it;
  10 of our own pallets have calls. Nothing in our repository reads these docs.
- **Why it matters:** the interfaces that show the documentation of a call from the metadata
  show a rustdoc reference in its place after the upgrade. No state or execution is affected.
- **How sure:** read from the macro at this commit and at `polkadot-v1.0.0`, where it is the
  same; the metadata was not generated.
- **To follow:** whether a later step restores the call docs; the metadata of the upgraded
  runtime can be compared for one call.

[Note](substrate/021-039.md#s030)

### S054: the transaction pool reports the finalization after a jump in the finality

The pool skipped its maintenance on a finality notification that was more than 20 blocks past
the previous finalized block, and with it the `Finalized` status of the transactions in those
blocks. From this commit the distance is measured from the best block, so such a notification
is handled.

- **Where it meets us:** every node runs this pool. Our bioauth flow RPC watches the
  authentication transaction until `Finalized` (`crates/bioauth-flow-rpc/src/lib.rs:494`), and
  so does any client of `author_submitAndWatchExtrinsic`.
- **Why it matters:** in our base, when the finality catches up by more than 20 blocks at
  once, as after a stall, the transactions in those blocks never report `Finalized` and their
  watchers end with `FinalityTimeout`. This commit fixes it. What is left of the guard no
  longer bounds the tree route that a finality notification computes, from the best block back
  to the finalized one.
- **How sure:** the change and the path to the watchers are read from the code; that a stall
  ends with one notification over more than 20 blocks, and the cost of the long route, are
  reasoning and were not run.
- **To follow:** a run on a local network with the finality stopped and resumed; the time the
  pool takes on a finality notification when the finality is far behind.

[Note](substrate/040-058.md#s054)

### S057: `frame_system::remark` accepts any origin

The call took a signed origin or root and failed with `BadOrigin` otherwise. The check is
removed.

- **Where it meets us:** `frame_system` is in our runtime with no call filter. The other
  origins we have do not reach the call: an unsigned `remark` is rejected before the dispatch,
  and the Ethereum origin only dispatches `pallet_ethereum::Call::transact`.
- **Why it matters:** a relaxed check in a pallet we use; nothing that was rejected becomes
  accepted in our runtime.
- **How sure:** read from the diff and from our runtime; that no other path dispatches with a
  custom origin is by a search.

[Note](substrate/040-058.md#s057)

### S082: the transaction priority takes the proof size into account

`pallet_transaction_payment` computed the pool priority of a transaction, and the update of
the fee multiplier in `TargetedFeeAdjustment`, from the `ref_time` of the weights only. Both
use the scarcer of the two weight dimensions now.

- **Where it meets us:** the priority of every signed Substrate transaction comes from
  `ChargeTransactionPayment` (`crates/humanode-runtime/src/lib.rs:903`). We do not use
  `TargetedFeeAdjustment`; our fee multiplier is constant.
- **Why it matters:** nothing changes for us today. Our block weight has no limit on the proof
  size (`u64::MAX`), so `ref_time` stays the limiting dimension for any real call. It starts
  to matter when the runtime gets a finite proof size limit: the priorities then depend on the
  proof sizes, which are zero in the weights we render and not zero in the upstream weights we
  use as they are.
- **How sure:** the change is read from the diff; that our priorities are the same is
  arithmetic over the values read from our runtime, and was not run.

[Note](substrate/078-096.md#s082)

### S093: the im-online heartbeats lose the network state, with a migration to list

`pallet_im_online` does not put the peer id and the external addresses of the node into the
heartbeats anymore. The encoding of the heartbeat call changes, the storage of the received
heartbeats changes its value type to `bool`, and the pallet gets the storage version 1 with a
migration, `pallet_im_online::migration::v1::Migration`.

- **Where it meets us:** the runtime has the pallet (`crates/humanode-runtime/src/lib.rs:603`).
  The migration is not run by the pallet; it has to be added to the migrations of `Executive`
  (`lib.rs:932`). The build breaks in two places: the removed config item
  `MaxPeerDataEncodingSize` (`lib.rs:613`), and our rendered weights for the pallet, which
  have a parameter that is gone.
- **Why it matters:** the runtime compiles without the migration. The pallet keeps working
  without it, as it only checks that the entries exist, but the storage version of the pallet
  stays wrong on the chain.
- **How sure:** read from the diff and from our runtime. That the on-chain version is 0 today,
  and the behaviour of a heartbeat that is in the pool at the upgrade, are reasoning.
- **To follow:** the migration fails its `pre_upgrade` check on every `try-runtime` run after
  it is applied, and we keep the migrations listed for good, so it needs a wrapper that skips
  it. Its test did not build as it landed and was not run by the upstream CI; S096 repairs
  that. The weights of the pallet are to be rendered again.

[Note](substrate/078-096.md#s093)

### S138: the pallet benchmarks run in the wasm, not in the native runtime

`benchmark pallet` built a native-else-wasm executor and ran the benchmarks natively by
default. From this commit it builds a wasm executor only, so the benchmarks are timed in the
runtime wasm whatever `--execution` says.

- **Where it meets us:** `utils/weights/benchmark-all` passes no `--execution`, so our weights
  are measured in the native runtime today. The call at
  `crates/humanode-peer/src/cli/run.rs:162` stops compiling: it now takes the extra host
  functions in place of the executor dispatch.
- **Why it matters:** all our weights move at the next run of the benchmarks, with no change
  in our pallets. The chain executes the wasm, so the new numbers are the right ones and the
  current ones are not; the fees, the block fill, the fee tests and the fitted constants
  follow the weights.
- **How sure:** the change, our script and the base defaults are read from the code; by how
  much the weights move was not measured.
- **To follow:** a production run of the benchmarks after the bump, compared with the current
  `weights.json`; our tracing host functions passed as the extra host functions, so that a
  wasm built with `evm-tracing` instantiates.

[Note](substrate/135-153.md#s138)

### S165: the GRANDPA gossip keeps a message twice when it is gossiped twice

The commit swaps the `lru` crate for `schnellru`. In the gossip the check "this message is
new" was `put(..).is_none()`, and became `insert(..)`, which is true for a known message as
well. A message that the node registers or gossips twice is stored twice in the list of the
messages to rebroadcast.

- **Where it meets us:** every node, through GRANDPA; we have no code in this path.
- **Why it matters:** it is an upstream regression in the networking we run, presented as a
  dependency swap. The effect is small: a commit that arrives from several peers at once can
  be stored several times until its round ends, is then offered to the peers once per copy at
  a rebroadcast, and a peer that receives a known message twice lowers our reputation a
  little. It does not touch what is voted or finalized.
- **How sure:** the changed meaning is read from the sources of both crates; the effect on a
  live network is reasoning and was not run.
- **To follow:** whether a later release restores the check; no later commit of this range
  does.

[Note](substrate/154-171.md#s165)

### S169: the node never executes the native runtime

The execution strategies are removed, and the state machine always asks the executor for the
wasm runtime. The `--execution*` flags are accepted, ignored, and answered with a line on the
standard error; `benchmark pallet` rejects `--execution`.

- **Where it meets us:** the node uses `NativeElseWasmExecutor`
  (`crates/humanode-peer/src/service/mod.rs:56`). The production defaults were wasm already.
  A `--dev` chain defaulted to native, and all our e2e tests run `--dev`. The CI runs
  `benchmark pallet ... --execution native` (`.github/actions/plan/modes.ts:54`).
- **Why it matters:** nothing changes for the live network. The e2e tests, the EVM tracing
  ones included, move from the native runtime to the wasm one, which is what production runs.
  The CI benchmark job fails on the removed flag until it is dropped. The native runtime is
  dead weight in the node from here on, on the way to its removal (see S009).
- **How sure:** read from the state machine, the executor and the CLI of the commit and of our
  base; not run.
- **To follow:** whether any deployment passes an `--execution*` flag.

[Note](substrate/154-171.md#s169)

## Fixes

No entry of the register of our workarounds ([`workarounds.md`](../workarounds.md)) is retired
by this range. These are fixes to things we run and carry no code for.

### S128: the try-runtime snapshots keep the reference counts of the trie nodes

A state snapshot of try-runtime stored every trie node once and lost how many times the trie
uses it. In a state loaded from such a snapshot, a migration that removed one use of a shared
node removed the node, and a later read failed or the state root came out wrong. From this
commit the snapshot keeps the counts, and it has a version field; the files made before are
rejected with a clear error.

- **Where it meets us:** the try-runtime command of our node is the upstream one. Our e2e
  tests use the live state with no snapshot and were not affected; a run from a snapshot, or
  a live run that also saves one, was.
- **Why it matters:** it is a tool that gave wrong results when checking a runtime upgrade
  against a snapshot. A "missing trie node" seen there in the past was this bug and not the
  migration. It is not in the workarounds register, as we carry no code for it.
- **How sure:** the change is read from the diff; how the lost counts break a state is
  reasoning from the code and was not run.
- **To follow:** the snapshot files kept from before the upgrade are to be made again.

[Note](substrate/116-134.md#s128)

### S137: the mDNS discovery gets the listen addresses of the node

The discovery behaviour of the networking passes the new listen addresses to the mDNS. In our
base it passes no swarm event to the mDNS at all, and the mDNS of the `libp2p` version we
have answers a query with the addresses it was told of, which is none.

- **Where it meets us:** every node with the mDNS on, which is the default outside `--dev`;
  we have no code in this path and no workaround for it.
- **Why it matters:** in our base the nodes on one local network do not find each other by
  mDNS. After the bump they do, which changes how a local or a test network of ours forms
  when no bootnodes are given.
- **How sure:** read from `sc-network` at our base and from `libp2p-mdns` 0.43.1; not run.
- **To follow:** the fix is partial: the expired listen addresses are still not passed, also
  at `polkadot-v1.0.0`, so a stale address stays in the answers until a restart.

[Note](substrate/135-153.md#s137)

## New capabilities and directions

### S009, S012: the genesis building moves towards the runtime wasm

The genesis code of the pallets is compiled into the runtime wasm from S009 on, and S012
renames the genesis config of the runtime to `RuntimeGenesisConfig`, with the old name kept
as an alias. Upstream names the aim: a genesis that the runtime builds, with no native
runtime. The thread goes on in this range: S045 makes the genesis configs serializable in the
wasm, S097 deprecates the old name, S124 continues it, and S169 stops the node from executing
the native runtime at all.

- **Where it meets us:** the `build` of 11 of our pallets becomes a part of our wasm; the node
  builds the genesis from the native runtime and uses the native executor today.
- **Why it matters:** it is a thread that ends with the native runtime gone, which changes how
  our node builds its chain specs. Within this step it costs build fixes only.
- **How sure:** read from the diffs; that our pallets build for the wasm is to be confirmed by
  the bump.

[Notes](substrate/001-020.md#s009)

### S033: `derive_impl` and the default config of a pallet

`frame-support` gains `#[pallet::config(with_default)]` and `#[derive_impl]`, by which an
`impl Config` takes the items it does not give from a registered default. `frame_system` gets
a default test configuration.

- **Where it meets us:** nothing uses it; `frame_system::Config` is written out in full in 18
  of our files, the runtime and the mocks.
- **Why it matters:** it fits the mocks, which repeat the same configuration and break together
  on every change of it. Only `frame_system` has defaults at this commit, so it is a direction
  and not something for this step.
- **How sure:** read from the diff. The same commit makes the pallet macro drop, with no error,
  a `#[pallet::...]` attribute on a config item that it does not know, so a misspelled
  `#[pallet::constant]` loses the constant from the metadata in silence; that is reasoning from
  the parser and was not compiled.

[Note](substrate/021-039.md#s033)

### S140: the V15 metadata is stable

The V15 metadata, which describes the runtime APIs and the outer enums, gets the version
number 15 in place of the unstable marker. `metadata()` stays at V14.

- **Where it meets us:** our runtime forwards the three metadata methods
  (`crates/humanode-runtime/src/lib.rs:1143-1153`), so it reports the versions 14 and 15 and
  serves V15 once a runtime built on this release is on the chain.
- **Why it matters:** the clients of our chain can read the runtime APIs from the metadata. A
  client that picks the latest version it knows starts getting V15.
- **How sure:** read from the diff; which version `@polkadot/api` of our e2e tests fetches was
  not checked.
- **To follow:** the e2e tests and our tools against a node with the new runtime.

[Note](substrate/135-153.md#s140)

### S142: a wrapper for the versioned migrations

`frame-support` gains `VersionedRuntimeUpgrade`, which runs a migration only from a given
on-chain storage version and sets the new one. It is under an `experimental` feature.

- **Where it meets us:** nothing changes; our migrations do the same by hand
  (`crates/pallet-humanode-session/src/migrations/v1.rs:24-35`).
- **Why it matters:** it is the upstream form of what we write ourselves, to take up when it
  leaves the experimental feature. It does not replace W10.
- **How sure:** read from the diff.

[Note](substrate/135-153.md#s142)

## Changes that break the build and nothing else

Not findings; listed so that the bump PR has them in one place.

- **S002:** `HoldIdentifier` becomes `RuntimeHoldReason` in the config of `pallet_balances`: our runtime and 12 mocks.
- **S045:** the genesis configs derive serde in the wasm, and `MaybeSerializeDeserialize` is a real bound there: our types that derive serde under `std` only (`pallet-bioauth`, `pallet-token-claims`, `pallet-pot`, `primitives-ethereum`, `primitives-auth-ticket`, `vesting-schedule-linear`, `robonode::PublicKey` in the runtime) and their manifests. It belongs with the S009 and S012 thread in the report; see the [note](substrate/040-058.md#s045).
- **S097:** the `GenesisConfig` alias of `construct_runtime` is deprecated in favour of `RuntimeGenesisConfig`: warnings in the node's chain spec, the runtime tests and the mocks, which fail our clippy job (`-D warnings`).
- **S104:** the defaults of `benchmark pallet` change to 50 steps and 20 repeats: the help snapshot `utils/e2e-tests/bash/fixtures/help-output/help.benchmark.pallet.stdout.txt` needs the new values.
- **S116:** the help output gains `--kademlia-replication-factor`: the fixtures `help.stdout.txt` and `help.bioauth.auth-url.stdout.txt` of the e2e help test.
- **S121:** the `frame_support::once_cell` re-export is removed: 8 of our test and mock files take `Lazy` from it.
- **S130:** `construct_runtime` generates more code; the `recursion_limit` of 256 in our runtime may need raising, which only the build shows.
- **S138:** `PalletCmd::run` takes the extra host functions as its second type parameter, in
  place of the executor dispatch: `crates/humanode-peer/src/cli/run.rs:162`.
- **S154:** `SubstrateCli::native_runtime_version` is removed: `crates/humanode-peer/src/cli/root.rs:56`.
- **S169:** `sc_service::build_offchain_workers` is removed, `sc_consensus_babe::import_queue` takes `ImportQueueParams`, `GrandpaParams` gains `offchain_tx_pool_factory`: `crates/humanode-peer/src/service/mod.rs` `:180`, `:358`, `:555` (see the report entry: what is passed matters).
- **S169:** `frame_system::Config` loses `BlockNumber`, `Header` and `Index` and gains `Block` and `Nonce`; `T::BlockNumber` becomes `BlockNumberFor<T>`: our runtime, our pallets and the mocks of about 25 crates.
- **S169:** `GenesisBuild<T>` on a genesis config with no `T` parameter no longer works with the pallet macro: `pallet-ethereum-chain-id`, `pallet-dummy-precompiles-code`, `pallet-chain-properties`, `pallet-humanode-fee-params`; the other seven pallets with a genesis, and the `where` clause of our `construct_runtime`, get deprecation warnings.
- **S169:** `benchmark pallet` has no `--execution` flag: the CI command at `.github/actions/plan/modes.ts:54`, and the help output fixtures of the e2e tests.
