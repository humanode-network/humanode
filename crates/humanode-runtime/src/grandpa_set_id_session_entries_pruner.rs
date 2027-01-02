//! The migration that removes the GRANDPA set ID session entries that are past the limit.
//!
//! GRANDPA keeps the session for each of the last [`pallet_grandpa::Config::MaxSetIdSessionEntries`]
//! set IDs, to tell whether an equivocation report is for a recent enough set.
//! When a new set is enacted, it only removes the single entry that gets past the limit, so when
//! the limit is lowered, the entries between the old limit and the new one are left in the state
//! forever, and the reports for their sets are still accepted.
//!
//! The limit used to be the report longevity in blocks, where it is a number of sessions; this
//! migration removes the entries that the corrected limit would not have kept.

use core::marker::PhantomData;

#[cfg(feature = "try-runtime")]
use frame_support::{ensure, sp_runtime::TryRuntimeError};
use frame_support::{
    log::info,
    sp_std::vec::Vec,
    traits::{Get, OnRuntimeUpgrade},
    weights::Weight,
    Twox64Concat,
};
use pallet_grandpa::fg_primitives::SetId;
use sp_staking::SessionIndex;

/// The `SetIdSession` storage of the GRANDPA pallet, which the pallet does not expose.
#[frame_support::storage_alias]
pub(crate) type SetIdSession<T: pallet_grandpa::Config> =
    StorageMap<pallet_grandpa::Pallet<T>, Twox64Concat, SetId, SessionIndex>;

/// Removes the GRANDPA set ID session entries that are past the limit.
///
/// Does nothing when there are no such entries, so it is safe to run on every runtime upgrade.
pub struct GrandpaSetIdSessionEntriesPruner<T>(PhantomData<T>);

impl<T: pallet_grandpa::Config> GrandpaSetIdSessionEntriesPruner<T> {
    /// The set IDs of the entries that are past the limit.
    ///
    /// GRANDPA keeps the entries of the current set ID and of the ones before it, up to
    /// the limit in total.
    fn set_ids_past_limit() -> Vec<SetId> {
        let current_set_id = <pallet_grandpa::Pallet<T>>::current_set_id();
        let max_set_id_session_entries = T::MaxSetIdSessionEntries::get().max(1);

        <SetIdSession<T>>::iter_keys()
            .filter(|set_id| set_id.saturating_add(max_set_id_session_entries) <= current_set_id)
            .collect()
    }
}

impl<T: pallet_grandpa::Config> OnRuntimeUpgrade for GrandpaSetIdSessionEntriesPruner<T> {
    fn on_runtime_upgrade() -> Weight {
        let entries: u64 = <SetIdSession<T>>::iter_keys()
            .count()
            .try_into()
            .unwrap_or(u64::MAX);
        let set_ids_past_limit = Self::set_ids_past_limit();
        let removed: u64 = set_ids_past_limit.len().try_into().unwrap_or(u64::MAX);

        for set_id in set_ids_past_limit {
            <SetIdSession<T>>::remove(set_id);
        }

        info!("Removed {removed} of {entries} GRANDPA set ID session entries as past the limit");

        // The current set ID and each of the entries are read, and each removal is a write.
        T::DbWeight::get().reads_writes(entries.saturating_add(1), removed)
    }

    #[cfg(feature = "try-runtime")]
    fn pre_upgrade() -> Result<Vec<u8>, TryRuntimeError> {
        // Do nothing.
        Ok(Vec::new())
    }

    #[cfg(feature = "try-runtime")]
    fn post_upgrade(_state: Vec<u8>) -> Result<(), TryRuntimeError> {
        ensure!(
            Self::set_ids_past_limit().is_empty(),
            "there should be no GRANDPA set ID session entries past the limit"
        );
        Ok(())
    }
}
