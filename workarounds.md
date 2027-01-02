# Register of our workarounds

The places where our code works around upstream: something is broken, missing or not exposed
there, and we carry code for it. Every upstream commit of a step is checked against this
register, so that a fix is noticed and the workaround goes.

It is built by scanning our code for the comments that say so, the references to the upstream
issues and PRs, the storage aliases, and the copies of upstream code. A workaround that is not
marked as one in the code can be missing here; add it when it is found.

Paths are in `humanode-network/humanode` at `d2dead28` (master, 2027-01-02).

| ID | Where | What we carry | What upstream change retires it |
| --- | --- | --- | --- |
| W01 | `crates/humanode-runtime/src/lib.rs:330`, `:371` | `WeightInfo = ()` for `pallet_babe` and `pallet_grandpa`: "babe weights are broken", "grandpa weights are broken" (our #578) | usable benchmarked weights for these pallets |
| W02 | `crates/pallet-humanode-session/src/lib.rs:300` | the deprecated `remove_prefix` in place of `clear_prefix`: "switch to `clear_prefix` after the API is fixed" (our #388) | a `clear_prefix` that can be relied on to clear all of a prefix |
| W03 | `crates/pallet-bioauth/src/lib.rs:757` | `ValidateUnsigned` lets everything through and the real check is in a signed extension (substrate#3419) | unsigned validation with access to what the extension has; later, the transaction extensions |
| W04 | `crates/humanode-peer/src/service/mod.rs:543` | the GRANDPA gossip duration and justification period are hardcoded in the node (substrate#1578) | these values coming from the chain spec |
| W05 | `crates/precompile-utils/src/lib.rs:284`, `:317` | copies of the EVM gas cost formulas for logs and calls, "not publicly exposed by the crates" | the `evm` crate exposing these costs |
| W06 | `crates/humanode-runtime/src/lib.rs:1001` | the low-s signature check is in `check_self_contained`; it does not cover the signers recovered in `pallet_ethereum::on_initialize` | the check inside Frontier's signer recovery |
| W07 | `crates/humanode-runtime/src/lib.rs:1014` | the init code size check (EIP-3860) is in `check_self_contained`, as Frontier's validation does not do it | Frontier validating the init code size |
| W08 | `crates/pallet-token-claims/src/lib.rs:437` | a storage layer written out with `with_transaction`, as `with_storage_layer` only takes the error types that any `DispatchError` converts into | a storage layer helper that is generic over the error type |
| W09 | `crates/weights-renderer`, `utils/weights/assets/data.hbs` | the benchmarking data is extracted by rendering a template, and the weight files are rendered by our own tool, as the writer of the benchmarking CLI is private (our #1716) | the benchmarking CLI exposing its writer or its analysed data |
| W10 | `crates/humanode-runtime/src/storage_version_initializer.rs:23` | a migration that sets the on-chain storage version of a pallet added after genesis (substrate#14641) | upstream handling the storage version of such pallets |
| W11 | `crates/pallet-humanode-session/src/migrations/v1.rs:13` | a storage alias for the previous layout of our own storage | none; it is ours |
| W12 | `crates/humanode-runtime/build.rs` | the wasm is built with `-C target-cpu=mvp` and `-C target-feature=-sign-ext` | the wasm builder selecting the wasm features by itself |
| W13 | `crates/humanode-runtime/src/lib.rs:455` | the holds and the freezes of `pallet_balances` are configured off (`HoldIdentifier = ()`, zero limits), after substrate#12951 | none; it is a choice, listed as it follows every change to the holds |
| W14 | `crates/precompile-evm-to-native-swap/src/lib.rs:47`, `crates/pallet-native-to-evm-swap/src/lib.rs:62` | the `Mutate` fungible interface where `Balanced` is wanted (our #1462) | none upstream; listed as it follows every change to the fungible traits |
| W15 | our Substrate fork, 4 commits; our Frontier fork, 6 commits | the backports and the external account provider | the same changes in the upstream releases |

Not on `master` yet, to add when they land: the storage alias for the `SetIdSession` storage of
`pallet_grandpa`, which the pallet does not expose (our #1737).
