# Upstream crates in our dependency tree

Generated from `Cargo.lock` of `humanode-network/humanode` and from the crate manifests of the
upstream checkouts. A commit that touches none of these directories is noise by construction.

Substrate: 119 of 256 crates are in our tree, 72 of them are direct dependencies.

## Substrate

| Crate | Upstream directory | Direct |
| --- | --- | --- |
| `fork-tree` | `utils/fork-tree` |  |
| `frame-benchmarking` | `frame/benchmarking` | yes |
| `frame-benchmarking-cli` | `utils/frame/benchmarking-cli` | yes |
| `frame-executive` | `frame/executive` | yes |
| `frame-remote-externalities` | `utils/frame/remote-externalities` |  |
| `frame-support` | `frame/support` | yes |
| `frame-support-procedural` | `frame/support/procedural` |  |
| `frame-support-procedural-tools` | `frame/support/procedural/tools` |  |
| `frame-support-procedural-tools-derive` | `frame/support/procedural/tools/derive` |  |
| `frame-system` | `frame/system` | yes |
| `frame-system-benchmarking` | `frame/system/benchmarking` | yes |
| `frame-system-rpc-runtime-api` | `frame/system/rpc/runtime-api` | yes |
| `frame-try-runtime` | `frame/try-runtime` | yes |
| `pallet-authorship` | `frame/authorship` | yes |
| `pallet-babe` | `frame/babe` | yes |
| `pallet-balances` | `frame/balances` | yes |
| `pallet-grandpa` | `frame/grandpa` | yes |
| `pallet-im-online` | `frame/im-online` | yes |
| `pallet-multisig` | `frame/multisig` | yes |
| `pallet-session` | `frame/session` | yes |
| `pallet-sudo` | `frame/sudo` | yes |
| `pallet-timestamp` | `frame/timestamp` | yes |
| `pallet-transaction-payment` | `frame/transaction-payment` | yes |
| `pallet-transaction-payment-rpc` | `frame/transaction-payment/rpc` | yes |
| `pallet-transaction-payment-rpc-runtime-api` | `frame/transaction-payment/rpc/runtime-api` | yes |
| `pallet-utility` | `frame/utility` | yes |
| `sc-allocator` | `client/allocator` |  |
| `sc-basic-authorship` | `client/basic-authorship` | yes |
| `sc-block-builder` | `client/block-builder` |  |
| `sc-chain-spec` | `client/chain-spec` | yes |
| `sc-chain-spec-derive` | `client/chain-spec/derive` | yes |
| `sc-cli` | `client/cli` | yes |
| `sc-client-api` | `client/api` | yes |
| `sc-client-db` | `client/db` |  |
| `sc-consensus` | `client/consensus/common` | yes |
| `sc-consensus-babe` | `client/consensus/babe` | yes |
| `sc-consensus-babe-rpc` | `client/consensus/babe/rpc` | yes |
| `sc-consensus-epochs` | `client/consensus/epochs` | yes |
| `sc-consensus-grandpa` | `client/consensus/grandpa` | yes |
| `sc-consensus-grandpa-rpc` | `client/consensus/grandpa/rpc` | yes |
| `sc-consensus-slots` | `client/consensus/slots` |  |
| `sc-executor` | `client/executor` | yes |
| `sc-executor-common` | `client/executor/common` |  |
| `sc-executor-wasmtime` | `client/executor/wasmtime` |  |
| `sc-informant` | `client/informant` |  |
| `sc-keystore` | `client/keystore` |  |
| `sc-network` | `client/network` | yes |
| `sc-network-bitswap` | `client/network/bitswap` |  |
| `sc-network-common` | `client/network/common` |  |
| `sc-network-gossip` | `client/network-gossip` |  |
| `sc-network-light` | `client/network/light` |  |
| `sc-network-sync` | `client/network/sync` | yes |
| `sc-network-transactions` | `client/network/transactions` |  |
| `sc-offchain` | `client/offchain` |  |
| `sc-peerset` | `client/peerset` |  |
| `sc-proposer-metrics` | `client/proposer-metrics` |  |
| `sc-rpc` | `client/rpc` | yes |
| `sc-rpc-api` | `client/rpc-api` | yes |
| `sc-rpc-server` | `client/rpc-servers` |  |
| `sc-rpc-spec-v2` | `client/rpc-spec-v2` | yes |
| `sc-service` | `client/service` | yes |
| `sc-state-db` | `client/state-db` |  |
| `sc-storage-monitor` | `client/storage-monitor` |  |
| `sc-sysinfo` | `client/sysinfo` |  |
| `sc-telemetry` | `client/telemetry` | yes |
| `sc-tracing` | `client/tracing` | yes |
| `sc-tracing-proc-macro` | `client/tracing/proc-macro` |  |
| `sc-transaction-pool` | `client/transaction-pool` | yes |
| `sc-transaction-pool-api` | `client/transaction-pool/api` | yes |
| `sc-utils` | `client/utils` | yes |
| `sp-api` | `primitives/api` | yes |
| `sp-api-proc-macro` | `primitives/api/proc-macro` |  |
| `sp-application-crypto` | `primitives/application-crypto` | yes |
| `sp-arithmetic` | `primitives/arithmetic` |  |
| `sp-block-builder` | `primitives/block-builder` | yes |
| `sp-blockchain` | `primitives/blockchain` | yes |
| `sp-consensus` | `primitives/consensus/common` | yes |
| `sp-consensus-aura` | `primitives/consensus/aura` |  |
| `sp-consensus-babe` | `primitives/consensus/babe` | yes |
| `sp-consensus-grandpa` | `primitives/consensus/grandpa` | yes |
| `sp-consensus-slots` | `primitives/consensus/slots` |  |
| `sp-core` | `primitives/core` | yes |
| `sp-core-hashing` | `primitives/core/hashing` |  |
| `sp-core-hashing-proc-macro` | `primitives/core/hashing/proc-macro` | yes |
| `sp-database` | `primitives/database` |  |
| `sp-debug-derive` | `primitives/debug-derive` |  |
| `sp-externalities` | `primitives/externalities` |  |
| `sp-inherents` | `primitives/inherents` | yes |
| `sp-io` | `primitives/io` | yes |
| `sp-keyring` | `primitives/keyring` | yes |
| `sp-keystore` | `primitives/keystore` | yes |
| `sp-maybe-compressed-blob` | `primitives/maybe-compressed-blob` |  |
| `sp-metadata-ir` | `primitives/metadata-ir` |  |
| `sp-offchain` | `primitives/offchain` | yes |
| `sp-panic-handler` | `primitives/panic-handler` | yes |
| `sp-rpc` | `primitives/rpc` |  |
| `sp-runtime` | `primitives/runtime` | yes |
| `sp-runtime-interface` | `primitives/runtime-interface` | yes |
| `sp-runtime-interface-proc-macro` | `primitives/runtime-interface/proc-macro` |  |
| `sp-session` | `primitives/session` | yes |
| `sp-staking` | `primitives/staking` | yes |
| `sp-state-machine` | `primitives/state-machine` |  |
| `sp-statement-store` | `primitives/statement-store` |  |
| `sp-std` | `primitives/std` | yes |
| `sp-storage` | `primitives/storage` |  |
| `sp-timestamp` | `primitives/timestamp` | yes |
| `sp-tracing` | `primitives/tracing` | yes |
| `sp-transaction-pool` | `primitives/transaction-pool` | yes |
| `sp-transaction-storage-proof` | `primitives/transaction-storage-proof` |  |
| `sp-trie` | `primitives/trie` |  |
| `sp-version` | `primitives/version` | yes |
| `sp-version-proc-macro` | `primitives/version/proc-macro` |  |
| `sp-wasm-interface` | `primitives/wasm-interface` |  |
| `sp-weights` | `primitives/weights` |  |
| `substrate-frame-rpc-system` | `utils/frame/rpc/system` | yes |
| `substrate-prometheus-endpoint` | `utils/prometheus` | yes |
| `substrate-rpc-client` | `utils/frame/rpc/client` |  |
| `substrate-wasm-builder` | `utils/wasm-builder` | yes |
| `try-runtime-cli` | `utils/frame/try-runtime/cli` | yes |

Frontier: 22 of 35 crates are in our tree.

## Frontier

| Crate | Upstream directory |
| --- | --- |
| `fc-cli` | `client/cli` |
| `fc-consensus` | `client/consensus` |
| `fc-db` | `client/db` |
| `fc-mapping-sync` | `client/mapping-sync` |
| `fc-rpc` | `client/rpc` |
| `fc-rpc-core` | `client/rpc-core` |
| `fc-storage` | `client/storage` |
| `fp-account` | `primitives/account` |
| `fp-consensus` | `primitives/consensus` |
| `fp-ethereum` | `primitives/ethereum` |
| `fp-evm` | `primitives/evm` |
| `fp-rpc` | `primitives/rpc` |
| `fp-self-contained` | `primitives/self-contained` |
| `fp-storage` | `primitives/storage` |
| `pallet-ethereum` | `frame/ethereum` |
| `pallet-evm` | `frame/evm` |
| `pallet-evm-precompile-blake2` | `frame/evm/precompile/blake2` |
| `pallet-evm-precompile-bn128` | `frame/evm/precompile/bn128` |
| `pallet-evm-precompile-modexp` | `frame/evm/precompile/modexp` |
| `pallet-evm-precompile-sha3fips` | `frame/evm/precompile/sha3fips` |
| `pallet-evm-precompile-simple` | `frame/evm/precompile/simple` |
| `pallet-evm-test-vector-support` | `frame/evm/test-vector-support` |
