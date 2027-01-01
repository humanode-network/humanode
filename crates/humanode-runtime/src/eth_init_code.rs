//! EIP-3860 init code size check for Ethereum transactions.
//!
//! The EVM fails a contract creation whose init code is over the limit before it increments
//! the nonce of the sender, while the transaction is still charged for all of its gas limit.
//! The nonce stays the same, so the very same transaction is valid again, and anyone can submit
//! it over and over until the sender can not pay for it anymore.
//! EIP-3860 makes such a transaction invalid, so that it is never included in a block.

use pallet_ethereum::{Transaction, TransactionAction};

/// Checks whether the transaction is not a contract creation with the init code over the limit.
pub fn is_init_code_within_limit(
    transaction: &Transaction,
    max_init_code_size: Option<usize>,
) -> bool {
    let Some(max_init_code_size) = max_init_code_size else {
        return true;
    };

    let (action, input) = match transaction {
        Transaction::Legacy(t) => (&t.action, &t.input),
        Transaction::EIP2930(t) => (&t.action, &t.input),
        Transaction::EIP1559(t) => (&t.action, &t.input),
    };

    match action {
        TransactionAction::Create => input.len() <= max_init_code_size,
        TransactionAction::Call(_) => true,
    }
}
