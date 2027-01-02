//! A set of constant values used in humanode runtime.

// We allow math related clippy lints as all constants here have been checked manually.
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::arithmetic_side_effects
)]

/// Block related time.
pub mod block_time {
    use crate::BlockNumber;

    // NOTE: Currently it is not possible to change the slot duration after the chain has started.
    //       Attempting to do so will brick block production.
    pub const MILLISECS_PER_BLOCK: u64 = 6000;
    pub const SECS_PER_BLOCK: u64 = MILLISECS_PER_BLOCK / 1000;

    // These time units are defined in number of blocks.
    pub const MINUTES: BlockNumber = 60 / (SECS_PER_BLOCK as BlockNumber);
    pub const HOURS: BlockNumber = MINUTES * 60;
}

/// Timestamp related time.
pub mod timestamp {
    use crate::UnixMilliseconds;

    pub const TIMESTAMP_SECOND: UnixMilliseconds = 1000;
    pub const TIMESTAMP_MINUTE: UnixMilliseconds = 60 * TIMESTAMP_SECOND;
    pub const TIMESTAMP_HOUR: UnixMilliseconds = 60 * TIMESTAMP_MINUTE;
    pub const TIMESTAMP_DAY: UnixMilliseconds = 24 * TIMESTAMP_HOUR;
}

/// Bioath constants.
pub mod bioauth {
    use crate::UnixMilliseconds;

    pub const MAX_AUTHENTICATIONS: u32 = 3 * 1024;
    pub const MAX_NONCES: u32 = 10000 * MAX_AUTHENTICATIONS;
    pub const AUTHENTICATIONS_EXPIRE_AFTER: UnixMilliseconds = 7 * super::timestamp::TIMESTAMP_DAY;
}

/// Babe constants.
pub mod babe {
    use crate::BlockNumber;

    // 1 in 4 blocks (on average, not counting collisions) will be primary BABE blocks.
    pub const PRIMARY_PROBABILITY: (u64, u64) = (1, 4);
    /// The BABE epoch configuration at genesis.
    pub const BABE_GENESIS_EPOCH_CONFIG: sp_consensus_babe::BabeEpochConfiguration =
        sp_consensus_babe::BabeEpochConfiguration {
            c: PRIMARY_PROBABILITY,
            allowed_slots: sp_consensus_babe::AllowedSlots::PrimaryAndSecondaryVRFSlots,
        };
    pub const SLOT_DURATION: u64 = super::block_time::MILLISECS_PER_BLOCK;
    pub const EPOCH_DURATION_IN_BLOCKS: BlockNumber = 4 * super::block_time::HOURS;
    // NOTE: Currently it is not possible to change the epoch duration after the chain has started.
    //       Attempting to do so will brick block production.
    pub const EPOCH_DURATION_IN_SLOTS: u64 = {
        const SLOT_FILL_RATE: f64 =
            super::block_time::MILLISECS_PER_BLOCK as f64 / SLOT_DURATION as f64;

        (EPOCH_DURATION_IN_BLOCKS as f64 * SLOT_FILL_RATE) as u64
    };
    pub const MAX_AUTHORITIES: u32 = super::bioauth::MAX_AUTHENTICATIONS;
}

/// `ImOnline` constants.
pub mod im_online {
    // TODO(#311): set proper values
    pub const MAX_KEYS: u32 = 10 * 1024;
    pub const MAX_PEER_IN_HEARTBEATS: u32 = 3 * MAX_KEYS;
    pub const MAX_PEER_DATA_ENCODING_SIZE: u32 = 1_000;
}

/// Equivocation constants.
pub mod equivocation {
    /// For how many sessions an equivocation can be reported after it took place.
    pub const REPORT_LONGEVITY_IN_SESSIONS: u64 = 3;

    /// For how many blocks an equivocation can be reported after it took place.
    ///
    /// A session lasts for an epoch, so this is [`REPORT_LONGEVITY_IN_SESSIONS`] in blocks.
    pub const REPORT_LONGEVITY_IN_BLOCKS: u64 =
        REPORT_LONGEVITY_IN_SESSIONS * super::babe::EPOCH_DURATION_IN_BLOCKS as u64;
}

// Constants conditions.
static_assertions::const_assert!(im_online::MAX_KEYS >= bioauth::MAX_AUTHENTICATIONS);
static_assertions::const_assert!(
    im_online::MAX_PEER_IN_HEARTBEATS >= 3 * bioauth::MAX_AUTHENTICATIONS
);

/// Fees related constants.
pub mod fees {
    use crate::Balance;

    /// The multiplier to get the fee from weight.
    ///
    /// We compute the fee to weight multiplier based on the weight of the `balances.transfer` call,
    /// and try to fit the fee such that a single transfer call costs ~1 HMND.
    /// The transfer also pays for its length (see [`LENGTH_TO_FEE_BASELINE`]), and the ~1 HMND
    /// is the cost of the weight and the length together.
    pub const WEIGHT_TO_FEE_BASELINE: Balance = 2_822_000_000;

    /// The multiplier to get the fee from length.
    ///
    /// A byte of an extrinsic costs 0.001 HMND, so that filling a block up to its length limit
    /// costs about as much as filling it up to its weight limit.
    pub const LENGTH_TO_FEE_BASELINE: Balance = 1_000_000_000_000_000;
}

/// EVM fees related constants.
pub mod evm_fees {
    /// The max amount of gas per block.
    /// Set to the value that fits our fee requirements.
    /// Ref: <https://ethereum.org/en/developers/docs/gas/#block-size>
    pub const BLOCK_GAS_LIMIT: u64 = 60_000_000;

    /// The amount of fee per gas unit.
    /// Comes from the following rationale:
    /// - a simple transfer costs 21000 gas
    /// - we want the cost of this transfer to be around ~1 HMND
    /// - so we must charge about 10^18 / 21000 fee per a unit of gas
    /// The value below is a nice round number that fits the requirements outlined above.
    ///
    /// Note: this value is intentionally decoupled from the weight-based fee
    /// (see [`crate::constants::fees::WEIGHT_TO_FEE_BASELINE`]): pricing the gas-to-weight mapping
    /// of the same transfer through the weight-based fee would give a different amount, but Ethereum
    /// transactions pay their fees through the EVM gas accounting and not through the transaction
    /// payment, so we set the gas price to target the fee we actually want.
    pub const FEE_PER_GAS_BASELINE: u128 = 47_620_000_000_000;

    /// The max proof size ratio per block.
    /// Set to the zero as humanode is solo chain. Otherwise, additional used gas has
    /// been added to transactions cost.
    /// Ref: <https://github.com/paritytech/frontier/pull/1039>
    pub const GAS_LIMIT_POV_SIZE_RATIO: u64 = 0;
}

/// Ethereum related constants.
pub mod ethereum {
    /// The maximum length of the extra data in the executed event.
    ///
    /// Current value has been taken based on moonbeam runtime ethereum pallet configuration.
    pub const EXTRA_DATA_LENGTH: u32 = 30;
}
