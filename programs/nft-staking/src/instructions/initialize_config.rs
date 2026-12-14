use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenInterface};
use mpl_core::accounts::BaseCollectionV1;

use crate::{
    constants::{AUTHORITY_SEED, CONFIG_SEED, REWARDS_SEED, REWARD_DECIMALS},
    error::StakingError,
    state::Config,
};

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    /// Must co-sign, so nobody else can claim the config for this collection
    #[account(
        signer,
        constraint = collection.update_authority == update_authority.key()
            @ StakingError::WrongCollection,
    )]
    pub collection: Box<Account<'info, BaseCollectionV1>>,

    /// CHECK: PDA verified by seeds. Holds no data and only signs CPIs.
    #[account(
        seeds = [AUTHORITY_SEED, collection.key().as_ref()],
        bump,
    )]
    pub update_authority: UncheckedAccount<'info>,

    #[account(
        init,
        payer = admin,
        space = 8 + Config::INIT_SPACE,
        seeds = [CONFIG_SEED, collection.key().as_ref()],
        bump,
    )]
    pub config: Account<'info, Config>,

    #[account(
        init,
        payer = admin,
        seeds = [REWARDS_SEED, config.key().as_ref()],
        bump,
        mint::decimals = REWARD_DECIMALS,
        mint::authority = config,
        mint::token_program = token_program,
    )]
    pub rewards_mint: Box<InterfaceAccount<'info, Mint>>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn initialize_config_handler(
    ctx: Context<InitializeConfig>,
    points_per_day: u64,
    freeze_period_days: u16,
    burn_bonus: u64,
) -> Result<()> {
    require!(points_per_day > 0, StakingError::InvalidConfig);

    ctx.accounts.config.set_inner(Config {
        admin: ctx.accounts.admin.key(),
        collection: ctx.accounts.collection.key(),
        points_per_day,
        freeze_period_days,
        burn_bonus,
        bump: ctx.bumps.config,
        rewards_bump: ctx.bumps.rewards_mint,
        authority_bump: ctx.bumps.update_authority,
    });

    Ok(())
}