pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;
pub mod utils;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("36sh6fAjsERSSdx89yv44M9CcLAPsHJoM3sYunNqBMAL");

#[program]
pub mod nft_staking {
    use super::*;
    pub fn create_collection(
        ctx: Context<CreateCollection>,
        name: String,
        uri: String,
    ) -> Result<()> {
        instructions::create_collection::create_collection_handler(ctx, name, uri)
    }
    pub fn initialize_config(
        ctx: Context<InitializeConfig>,
        points_per_day: u64,
        freeze_period_days: u16,
        burn_bonus: u64,
    ) -> Result<()> {
        instructions::initialize_config::initialize_config_handler(
            ctx,
            points_per_day,
            freeze_period_days,
            burn_bonus,
        )
    }
    pub fn mint_nft(ctx: Context<MintNft>, name: String, uri: String) -> Result<()> {
        instructions::mint_nft::mint_nft_handler(ctx, name, uri)
    }

    pub fn stake(ctx: Context<Stake>) -> Result<()> {
        instructions::stake::stake_handler(ctx)
    }
    pub fn claim_rewards(ctx: Context<ClaimRewards>) -> Result<()> {
        instructions::claim_rewards::claim_rewards_handler(ctx)
    }
    pub fn unstake(ctx: Context<Unstake>) -> Result<()> {
        instructions::unstake::unstake_handler(ctx)
    }
    pub fn burn_staked_nft(ctx: Context<BurnStakedNft>) -> Result<()> {
        instructions::burn_staked_nft::burn_staked_nft_handler(ctx)
    }
}
