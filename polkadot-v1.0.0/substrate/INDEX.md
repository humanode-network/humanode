# Substrate: index

Every commit of [`polkadot-v0.9.43...polkadot-v1.0.0`](https://github.com/paritytech/substrate/compare/polkadot-v0.9.43...paritytech:substrate:polkadot-v1.0.0), in the upstream order, one sentence each.
The tags are explained in [`METHOD.md`](../../METHOD.md). A number that is a link has a note.

Reviewed so far: S001 to S020 of 171.

| # | Commit | PR | Tag | What it is |
| --- | --- | --- | --- | --- |
| S001 | [`b2b90a67`](https://github.com/paritytech/substrate/commit/b2b90a67) | #14214 | `api` | Removes a duplicate hash type from the MMR pallet, which we do not use; in `sp-runtime` the output of the `Hash` trait gains an `EncodeLike` bound, which the hashers we use satisfy. |
| S002 | [`79d37ef4`](https://github.com/paritytech/substrate/commit/79d37ef4) | #13869 | `api` | Renames `HoldIdentifier` to `RuntimeHoldReason` in the config of `pallet_balances`; it breaks the build in our runtime and in 12 of our mocks, and changes no behaviour for us as we have the holds off. |
| S003 | [`b0a16c2c`](https://github.com/paritytech/substrate/commit/b0a16c2c) | #14212 | `noise` | Drops a `pin_project` use in the transactions networking; the behaviour is the same. |
| S004 | [`2cc2e05e`](https://github.com/paritytech/substrate/commit/2cc2e05e) | #14189 | `api` | Lets a host function be under a `cfg` attribute, and changes how the `runtime_interface` macro builds the list of the host functions; our tracing host API uses the macro and gets the same list. |
| S005 | [`0cf64f8b`](https://github.com/paritytech/substrate/commit/0cf64f8b) | #14217 | `base` | Makes the BEEFY client cope with a reset of the BEEFY pallet; we do not use BEEFY, and the commit is in our base already. |
| [S006](001-020.md#s006) | [`5a4f49bd`](https://github.com/paritytech/substrate/commit/5a4f49bd) | #14216 | `behaviour` | The syncing engine does not evict the inactive peers for the first two minutes after it starts. |
| S007 | [`b8169b78`](https://github.com/paritytech/substrate/commit/b8169b78) | #12984 | `noise` | Adds the asset conversion pallet, which we do not use; `frame-support` gains an `Incrementable` trait and a helper on the `fungibles` traits, which are additions. |
| S008 | [`51d06cd0`](https://github.com/paritytech/substrate/commit/51d06cd0) | #14227 | `noise` | Bumps a CI tool version. |
| [S009](001-020.md#s009) | [`f4cb21c8`](https://github.com/paritytech/substrate/commit/f4cb21c8) | #14107 | `new` | `GenesisBuild::build` is compiled for the runtime wasm as well, as a step to the genesis being built by the runtime with no native code. |
| S010 | [`46127a9a`](https://github.com/paritytech/substrate/commit/46127a9a) | #12714 | `noise` | Adds a call to the proxy pallet, which we do not use. |
| S011 | [`3846c2cd`](https://github.com/paritytech/substrate/commit/3846c2cd) | #13625 | `noise` | Bumps the `platforms` dependency of the build script utilities. |
| [S012](001-020.md#s012) | [`5b255b2e`](https://github.com/paritytech/substrate/commit/5b255b2e) | #14210 | `api` | `construct_runtime` names the genesis config of the runtime `RuntimeGenesisConfig` and keeps `GenesisConfig` as an alias; the JSON form in the chain specs is the same. |
| S013 | [`c470fc28`](https://github.com/paritytech/substrate/commit/c470fc28) | #14115 | `noise` | Adds documentation guidelines. |
| S014 | [`8b1af507`](https://github.com/paritytech/substrate/commit/8b1af507) | #14215 | `noise` | Fixes a helper of the upstream test utilities. |
| S015 | [`10f06f41`](https://github.com/paritytech/substrate/commit/10f06f41) | #14185 | `noise` | Improves the documentation of a call of the staking pallet, which we do not use. |
| S016 | [`a6de5999`](https://github.com/paritytech/substrate/commit/a6de5999) | #14244 | `api` | Renames a parameter of the unstable `chainHead` RPC from `runtimeUpdates` to `withRuntime`; our node serves this RPC through `sc-service`, so its clients, if there are any, see the rename. |
| S017 | [`eddd1336`](https://github.com/paritytech/substrate/commit/eddd1336) | #14211 | `noise` | Bumps the `lru` dependency of the executor and the networking caches. |
| S018 | [`b8d7dd51`](https://github.com/paritytech/substrate/commit/b8d7dd51) | #14228 | `api` | The wasm builder fails the build of a runtime with no `runtime_version` wasm section; our runtime has it. |
| S019 | [`f3b12d9b`](https://github.com/paritytech/substrate/commit/f3b12d9b) | #14171 | `noise` | Bumps a dependency of the `frame-support` macros. |
| S020 | [`84bbb765`](https://github.com/paritytech/substrate/commit/84bbb765) | #14239 | `noise` | Corrects a comment in the networking. |
