//! Signed extension implementation for token claims.

use core::marker::PhantomData;

use frame_support::{
    dispatch::{DispatchInfo, Dispatchable},
    pallet_prelude::*,
    sp_runtime,
    traits::IsSubType,
    unsigned::TransactionValidity,
};
use primitives_ethereum::{EcdsaSignature, EthereumAddress};
use sp_runtime::traits::{DispatchInfoOf, SignedExtension};

use super::*;

impl<T: Config> Pallet<T> {
    /// Validate that the `claim` is correct and should be allowed for inclusion.
    ///
    /// Implement the flood protection logic.
    fn validate_claim_call(
        who: &T::AccountId,
        ethereum_address: &EthereumAddress,
        ethereum_signature: &EcdsaSignature,
    ) -> TransactionValidity {
        // The call is free, and a claim that fails stays in place, so a call that is bound to
        // fail could be included over and over at no cost.
        // The claim is made here and its changes are rolled back, so that the call is only let
        // through when it is going to succeed.
        let result = frame_support::storage::with_transaction(|| {
            frame_support::storage::TransactionOutcome::Rollback(Ok::<_, DispatchError>(
                Self::do_claim(who.clone(), *ethereum_address, *ethereum_signature),
            ))
        });

        match result {
            // All good, letting through.
            Ok(Ok(())) => Ok(ValidTransaction::default()),
            Ok(Err(DoClaimError::InvalidSignature)) => InvalidTransaction::BadProof.into(),
            // There is no claim, the claim can not be processed, or it can not be made in
            // a transaction to roll back.
            Ok(Err(
                DoClaimError::NoClaim
                | DoClaimError::Withdraw(_)
                | DoClaimError::Vesting(_)
                | DoClaimError::StorageLayer(_),
            ))
            | Err(_) => InvalidTransaction::Call.into(),
        }
    }
}

/// Check the `claim` call for validity.
///
/// The call is free, so this check is required to ensure it will be properly verified to
/// prevent chain flooding.
#[derive(Clone, Eq, PartialEq, codec::Encode, codec::Decode, scale_info::TypeInfo)]
#[scale_info(skip_type_params(T))]
pub struct CheckTokenClaim<T: Config + Send + Sync>(PhantomData<T>);

impl<T: Config + Send + Sync> SignedExtension for CheckTokenClaim<T>
where
    T::RuntimeCall: Dispatchable<Info = DispatchInfo>,
    <T as frame_system::Config>::RuntimeCall: IsSubType<Call<T>>,
{
    const IDENTIFIER: &'static str = "CheckTokenClaim";
    type AccountId = T::AccountId;
    type Call = T::RuntimeCall;
    type AdditionalSigned = ();
    type Pre = ();

    fn additional_signed(
        &self,
    ) -> Result<Self::AdditionalSigned, frame_support::unsigned::TransactionValidityError> {
        Ok(())
    }

    fn pre_dispatch(
        self,
        who: &Self::AccountId,
        call: &Self::Call,
        info: &DispatchInfoOf<Self::Call>,
        len: usize,
    ) -> Result<Self::Pre, frame_support::unsigned::TransactionValidityError> {
        self.validate(who, call, info, len).map(|_| ())
    }

    fn validate(
        &self,
        who: &Self::AccountId,
        call: &Self::Call,
        _info: &DispatchInfoOf<Self::Call>,
        _len: usize,
    ) -> TransactionValidity {
        match call.is_sub_type() {
            // Allow `claim` call.
            Some(Call::claim {
                ethereum_address,
                ethereum_signature,
            }) => Pallet::<T>::validate_claim_call(who, ethereum_address, ethereum_signature),
            _ => Ok(Default::default()),
        }
    }

    fn validate_unsigned(
        call: &Self::Call,
        _info: &DispatchInfoOf<Self::Call>,
        _len: usize,
    ) -> TransactionValidity {
        match call.is_sub_type() {
            // Disallow `claim` call - can't be used as an unsigned tx.
            Some(Call::claim { .. }) => InvalidTransaction::Call.into(),
            _ => Ok(Default::default()),
        }
    }
}

impl<T: Config + Send + Sync> core::fmt::Debug for CheckTokenClaim<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "CheckTokenClaim")
    }
}

impl<T: Config + Send + Sync> CheckTokenClaim<T> {
    /// Create a new [`CheckTokenClaim`] instance.
    #[allow(clippy::new_without_default)] // following the pattern
    pub fn new() -> Self {
        Self(PhantomData)
    }
}
