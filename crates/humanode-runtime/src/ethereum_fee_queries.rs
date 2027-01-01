//! The fee queries for the Ethereum transactions.
//!
//! The Ethereum transactions do not pay their fees through the transaction payment: they are
//! charged by gas at the EVM gas price.
//! The transaction payment prices any call by its weight, which for an Ethereum transaction gives
//! an amount that is not what the transaction is charged, so the fee queries are answered with
//! the gas-based fee for them.
//!
//! The fee is computed from the gas limit the transaction declares and the current gas price
//! only: the transaction is never executed, and nothing is looked up for its sender or target.
//! The fee queries stay as cheap for the Ethereum transactions as they are for the rest of
//! the calls, whatever the transaction is.
//! This makes the fee the most the transaction can be charged at the current gas price: it is
//! exact for a transaction that uses all of its gas limit, like a simple transfer.

use frame_support::sp_runtime::traits::UniqueSaturatedInto;
use pallet_evm::FeeCalculator;
use pallet_transaction_payment::{FeeDetails, InclusionFee, RuntimeDispatchInfo};

use crate::{Balance, EthereumTransaction, Runtime, RuntimeCall};

/// The gas-based fee of the call if it is an Ethereum transaction, and [`None`] otherwise.
pub fn fee(call: &RuntimeCall) -> Option<Balance> {
    let RuntimeCall::Ethereum(pallet_ethereum::Call::transact { transaction }) = call else {
        return None;
    };

    let gas_limit = match transaction {
        EthereumTransaction::Legacy(transaction) => transaction.gas_limit,
        EthereumTransaction::EIP2930(transaction) => transaction.gas_limit,
        EthereumTransaction::EIP1559(transaction) => transaction.gas_limit,
    };

    let (gas_price, _weight) = <Runtime as pallet_evm::Config>::FeeCalculator::min_gas_price();

    Some(gas_limit.saturating_mul(gas_price).unique_saturated_into())
}

/// The dispatch info with the given gas-based fee in place of the weight-based one.
pub fn dispatch_info(
    dispatch_info: RuntimeDispatchInfo<Balance>,
    fee: Balance,
) -> RuntimeDispatchInfo<Balance> {
    RuntimeDispatchInfo {
        partial_fee: fee,
        ..dispatch_info
    }
}

/// The fee details of the given gas-based fee.
///
/// The fee is not split into the base, length and weight parts by the EVM, so it is reported as
/// a whole in place of the weight part.
pub fn fee_details(fee: Balance) -> FeeDetails<Balance> {
    FeeDetails {
        inclusion_fee: Some(InclusionFee {
            base_fee: 0,
            len_fee: 0,
            adjusted_weight_fee: fee,
        }),
        tip: 0,
    }
}
