// Task 0: base staking
pub mod create_collection;
pub mod initialize_config;
pub mod mint_nft;
pub mod stake;
pub mod unstake;

// Task 1: core plugins
pub mod burn_staked_nft;
pub mod claim_rewards;

// Task 2: oracle
pub mod add_oracle_plugin;
pub mod crank_oracle;
pub mod fund_crank_vault;
pub mod initialize_oracle;
pub mod transfer_nft;

pub use add_oracle_plugin::*;
pub use burn_staked_nft::*;
pub use claim_rewards::*;
pub use crank_oracle::*;
pub use create_collection::*;
pub use fund_crank_vault::*;
pub use initialize_config::*;
pub use initialize_oracle::*;
pub use mint_nft::*;
pub use stake::*;
pub use transfer_nft::*;
pub use unstake::*;