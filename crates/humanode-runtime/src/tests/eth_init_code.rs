//! Tests to verify that Ethereum transactions that create a contract with the init code over
//! the limit are rejected.

use ethereum::{EIP1559Transaction, TransactionAction};
use fp_self_contained::SelfContainedCall;
use sp_runtime::transaction_validity::InvalidTransaction;

use super::*;
use crate::eth_init_code::is_init_code_within_limit;

/// The init code size limit of EIP-3860.
const MAX_INIT_CODE_SIZE: usize = 0xC000;

/// This test verifies that the runtime has the init code size limit of EIP-3860 in effect.
#[test]
fn runtime_has_init_code_size_limit() {
    assert_eq!(
        <Runtime as pallet_evm::Config>::config().max_initcode_size,
        Some(MAX_INIT_CODE_SIZE)
    );
}

/// This test verifies that a contract creation with the init code at the limit is within
/// the limit.
#[test]
fn creation_at_limit_is_within_limit() {
    let transaction = EthereumTransaction::EIP1559(EIP1559Transaction {
        chain_id: 5234,
        nonce: U256::zero(),
        max_priority_fee_per_gas: U256::from(1),
        max_fee_per_gas: U256::from(1),
        gas_limit: U256::from(10_000_000),
        action: TransactionAction::Create,
        value: U256::zero(),
        input: vec![0; MAX_INIT_CODE_SIZE],
        access_list: vec![],
        odd_y_parity: false,
        r: H256::from_low_u64_be(1),
        s: H256::from_low_u64_be(1),
    });

    assert!(is_init_code_within_limit(
        &transaction,
        Some(MAX_INIT_CODE_SIZE)
    ));
}

/// This test verifies that a contract creation with the init code a byte over the limit is not
/// within the limit.
#[test]
fn creation_over_limit_is_not_within_limit() {
    let transaction = EthereumTransaction::EIP1559(EIP1559Transaction {
        chain_id: 5234,
        nonce: U256::zero(),
        max_priority_fee_per_gas: U256::from(1),
        max_fee_per_gas: U256::from(1),
        gas_limit: U256::from(10_000_000),
        action: TransactionAction::Create,
        value: U256::zero(),
        input: vec![0; MAX_INIT_CODE_SIZE + 1],
        access_list: vec![],
        odd_y_parity: false,
        r: H256::from_low_u64_be(1),
        s: H256::from_low_u64_be(1),
    });

    assert!(!is_init_code_within_limit(
        &transaction,
        Some(MAX_INIT_CODE_SIZE)
    ));
}

/// This test verifies that a call with the input over the limit is within the limit, as
/// the limit only applies to the contract creations.
#[test]
fn call_over_limit_is_within_limit() {
    let transaction = EthereumTransaction::EIP1559(EIP1559Transaction {
        chain_id: 5234,
        nonce: U256::zero(),
        max_priority_fee_per_gas: U256::from(1),
        max_fee_per_gas: U256::from(1),
        gas_limit: U256::from(10_000_000),
        action: TransactionAction::Call(H160::repeat_byte(0x11)),
        value: U256::zero(),
        input: vec![0; MAX_INIT_CODE_SIZE + 1],
        access_list: vec![],
        odd_y_parity: false,
        r: H256::from_low_u64_be(1),
        s: H256::from_low_u64_be(1),
    });

    assert!(is_init_code_within_limit(
        &transaction,
        Some(MAX_INIT_CODE_SIZE)
    ));
}

/// This test verifies that a contract creation with the init code over the limit is within
/// the limit when there is no limit.
#[test]
fn creation_over_limit_is_within_limit_without_limit() {
    let transaction = EthereumTransaction::EIP1559(EIP1559Transaction {
        chain_id: 5234,
        nonce: U256::zero(),
        max_priority_fee_per_gas: U256::from(1),
        max_fee_per_gas: U256::from(1),
        gas_limit: U256::from(10_000_000),
        action: TransactionAction::Create,
        value: U256::zero(),
        input: vec![0; MAX_INIT_CODE_SIZE + 1],
        access_list: vec![],
        odd_y_parity: false,
        r: H256::from_low_u64_be(1),
        s: H256::from_low_u64_be(1),
    });

    assert!(is_init_code_within_limit(&transaction, None));
}

/// This test verifies that the runtime rejects an Ethereum transaction that creates a contract
/// with the init code over the limit when it checks the transaction.
#[test]
fn creation_over_limit_is_rejected() {
    sp_io::TestExternalities::default().execute_with(|| {
        let transaction = EthereumTransaction::EIP1559(EIP1559Transaction {
            chain_id: 5234,
            nonce: U256::zero(),
            max_priority_fee_per_gas: U256::from(1),
            max_fee_per_gas: U256::from(1),
            gas_limit: U256::from(10_000_000),
            action: TransactionAction::Create,
            value: U256::zero(),
            input: vec![0; MAX_INIT_CODE_SIZE + 1],
            access_list: vec![],
            odd_y_parity: false,
            r: H256::from_low_u64_be(1),
            s: H256::from_low_u64_be(1),
        });

        let call = RuntimeCall::Ethereum(pallet_ethereum::Call::transact { transaction });

        assert_eq!(
            call.check_self_contained(),
            Some(Err(TransactionValidityError::Invalid(
                InvalidTransaction::Custom(
                    fp_ethereum::TransactionValidationError::UnknownError as u8
                )
            )))
        );
    })
}
