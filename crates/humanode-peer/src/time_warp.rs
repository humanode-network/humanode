//! Time warp mode logic.
//!
//! ## The issue's root cause.
//!
//! One invariant of BABE is that you have to produce at least one block every `epoch_duration` slots.
//! In case the network doesn't do it we get the following error during producing the block for
//! next epoch: "Import failed: Unexpected epoch change".
//!
//! ## Instruction to recover the network.
//!
//! 1. Extract the time of the last block that was finalized before the chain bricked (`FORK_TIMESTAMP`).
//!
//! 2. Revert the peer's data blocks to the latest finalized block by running `./humanode-peer revert`.
//!
//! 3. Define the time in the future when the warp is going to be started.
//! In other words, it's `REVIVE_TIMESTAMP` (by default, timestamp of exact the peer binary run).
//!
//! 4. Define `WARP_FACTOR` that is going to be adopted to do time warp.
//!
//! 5. Run the peer in time warp mode by passing `--time-warp-fork-timestamp`, `--time-warp-revive-timestamp`,
//! `--time-warp-factor`.
//!
//! 6. When the correct timestamp has been reached switch the peer to usual running mode.

use sp_timestamp::Timestamp;

/// Reasonable default warp factor for 6s block time production.
pub const DEFAULT_WARP_FACTOR: u64 = 12;

/// Time warp mode to simulate time acceleration.
#[derive(Debug, Clone)]
pub struct TimeWarp {
    /// The time in the future when the warp is going to be started.
    pub revive_timestamp: Timestamp,
    /// The time of the last block that was finalized before the chain bricked.
    pub fork_timestamp: Timestamp,
    /// Warp factor that is going to be adopted.
    pub warp_factor: u64,
}

impl TimeWarp {
    /// Apply time warp.
    pub fn apply_time_warp(&self, timestamp: Timestamp) -> sp_timestamp::InherentDataProvider {
        let time_since_revival = timestamp.saturating_sub(self.revive_timestamp.into());
        // u64 is big enough for this overflow to be practically impossible.
        let warped_timestamp = Timestamp::new(
            self.warp_factor
                .saturating_mul(time_since_revival)
                .saturating_add(*self.fork_timestamp),
        );

        let timestamp = if warped_timestamp < timestamp {
            tracing::debug!(target: "time-warp", message = format!("timestamp warped: {:?} to {:?} ({:?} since revival)",
                timestamp.as_millis(),
                warped_timestamp.as_millis(),
                time_since_revival)
            );

            warped_timestamp
        } else {
            tracing::debug!(target: "time-warp", message = format!("real timestamp has been reached: {:?}",
                timestamp.as_millis())
            );

            timestamp
        };

        sp_timestamp::InherentDataProvider::new(timestamp)
    }
}

/// Get current timestamp.
pub fn current_timestamp() -> Timestamp {
    sp_timestamp::InherentDataProvider::from_system_time().timestamp()
}

#[cfg(test)]
mod tests {
    // Allow simple integer arithmetic in tests.
    #![allow(clippy::arithmetic_side_effects)]

    use super::*;

    /// The time the chain stopped at.
    const FORK_TIMESTAMP: u64 = 1_000_000;

    /// The time the warp starts at: an hour after the chain stopped.
    const REVIVE_TIMESTAMP: u64 = FORK_TIMESTAMP + 3_600_000;

    fn time_warp() -> TimeWarp {
        TimeWarp {
            revive_timestamp: Timestamp::new(REVIVE_TIMESTAMP),
            fork_timestamp: Timestamp::new(FORK_TIMESTAMP),
            warp_factor: DEFAULT_WARP_FACTOR,
        }
    }

    fn apply(real_timestamp: u64) -> u64 {
        time_warp()
            .apply_time_warp(Timestamp::new(real_timestamp))
            .timestamp()
            .as_millis()
    }

    /// This test verifies that the warped time starts at the fork timestamp.
    #[test]
    fn starts_at_fork_timestamp() {
        assert_eq!(apply(REVIVE_TIMESTAMP), FORK_TIMESTAMP);
    }

    /// This test verifies that the warped time does not go before the fork timestamp when
    /// the revive timestamp is not reached yet.
    #[test]
    fn stays_at_fork_timestamp_before_revival() {
        assert_eq!(apply(REVIVE_TIMESTAMP - 1_000), FORK_TIMESTAMP);
    }

    /// This test verifies that the warped time advances by the warp factor for each unit
    /// of the real time since the revival.
    #[test]
    fn advances_by_warp_factor() {
        assert_eq!(
            apply(REVIVE_TIMESTAMP + 6_000),
            FORK_TIMESTAMP + 6_000 * DEFAULT_WARP_FACTOR
        );
        assert_eq!(
            apply(REVIVE_TIMESTAMP + 12_000),
            FORK_TIMESTAMP + 12_000 * DEFAULT_WARP_FACTOR
        );
    }

    /// This test verifies that the slots, as they are derived from the warped time for the block
    /// production, start at the slot of the fork timestamp and advance by the warp factor for
    /// each slot duration of the real time.
    #[test]
    fn slots_advance_by_warp_factor() {
        /// The slot duration of the chain.
        const SLOT_DURATION: u64 = humanode_runtime::constants::babe::SLOT_DURATION;

        let slot = |real_timestamp: u64| -> u64 {
            let timestamp = time_warp().apply_time_warp(Timestamp::new(real_timestamp));
            let slot =
                sp_consensus_babe::inherents::InherentDataProvider::from_timestamp_and_slot_duration(
                    *timestamp,
                    sp_consensus_babe::SlotDuration::from_millis(SLOT_DURATION),
                )
                .slot();
            *slot
        };

        let fork_slot = FORK_TIMESTAMP / SLOT_DURATION;

        assert_eq!(slot(REVIVE_TIMESTAMP), fork_slot);
        assert_eq!(
            slot(REVIVE_TIMESTAMP + SLOT_DURATION),
            fork_slot + DEFAULT_WARP_FACTOR
        );
        assert_eq!(
            slot(REVIVE_TIMESTAMP + 2 * SLOT_DURATION),
            fork_slot + 2 * DEFAULT_WARP_FACTOR
        );
    }

    /// This test verifies that the real time is used once the warped time reaches it.
    #[test]
    fn switches_to_real_time_when_caught_up() {
        // The warped time gains `DEFAULT_WARP_FACTOR - 1` units on the real time for each unit of
        // the real time, so it takes this long to make up for the time between the fork and
        // the revival.
        let time_to_catch_up =
            (REVIVE_TIMESTAMP - FORK_TIMESTAMP).div_ceil(DEFAULT_WARP_FACTOR - 1);

        let just_before = REVIVE_TIMESTAMP + time_to_catch_up - 1_000;
        assert!(apply(just_before) < just_before);

        let just_after = REVIVE_TIMESTAMP + time_to_catch_up + 1_000;
        assert_eq!(apply(just_after), just_after);
    }

    /// This test verifies that the warp does not overflow with the extreme values.
    #[test]
    fn does_not_overflow() {
        let time_warp = TimeWarp {
            revive_timestamp: Timestamp::new(0),
            fork_timestamp: Timestamp::new(u64::MAX),
            warp_factor: u64::MAX,
        };

        let timestamp = time_warp
            .apply_time_warp(Timestamp::new(u64::MAX))
            .timestamp()
            .as_millis();

        assert_eq!(timestamp, u64::MAX);
    }
}
