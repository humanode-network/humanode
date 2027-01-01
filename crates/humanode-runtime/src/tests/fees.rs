//! Tests to verify the fee prices.

// Allow simple integer arithmetic in tests.
#![allow(clippy::arithmetic_side_effects)]

use ethereum::EIP1559Transaction;
use fp_rpc::runtime_decl_for_ethereum_runtime_rpc_api::EthereumRuntimeRPCApi as _;
use frame_support::{
    assert_ok,
    traits::{Currency, GetStorageVersion, OnRuntimeUpgrade, StorageVersion},
};
use pallet_transaction_payment_rpc_runtime_api::{
    runtime_decl_for_transaction_payment_api::TransactionPaymentApi,
    runtime_decl_for_transaction_payment_call_api::TransactionPaymentCallApi,
};
use sp_runtime::FixedPointNumber;

use super::*;
use crate::dev_utils::*;
use crate::opaque::SessionKeys;

const INIT_BALANCE: Balance = 10u128.pow(18 + 6);
const ONE_BALANCE_UNIT: Balance = 10u128.pow(18);

/// The fee the baseline fee constants price a simple transfer at: 1 HMND.
const BASELINE_TRANSFER_FEE: Balance = ONE_BALANCE_UNIT;

const EVM_TEST_ACCOUNT: H160 = H160(hex_literal::hex!(
    "FFFF000000000000000000000000000000000000"
));

/// Build test externalities from the custom genesis.
/// Using this call requires manual assertions on the genesis init logic.
fn new_test_ext_with() -> sp_io::TestExternalities {
    let authorities = [authority_keys("Alice")];
    let bootnodes = vec![account_id("Alice")];
    let endowed_accounts = [account_id("Alice"), account_id("Bob")];
    let pot_accounts = vec![FeesPot::account_id()];
    // Build test genesis.
    let config = GenesisConfig {
        balances: BalancesConfig {
            balances: {
                endowed_accounts
                    .iter()
                    .cloned()
                    .chain(pot_accounts)
                    .map(|k| (k, INIT_BALANCE))
                    .chain(
                        [(
                            TreasuryPot::account_id(),
                            10 * INIT_BALANCE
                        ),
                        (
                            TokenClaimsPot::account_id(),
                            <Balances as frame_support::traits::Currency<AccountId>>::minimum_balance(),
                        ),
                        (
                            NativeToEvmSwapBridgePot::account_id(),
                            <Balances as frame_support::traits::Currency<AccountId>>::minimum_balance(),
                        )]
                    )
                    .collect()
            },
        },
        session: SessionConfig {
            keys: authorities
                .iter()
                .map(|x| {
                    (
                        x.0.clone(),
                        x.0.clone(),
                        SessionKeys {
                            babe: x.1.clone(),
                            grandpa: x.2.clone(),
                            im_online: x.3.clone(),
                        },
                    )
                })
                .collect::<Vec<_>>(),
        },
        babe: BabeConfig {
            authorities: vec![],
            epoch_config: Some(BABE_GENESIS_EPOCH_CONFIG),
        },
        bootnodes: BootnodesConfig {
            bootnodes: bootnodes.try_into().unwrap(),
        },
        evm: EVMConfig {
            accounts: {
                let evm_accounts = vec![
                    (
                        EvmToNativeSwapBridgePot::account_id(),
                        <EvmBalances as frame_support::traits::Currency<
                                EvmAccountId,
                            >>::minimum_balance()
                            .into()
                    ),
                    (
                        EVM_TEST_ACCOUNT,
                        INIT_BALANCE.into()
                    ),
                ];

                evm_accounts
                    .into_iter()
                    .map(|(account_id, balance)| {
                        (
                            account_id,
                            fp_evm::GenesisAccount {
                                balance,
                                code: Default::default(),
                                nonce: Default::default(),
                                storage: Default::default(),
                            },
                        )
                    })
                    .collect()
            },
        },
        ..Default::default()
    };
    let storage = config.build_storage().unwrap();

    // Make test externalities from the storage.
    let mut ext = sp_io::TestExternalities::new(storage);

    // Provide the keystore.
    ext.register_extension(sp_keystore::KeystoreExt(keystore().into()));

    ext
}

/// Crate a new keystore and populate it with some keys to use in tests.
fn keystore() -> sp_keystore::testing::MemoryKeystore {
    use sp_keystore::Keystore;

    let store = sp_keystore::testing::MemoryKeystore::new();
    store
        .sr25519_generate_new(crypto::KEY_TYPE, Some("//Alice"))
        .unwrap();
    store
}

fn assert_within(effective_fee: Balance, expected_fee: Balance, epsilon: Balance) {
    let lower_threshold = expected_fee - epsilon;
    let upper_threshold = expected_fee + epsilon;

    assert!(
        effective_fee <= upper_threshold,
        "{effective_fee} is not within {epsilon} above {expected_fee} ({effective_fee} > {upper_threshold})"
    );
    assert!(
        effective_fee >= lower_threshold,
        "{effective_fee} is not within {epsilon} below {expected_fee} ({effective_fee} < {lower_threshold})"
    );
}

fn assert_fee(call: RuntimeCall, len: u32, expected_fee: Balance, epsilon: Balance) {
    let dispatch_info = TransactionPayment::query_call_info(call, len);
    assert_within(dispatch_info.partial_fee, expected_fee, epsilon)
}

/// The testing cryptography to match the real one we use for the accounts.
/// We use it to simulate the signatures in the test to estimate the tx size.
pub mod crypto {
    use sp_runtime::{
        app_crypto::{app_crypto, sr25519},
        KeyTypeId, MultiSignature, MultiSigner,
    };

    pub const KEY_TYPE: KeyTypeId = KeyTypeId(*b"test");
    app_crypto!(sr25519, KEY_TYPE);

    pub struct TestAuthId;

    impl frame_system::offchain::AppCrypto<MultiSigner, MultiSignature> for TestAuthId {
        type RuntimeAppPublic = Public;
        type GenericSignature = sp_core::sr25519::Signature;
        type GenericPublic = sp_core::sr25519::Public;
    }
}

fn switch_block() {
    use frame_support::traits::OnInitialize;

    if System::block_number() != 0 {
        AllPalletsWithSystem::on_finalize(System::block_number());
    }
    System::set_block_number(System::block_number() + 1);
    AllPalletsWithSystem::on_initialize(System::block_number());
}

/// A test that validates that a simple balance transfer with a keep alive costs 1 HMND
/// with the default fee params.
#[test]
fn simple_balances_transfer_keep_alive() {
    // Build the state from the config.
    new_test_ext_with().execute_with(move || {
        // Prepare a sample call to transfer 1 HMND.
        let call = RuntimeCall::Balances(pallet_balances::Call::transfer_keep_alive {
            dest: account_id("Bob").into(),
            value: ONE_BALANCE_UNIT,
        });

        // Compute the length of the extrinsic constraining this call.
        let (call, len) = {
            let sign_by = account_public("Alice");
            let signed_by_id = account_id("Alice");
            let (call, signature) = utils::create_transaction::<Runtime, crypto::TestAuthId>(
                call,
                sign_by,
                signed_by_id,
                0,
            )
            .unwrap();

            let extrinsic = {
                use sp_runtime::traits::Extrinsic;
                crate::UncheckedExtrinsic::new(call.clone(), Some(signature)).unwrap()
            };

            let encoded = extrinsic.encode();

            let len = encoded.len().try_into().unwrap();

            (call, len)
        };

        // The native fee multiplier in effect: the default one.
        let native_fee_multiplier = HumanodeFeeParams::native_fee_multiplier();
        assert_eq!(native_fee_multiplier, FixedU128::from_u32(1));

        // The expected fee that we aim to target: the baseline transfer fee scaled by the native
        // fee multiplier, 1 HMND.
        let expected_fee = native_fee_multiplier.saturating_mul_int(BASELINE_TRANSFER_FEE);

        // The tolerance within which the actual fee is allowed to be around the expected fee.
        let epsilon = expected_fee / 200;

        assert_fee(call, len, expected_fee, epsilon);
    })
}

/// A test that validates that the EVM gas price is the baseline fee per gas scaled by the EVM
/// fee multiplier.
#[test]
fn evm_gas_price() {
    // Build the state from the config.
    new_test_ext_with().execute_with(move || {
        // The EVM fee multiplier in effect: the default one.
        let evm_fee_multiplier = HumanodeFeeParams::evm_fee_multiplier();
        assert_eq!(evm_fee_multiplier, FixedU128::from_u32(2));

        let (gas_price, _weight) = <Runtime as pallet_evm::Config>::FeeCalculator::min_gas_price();

        let expected_gas_price =
            evm_fee_multiplier.saturating_mul_int(constants::evm_fees::FEE_PER_GAS_BASELINE);
        assert_eq!(gas_price, U256::from(expected_gas_price));
    })
}

/// A test that validates that the substrate-side fee estimate of a simple EVM balance transfer
/// is the gas-based fee the transaction is charged: 2 HMND with the default fee params.
/// Computes the fee via the `query_call_info` runtime API.
///
/// Ethereum transactions do not pay their fees through the transaction payment, so the runtime
/// answers the fee queries for them with the gas limit priced at the current gas price, and not
/// with the weight-based fee the transaction payment would compute.
#[test]
fn simple_evm_transaction_via_query_call_info() {
    // Build the state from the config.
    new_test_ext_with().execute_with(move || {
        switch_block();
        Timestamp::set(RuntimeOrigin::none(), 1000).unwrap();
        switch_block();

        // The gas price the runtime charges: the baseline fee per gas scaled by the default EVM
        // fee multiplier of 2.
        let expected_fee_per_gas = 2 * constants::evm_fees::FEE_PER_GAS_BASELINE;
        let fee_per_gas = <Runtime as pallet_evm::Config>::FeeCalculator::min_gas_price().0;
        assert_eq!(fee_per_gas, expected_fee_per_gas.into());

        // Prepare a sample call to transfer 1 HMND.
        let call = {
            let to = H160(hex_literal::hex!(
                "0000000000000000000000000000000000000000"
            ));

            RuntimeCall::Ethereum(pallet_ethereum::Call::transact {
                transaction: EthereumTransaction::EIP1559(EIP1559Transaction {
                    chain_id: <Runtime as pallet_evm::Config>::ChainId::get(),
                    nonce: 0.into(),
                    max_priority_fee_per_gas: 0.into(),
                    max_fee_per_gas: <Runtime as pallet_evm::Config>::FeeCalculator::min_gas_price(
                    )
                    .0,
                    gas_limit: 21000.into(), // simple transfer
                    action: ethereum::TransactionAction::Call(to),
                    value: U256::from(ONE_BALANCE_UNIT),
                    input: Default::default(),
                    access_list: Default::default(),
                    odd_y_parity: false,
                    r: Default::default(),
                    s: Default::default(),
                }),
            })
        };

        let call_info =
            <Runtime as TransactionPaymentCallApi<Block, Balance, RuntimeCall>>::query_call_info(
                call, 0,
            );

        // The fee is the gas limit at the gas price.
        assert_eq!(call_info.partial_fee, 21000 * expected_fee_per_gas);

        // The expected fee that we aim to target: the baseline transfer fee scaled by the EVM fee
        // multiplier, 2 HMND.
        let expected_fee = 2 * BASELINE_TRANSFER_FEE;

        // The tolerance within which the actual fee is allowed to be around the expected fee.
        let epsilon = expected_fee / 10;

        assert_within(call_info.partial_fee, expected_fee, epsilon);
    })
}

/// A test that validates that all the fee queries answer with the same gas-based fee for
/// an Ethereum transaction, and that the fee details report it as a whole.
#[test]
fn evm_transaction_fee_queries_agree() {
    // Build the state from the config.
    new_test_ext_with().execute_with(move || {
        // Prepare a sample call to transfer 1 HMND.
        let call = {
            let to = H160(hex_literal::hex!(
                "0000000000000000000000000000000000000000"
            ));

            RuntimeCall::Ethereum(pallet_ethereum::Call::transact {
                transaction: EthereumTransaction::EIP1559(EIP1559Transaction {
                    chain_id: <Runtime as pallet_evm::Config>::ChainId::get(),
                    nonce: 0.into(),
                    max_priority_fee_per_gas: 0.into(),
                    max_fee_per_gas: <Runtime as pallet_evm::Config>::FeeCalculator::min_gas_price(
                    )
                    .0,
                    gas_limit: 21000.into(), // simple transfer
                    action: ethereum::TransactionAction::Call(to),
                    value: U256::from(ONE_BALANCE_UNIT),
                    input: Default::default(),
                    access_list: Default::default(),
                    odd_y_parity: false,
                    r: Default::default(),
                    s: Default::default(),
                }),
            })
        };
        let extrinsic = crate::UncheckedExtrinsic::new_unsigned(call.clone());
        let len = extrinsic.encode().len().try_into().unwrap();

        let expected_fee = 21000 * 2 * constants::evm_fees::FEE_PER_GAS_BASELINE;
        let expected_fee_details = pallet_transaction_payment::FeeDetails {
            inclusion_fee: Some(pallet_transaction_payment::InclusionFee {
                base_fee: 0,
                len_fee: 0,
                adjusted_weight_fee: expected_fee,
            }),
            tip: 0,
        };

        let call_info =
            <Runtime as TransactionPaymentCallApi<Block, Balance, RuntimeCall>>::query_call_info(
                call.clone(),
                len,
            );
        assert_eq!(call_info.partial_fee, expected_fee);

        let call_fee_details = <Runtime as TransactionPaymentCallApi<
            Block,
            Balance,
            RuntimeCall,
        >>::query_call_fee_details(call, len);
        assert_eq!(call_fee_details, expected_fee_details);

        let info =
            <Runtime as TransactionPaymentApi<Block, Balance>>::query_info(extrinsic.clone(), len);
        assert_eq!(info.partial_fee, expected_fee);

        let fee_details =
            <Runtime as TransactionPaymentApi<Block, Balance>>::query_fee_details(extrinsic, len);
        assert_eq!(fee_details, expected_fee_details);
    })
}

/// A test that validates that the fee the fee queries answer with for an Ethereum transaction
/// follows the gas limit of the transaction and the EVM fee multiplier.
#[test]
fn evm_transaction_fee_query_follows_gas_limit_and_evm_fee_multiplier() {
    // Build the state from the config.
    new_test_ext_with().execute_with(move || {
        // Prepare a sample call to transfer 1 HMND with a gas limit above what it needs.
        let call = {
            let to = H160(hex_literal::hex!(
                "0000000000000000000000000000000000000000"
            ));

            RuntimeCall::Ethereum(pallet_ethereum::Call::transact {
                transaction: EthereumTransaction::EIP1559(EIP1559Transaction {
                    chain_id: <Runtime as pallet_evm::Config>::ChainId::get(),
                    nonce: 0.into(),
                    max_priority_fee_per_gas: 0.into(),
                    max_fee_per_gas: <Runtime as pallet_evm::Config>::FeeCalculator::min_gas_price(
                    )
                    .0,
                    gas_limit: 100_000.into(),
                    action: ethereum::TransactionAction::Call(to),
                    value: U256::from(ONE_BALANCE_UNIT),
                    input: Default::default(),
                    access_list: Default::default(),
                    odd_y_parity: false,
                    r: Default::default(),
                    s: Default::default(),
                }),
            })
        };

        let call_info =
            <Runtime as TransactionPaymentCallApi<Block, Balance, RuntimeCall>>::query_call_info(
                call.clone(),
                0,
            );
        assert_eq!(
            call_info.partial_fee,
            100_000 * 2 * constants::evm_fees::FEE_PER_GAS_BASELINE
        );

        assert_ok!(HumanodeFeeParams::set_evm_fee_multiplier(
            RuntimeOrigin::root(),
            FixedU128::from_u32(3),
        ));

        let call_info =
            <Runtime as TransactionPaymentCallApi<Block, Balance, RuntimeCall>>::query_call_info(
                call, 0,
            );
        assert_eq!(
            call_info.partial_fee,
            100_000 * 3 * constants::evm_fees::FEE_PER_GAS_BASELINE
        );
    })
}

/// A test that validates that the fee queries answer with the weight-based fee of
/// the transaction payment for the calls that are not Ethereum transactions.
#[test]
fn native_call_fee_queries_are_weight_based() {
    // Build the state from the config.
    new_test_ext_with().execute_with(move || {
        let call = RuntimeCall::Balances(pallet_balances::Call::transfer_keep_alive {
            dest: account_id("Bob").into(),
            value: ONE_BALANCE_UNIT,
        });
        let len = 149;

        let call_info =
            <Runtime as TransactionPaymentCallApi<Block, Balance, RuntimeCall>>::query_call_info(
                call.clone(),
                len,
            );
        assert_eq!(
            call_info,
            TransactionPayment::query_call_info(call.clone(), len)
        );

        let call_fee_details = <Runtime as TransactionPaymentCallApi<
            Block,
            Balance,
            RuntimeCall,
        >>::query_call_fee_details(call.clone(), len);
        assert_eq!(
            call_fee_details,
            TransactionPayment::query_call_fee_details(call, len)
        );
    })
}

/// A test that validates that a simple EVM balance transfer with a keep alive costs 2 HMND
/// with the default fee params.
/// Computes the fee via an estimate EVM runner invocation.
#[test]
fn simple_evm_transaction_via_runner_estimate() {
    // Build the state from the config.
    new_test_ext_with().execute_with(move || {
        switch_block();
        Timestamp::set(RuntimeOrigin::none(), 1000).unwrap();
        switch_block();

        let config = <Runtime as pallet_evm::Config>::config();

        // Prepare a sample call to transfer 1 HMND.
        let raw_value = ONE_BALANCE_UNIT;

        // The EVM fee multiplier in effect: the default one.
        let evm_fee_multiplier = HumanodeFeeParams::evm_fee_multiplier();
        assert_eq!(evm_fee_multiplier, FixedU128::from_u32(2));

        // Pay the gas price the runtime charges: the baseline fee per gas scaled by the default EVM
        // fee multiplier of 2.
        let expected_max_fee_per_gas = 2 * constants::evm_fees::FEE_PER_GAS_BASELINE;
        let max_fee_per_gas = <Runtime as pallet_evm::Config>::FeeCalculator::min_gas_price().0;
        assert_eq!(max_fee_per_gas, expected_max_fee_per_gas.into());

        let before = EvmBalances::total_balance(&EVM_TEST_ACCOUNT);

        let from = EVM_TEST_ACCOUNT;
        let to = H160(hex_literal::hex!(
            "0000000000000000000000000000000000000000"
        ));
        let data = Default::default();
        let value = raw_value.into();
        let gas_limit = 21000;
        let max_fee_per_gas = Some(max_fee_per_gas);
        let max_priority_fee_per_gas = None;
        let nonce = None;
        let access_list = Default::default();
        let is_transactional = true;
        let validate = true;

        let call_info =
            <<Runtime as pallet_evm::Config>::Runner as pallet_evm::Runner<Runtime>>::call(
                from,
                to,
                data,
                value,
                gas_limit,
                max_fee_per_gas,
                max_priority_fee_per_gas,
                nonce,
                access_list,
                is_transactional,
                validate,
                None,
                None,
                config,
            )
            .unwrap();
        assert_eq!(
            call_info,
            fp_evm::CallInfo {
                exit_reason: fp_evm::ExitReason::Succeed(fp_evm::ExitSucceed::Stopped),
                value: vec![],
                used_gas: fp_evm::UsedGas {
                    standard: 21000.into(),
                    effective: 21000.into(),
                },
                weight_info: Default::default(),
                logs: vec![]
            }
        );

        // The expected fee that we aim to target: the baseline transfer fee scaled by the EVM
        // fee multiplier, 2 HMND.
        let expected_fee = evm_fee_multiplier.saturating_mul_int(BASELINE_TRANSFER_FEE);

        // The tolerance within which the actual fee is allowed to be around the expected fee.
        let epsilon = expected_fee / 10;

        let after = EvmBalances::total_balance(&EVM_TEST_ACCOUNT);

        let effective_fee = before - after - raw_value;

        assert_within(effective_fee, expected_fee, epsilon);
    })
}

/// A test that validates that the native fees follow the native fee multiplier, and that the EVM
/// fees are not affected by it.
#[test]
fn native_fee_follows_native_fee_multiplier() {
    // Build the state from the config.
    new_test_ext_with().execute_with(move || {
        // Prepare a sample call to transfer 1 HMND.
        let call = RuntimeCall::Balances(pallet_balances::Call::transfer_keep_alive {
            dest: account_id("Bob").into(),
            value: ONE_BALANCE_UNIT,
        });

        // Compute the length of the extrinsic constraining this call.
        let (call, len) = {
            let sign_by = account_public("Alice");
            let signed_by_id = account_id("Alice");
            let (call, signature) = utils::create_transaction::<Runtime, crypto::TestAuthId>(
                call,
                sign_by,
                signed_by_id,
                0,
            )
            .unwrap();

            let extrinsic = {
                use sp_runtime::traits::Extrinsic;
                crate::UncheckedExtrinsic::new(call.clone(), Some(signature)).unwrap()
            };

            let encoded = extrinsic.encode();

            let len = encoded.len().try_into().unwrap();

            (call, len)
        };

        switch_block();
        Timestamp::set(RuntimeOrigin::none(), 1000).unwrap();
        switch_block();

        let config = <Runtime as pallet_evm::Config>::config();

        // Triple the native fees.
        let native_fee_multiplier = FixedU128::from_u32(3);
        assert_ok!(HumanodeFeeParams::set_native_fee_multiplier(
            RuntimeOrigin::root(),
            native_fee_multiplier
        ));

        // The expected fee: the baseline transfer fee scaled by the native fee multiplier, 3 HMND.
        let expected_fee = native_fee_multiplier.saturating_mul_int(BASELINE_TRANSFER_FEE);
        assert_fee(call.clone(), len, expected_fee, expected_fee / 200);

        // Halve the native fees.
        let native_fee_multiplier = FixedU128::from_rational(1, 2);
        assert_ok!(HumanodeFeeParams::set_native_fee_multiplier(
            RuntimeOrigin::root(),
            native_fee_multiplier
        ));

        // The expected fee: the baseline transfer fee scaled by the native fee multiplier,
        // 0.5 HMND.
        let expected_fee = native_fee_multiplier.saturating_mul_int(BASELINE_TRANSFER_FEE);
        assert_fee(call, len, expected_fee, expected_fee / 200);

        // The EVM fees are still at the default level: the gas price is the baseline fee per gas
        // scaled by the default EVM fee multiplier of 2.
        let expected_max_fee_per_gas = 2 * constants::evm_fees::FEE_PER_GAS_BASELINE;
        let max_fee_per_gas = <Runtime as pallet_evm::Config>::FeeCalculator::min_gas_price().0;
        assert_eq!(max_fee_per_gas, expected_max_fee_per_gas.into());

        // Prepare a sample call to transfer 1 HMND.
        let raw_value = ONE_BALANCE_UNIT;

        let before = EvmBalances::total_balance(&EVM_TEST_ACCOUNT);

        let from = EVM_TEST_ACCOUNT;
        let to = H160(hex_literal::hex!(
            "0000000000000000000000000000000000000000"
        ));
        let data = Default::default();
        let value = raw_value.into();
        let gas_limit = 21000;
        let max_fee_per_gas = Some(max_fee_per_gas);
        let max_priority_fee_per_gas = None;
        let nonce = None;
        let access_list = Default::default();
        let is_transactional = true;
        let validate = true;

        let call_info =
            <<Runtime as pallet_evm::Config>::Runner as pallet_evm::Runner<Runtime>>::call(
                from,
                to,
                data,
                value,
                gas_limit,
                max_fee_per_gas,
                max_priority_fee_per_gas,
                nonce,
                access_list,
                is_transactional,
                validate,
                None,
                None,
                config,
            )
            .unwrap();
        assert_eq!(
            call_info,
            fp_evm::CallInfo {
                exit_reason: fp_evm::ExitReason::Succeed(fp_evm::ExitSucceed::Stopped),
                value: vec![],
                used_gas: fp_evm::UsedGas {
                    standard: 21000.into(),
                    effective: 21000.into(),
                },
                weight_info: Default::default(),
                logs: vec![]
            }
        );

        // The expected fee: the baseline transfer fee scaled by the default EVM fee multiplier
        // of 2, 2 HMND.
        let expected_fee = 2 * BASELINE_TRANSFER_FEE;

        // The tolerance within which the actual fee is allowed to be around the expected fee.
        let epsilon = expected_fee / 10;

        let after = EvmBalances::total_balance(&EVM_TEST_ACCOUNT);

        let effective_fee = before - after - raw_value;

        assert_within(effective_fee, expected_fee, epsilon);
    })
}

/// A test that validates that the EVM fees follow the EVM fee multiplier, and that the native fees
/// are not affected by it.
#[test]
fn evm_fee_follows_evm_fee_multiplier() {
    // Build the state from the config.
    new_test_ext_with().execute_with(move || {
        // Prepare a sample call to transfer 1 HMND.
        let call = RuntimeCall::Balances(pallet_balances::Call::transfer_keep_alive {
            dest: account_id("Bob").into(),
            value: ONE_BALANCE_UNIT,
        });

        // Compute the length of the extrinsic constraining this call.
        let (call, len) = {
            let sign_by = account_public("Alice");
            let signed_by_id = account_id("Alice");
            let (call, signature) = utils::create_transaction::<Runtime, crypto::TestAuthId>(
                call,
                sign_by,
                signed_by_id,
                0,
            )
            .unwrap();

            let extrinsic = {
                use sp_runtime::traits::Extrinsic;
                crate::UncheckedExtrinsic::new(call.clone(), Some(signature)).unwrap()
            };

            let encoded = extrinsic.encode();

            let len = encoded.len().try_into().unwrap();

            (call, len)
        };

        switch_block();
        Timestamp::set(RuntimeOrigin::none(), 1000).unwrap();
        switch_block();

        let config = <Runtime as pallet_evm::Config>::config();

        // Triple the EVM fees.
        let evm_fee_multiplier = FixedU128::from_u32(3);
        assert_ok!(HumanodeFeeParams::set_evm_fee_multiplier(
            RuntimeOrigin::root(),
            evm_fee_multiplier
        ));

        // The gas price: the baseline fee per gas scaled by the EVM fee multiplier.
        let expected_max_fee_per_gas =
            evm_fee_multiplier.saturating_mul_int(constants::evm_fees::FEE_PER_GAS_BASELINE);
        let max_fee_per_gas = <Runtime as pallet_evm::Config>::FeeCalculator::min_gas_price().0;
        assert_eq!(max_fee_per_gas, expected_max_fee_per_gas.into());

        // The gas price exposed via the runtime API follows too.
        assert_eq!(Runtime::gas_price(), max_fee_per_gas);

        // Prepare a sample call to transfer 1 HMND.
        let raw_value = ONE_BALANCE_UNIT;

        let before = EvmBalances::total_balance(&EVM_TEST_ACCOUNT);

        let from = EVM_TEST_ACCOUNT;
        let to = H160(hex_literal::hex!(
            "0000000000000000000000000000000000000000"
        ));
        let data = Default::default();
        let value = raw_value.into();
        let gas_limit = 21000;
        let max_fee_per_gas = Some(max_fee_per_gas);
        let max_priority_fee_per_gas = None;
        let nonce = None;
        let access_list = Default::default();
        let is_transactional = true;
        let validate = true;

        let call_info =
            <<Runtime as pallet_evm::Config>::Runner as pallet_evm::Runner<Runtime>>::call(
                from,
                to,
                data,
                value,
                gas_limit,
                max_fee_per_gas,
                max_priority_fee_per_gas,
                nonce,
                access_list,
                is_transactional,
                validate,
                None,
                None,
                config,
            )
            .unwrap();
        assert_eq!(
            call_info,
            fp_evm::CallInfo {
                exit_reason: fp_evm::ExitReason::Succeed(fp_evm::ExitSucceed::Stopped),
                value: vec![],
                used_gas: fp_evm::UsedGas {
                    standard: 21000.into(),
                    effective: 21000.into(),
                },
                weight_info: Default::default(),
                logs: vec![]
            }
        );

        // The expected fee: the baseline transfer fee scaled by the EVM fee multiplier, 3 HMND.
        let expected_fee = evm_fee_multiplier.saturating_mul_int(BASELINE_TRANSFER_FEE);

        // The tolerance within which the actual fee is allowed to be around the expected fee.
        let epsilon = expected_fee / 10;

        let after = EvmBalances::total_balance(&EVM_TEST_ACCOUNT);

        let effective_fee = before - after - raw_value;

        assert_within(effective_fee, expected_fee, epsilon);

        // Halve the EVM fees.
        let evm_fee_multiplier = FixedU128::from_rational(1, 2);
        assert_ok!(HumanodeFeeParams::set_evm_fee_multiplier(
            RuntimeOrigin::root(),
            evm_fee_multiplier
        ));

        // The gas price: the baseline fee per gas scaled by the EVM fee multiplier.
        let expected_max_fee_per_gas =
            evm_fee_multiplier.saturating_mul_int(constants::evm_fees::FEE_PER_GAS_BASELINE);
        let max_fee_per_gas = <Runtime as pallet_evm::Config>::FeeCalculator::min_gas_price().0;
        assert_eq!(max_fee_per_gas, expected_max_fee_per_gas.into());

        // The gas price exposed via the runtime API follows too.
        assert_eq!(Runtime::gas_price(), max_fee_per_gas);

        // Prepare a sample call to transfer 1 HMND.
        let raw_value = ONE_BALANCE_UNIT;

        let before = EvmBalances::total_balance(&EVM_TEST_ACCOUNT);

        let from = EVM_TEST_ACCOUNT;
        let to = H160(hex_literal::hex!(
            "0000000000000000000000000000000000000000"
        ));
        let data = Default::default();
        let value = raw_value.into();
        let gas_limit = 21000;
        let max_fee_per_gas = Some(max_fee_per_gas);
        let max_priority_fee_per_gas = None;
        let nonce = None;
        let access_list = Default::default();
        let is_transactional = true;
        let validate = true;

        let call_info =
            <<Runtime as pallet_evm::Config>::Runner as pallet_evm::Runner<Runtime>>::call(
                from,
                to,
                data,
                value,
                gas_limit,
                max_fee_per_gas,
                max_priority_fee_per_gas,
                nonce,
                access_list,
                is_transactional,
                validate,
                None,
                None,
                config,
            )
            .unwrap();
        assert_eq!(
            call_info,
            fp_evm::CallInfo {
                exit_reason: fp_evm::ExitReason::Succeed(fp_evm::ExitSucceed::Stopped),
                value: vec![],
                used_gas: fp_evm::UsedGas {
                    standard: 21000.into(),
                    effective: 21000.into(),
                },
                weight_info: Default::default(),
                logs: vec![]
            }
        );

        // The expected fee: the baseline transfer fee scaled by the EVM fee multiplier, 0.5 HMND.
        let expected_fee = evm_fee_multiplier.saturating_mul_int(BASELINE_TRANSFER_FEE);

        // The tolerance within which the actual fee is allowed to be around the expected fee.
        let epsilon = expected_fee / 10;

        let after = EvmBalances::total_balance(&EVM_TEST_ACCOUNT);

        let effective_fee = before - after - raw_value;

        assert_within(effective_fee, expected_fee, epsilon);

        // The native fees are still at the default level: the baseline transfer fee, 1 HMND.
        let expected_fee = BASELINE_TRANSFER_FEE;
        assert_fee(call, len, expected_fee, expected_fee / 200);
    })
}

/// A test that validates that the migration enacting the fee multipliers of the previous runtime
/// reproduces the fee levels it charged: 10 HMND for a native transfer and 15 HMND for an EVM one.
#[test]
fn fee_params_migration_reproduces_previous_fee_levels() {
    // Build the state from the config.
    new_test_ext_with().execute_with(move || {
        // Prepare a sample call to transfer 1 HMND.
        let call = RuntimeCall::Balances(pallet_balances::Call::transfer_keep_alive {
            dest: account_id("Bob").into(),
            value: ONE_BALANCE_UNIT,
        });

        // Compute the length of the extrinsic constraining this call.
        let (call, len) = {
            let sign_by = account_public("Alice");
            let signed_by_id = account_id("Alice");
            let (call, signature) = utils::create_transaction::<Runtime, crypto::TestAuthId>(
                call,
                sign_by,
                signed_by_id,
                0,
            )
            .unwrap();

            let extrinsic = {
                use sp_runtime::traits::Extrinsic;
                crate::UncheckedExtrinsic::new(call.clone(), Some(signature)).unwrap()
            };

            let encoded = extrinsic.encode();

            let len = encoded.len().try_into().unwrap();

            (call, len)
        };

        switch_block();
        Timestamp::set(RuntimeOrigin::none(), 1000).unwrap();
        switch_block();

        let config = <Runtime as pallet_evm::Config>::config();

        // Simulate the state of a chain upgrading from the previous runtime: the pallet storage
        // is absent.
        pallet_humanode_fee_params::NativeFeeMultiplier::<Runtime>::kill();
        pallet_humanode_fee_params::EvmFeeMultiplier::<Runtime>::kill();
        StorageVersion::new(0).put::<HumanodeFeeParams>();

        // Run the migration as configured in the runtime.
        type Migration = pallet_humanode_fee_params::migrations::v1::EnactFeeMultipliers<
            Runtime,
            NativeFeeMultiplierBeforeFeeParams,
            EvmFeeMultiplierBeforeFeeParams,
        >;
        Migration::on_runtime_upgrade();
        assert_eq!(HumanodeFeeParams::on_chain_storage_version(), 1);

        // The native transfer costs what it did before: 10 HMND.
        let expected_fee = 10 * BASELINE_TRANSFER_FEE;
        assert_fee(call, len, expected_fee, expected_fee / 200);

        // The EVM transfer costs what it did before, so pay the gas price the runtime charges.
        let max_fee_per_gas = <Runtime as pallet_evm::Config>::FeeCalculator::min_gas_price().0;

        // Prepare a sample call to transfer 1 HMND.
        let raw_value = ONE_BALANCE_UNIT;

        let before = EvmBalances::total_balance(&EVM_TEST_ACCOUNT);

        let from = EVM_TEST_ACCOUNT;
        let to = H160(hex_literal::hex!(
            "0000000000000000000000000000000000000000"
        ));
        let data = Default::default();
        let value = raw_value.into();
        let gas_limit = 21000;
        let max_fee_per_gas = Some(max_fee_per_gas);
        let max_priority_fee_per_gas = None;
        let nonce = None;
        let access_list = Default::default();
        let is_transactional = true;
        let validate = true;

        let call_info =
            <<Runtime as pallet_evm::Config>::Runner as pallet_evm::Runner<Runtime>>::call(
                from,
                to,
                data,
                value,
                gas_limit,
                max_fee_per_gas,
                max_priority_fee_per_gas,
                nonce,
                access_list,
                is_transactional,
                validate,
                None,
                None,
                config,
            )
            .unwrap();
        assert_eq!(
            call_info,
            fp_evm::CallInfo {
                exit_reason: fp_evm::ExitReason::Succeed(fp_evm::ExitSucceed::Stopped),
                value: vec![],
                used_gas: fp_evm::UsedGas {
                    standard: 21000.into(),
                    effective: 21000.into(),
                },
                weight_info: Default::default(),
                logs: vec![]
            }
        );

        // The expected fee: what the EVM transfer cost before, 15 HMND.
        let expected_fee = 15 * BASELINE_TRANSFER_FEE;

        // The tolerance within which the actual fee is allowed to be around the expected fee.
        let epsilon = expected_fee / 10;

        let after = EvmBalances::total_balance(&EVM_TEST_ACCOUNT);

        let effective_fee = before - after - raw_value;

        assert_within(effective_fee, expected_fee, epsilon);
    })
}
