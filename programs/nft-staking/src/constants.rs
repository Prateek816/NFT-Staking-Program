use anchor_lang::prelude::*;

#[constant]
pub const SEED: &str = "anchor";
pub const CONFIG_SEED: &[u8] = b"config";
pub const REWARDS_SEED: &[u8] = b"rewards";
pub const AUTHORITY_SEED: &[u8] = b"update_authority";
pub const REWARD_DECIMALS: u8 = 6;
pub const STAKED_KEY: &str = "staked";
pub const STAKED_AT_KEY: &str = "staked_at";
pub const LAST_CLAIMED_KEY: &str = "last_claimed_at";
pub const TOTAL_STAKED_KEY: &str = "total_staked";
pub const SECONDS_PER_DAY: i64 = 86_400;
