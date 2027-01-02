//! Tests to verify that the GRANDPA set ID session entries past the limit are removed.

use frame_support::traits::OnRuntimeUpgrade;

use super::*;
use crate::grandpa_set_id_session_entries_pruner::{
    GrandpaSetIdSessionEntriesPruner, SetIdSession,
};

/// The `CurrentSetId` storage of the GRANDPA pallet, which the pallet does not expose.
#[frame_support::storage_alias]
type CurrentSetId = StorageValue<Grandpa, u64, frame_support::pallet_prelude::ValueQuery>;

/// This test verifies that the limit is an entry more than the report longevity in sessions, as
/// a report for a set needs the entry of the set before it as well.
#[test]
fn limit_is_entry_more_than_report_longevity_in_sessions() {
    let limit: u64 = <Runtime as pallet_grandpa::Config>::MaxSetIdSessionEntries::get();
    assert_eq!(limit, 4);
}

/// This test verifies that the entries past the limit are removed, and that the entries GRANDPA
/// keeps, which are the ones of the current set ID and of the three before it, stay.
#[test]
fn entries_past_limit_are_removed() {
    sp_io::TestExternalities::default().execute_with(|| {
        <CurrentSetId>::put(10);
        for set_id in 0..=10 {
            <SetIdSession<Runtime>>::insert(set_id, 100);
        }

        <GrandpaSetIdSessionEntriesPruner<Runtime>>::on_runtime_upgrade();

        let mut set_ids = <SetIdSession<Runtime>>::iter_keys().collect::<Vec<_>>();
        set_ids.sort_unstable();
        assert_eq!(set_ids, vec![7, 8, 9, 10]);
    })
}

/// This test verifies that nothing is removed when there are no entries past the limit, which is
/// the case when the migration runs again.
#[test]
fn entries_within_limit_stay() {
    sp_io::TestExternalities::default().execute_with(|| {
        <CurrentSetId>::put(10);
        for set_id in 7..=10 {
            <SetIdSession<Runtime>>::insert(set_id, 100);
        }

        <GrandpaSetIdSessionEntriesPruner<Runtime>>::on_runtime_upgrade();

        let mut set_ids = <SetIdSession<Runtime>>::iter_keys().collect::<Vec<_>>();
        set_ids.sort_unstable();
        assert_eq!(set_ids, vec![7, 8, 9, 10]);
    })
}

/// This test verifies that nothing is removed when the current set ID is below the limit.
#[test]
fn entries_of_first_sets_stay() {
    sp_io::TestExternalities::default().execute_with(|| {
        <CurrentSetId>::put(1);
        for set_id in 0..=1 {
            <SetIdSession<Runtime>>::insert(set_id, 100);
        }

        <GrandpaSetIdSessionEntriesPruner<Runtime>>::on_runtime_upgrade();

        let mut set_ids = <SetIdSession<Runtime>>::iter_keys().collect::<Vec<_>>();
        set_ids.sort_unstable();
        assert_eq!(set_ids, vec![0, 1]);
    })
}
