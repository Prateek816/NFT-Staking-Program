use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};
use mpl_core::{
    accounts::{BaseAssetV1, BaseCollectionV1},
    types::UpdateAuthority,
};

use crate::{
    constants::*,
    error::StakingError,
    state::Config,
    utils::*,
};

#[derive(Accounts)]
pub struct ClaimRewards<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        constraint = asset.owner == owner.key() @ StakingError::NotOwner,
        constraint = asset.update_authority == UpdateAuthority::Collection(collection.key())
            @ StakingError::WrongCollection,
    )]
    pub asset: Box<Account<'info, BaseAssetV1>>,

    #[account(mut, address = config.collection @ StakingError::WrongCollection)]
    pub collection: Box<Account<'info, BaseCollectionV1>>,

    #[account(seeds = [CONFIG_SEED, collection.key().as_ref()], bump = config.bump)]
    pub config: Box<Account<'info, Config>>,

    /// CHECK: PDA verified by seeds, only signs CPIs
    #[account(
        seeds = [AUTHORITY_SEED, collection.key().as_ref()],
        bump = config.authority_bump,
    )]
    pub update_authority: UncheckedAccount<'info>,

    #[account(
        mut,
        seeds = [REWARDS_SEED, config.key().as_ref()],
        bump = config.rewards_bump,
    )]
    pub rewards_mint: Box<InterfaceAccount<'info, Mint>>,

    #[account(
        init_if_needed,
        payer = owner,
        associated_token::mint = rewards_mint,
        associated_token::authority = owner,
        associated_token::token_program = token_program,
    )]
    pub user_ata: Box<InterfaceAccount<'info, TokenAccount>>,

    /// CHECK: address is pinned to Metaplex Core
    #[account(address = mpl_core::ID)]
    pub core_program: UncheckedAccount<'info>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn claim_rewards_handler(ctx: Context<ClaimRewards>) -> Result<()> {
    let a = &ctx.accounts;
    let mut info = read_stake(&a.asset.to_account_info())?;

    let days = full_days(info.last_claimed_at, Clock::get()?.unix_timestamp)?;
    require!(days > 0, StakingError::NothingToClaim);
    let amount = reward_amount(days, a.config.points_per_day, 0)?;

    // Advance by whole days only, so partial days are kept
    let claimed_until = info.last_claimed_at + days as i64 * SECONDS_PER_DAY;
    set_attribute(&mut info.list, LAST_CLAIMED_KEY, claimed_until.to_string());

    let collection_key = a.collection.key();
    let authority_seeds: &[&[u8]] = &[
        AUTHORITY_SEED,
        collection_key.as_ref(),
        &[a.config.authority_bump],
    ];
    write_asset_attributes(
        &a.core_program.to_account_info(),
        &a.asset.to_account_info(),
        &a.collection.to_account_info(),
        &a.owner.to_account_info(),
        &a.update_authority.to_account_info(),
        &a.system_program.to_account_info(),
        authority_seeds,
        info.list,
    )?;

    mint_rewards(
        &a.token_program.to_account_info(),
        &a.rewards_mint.to_account_info(),
        &a.user_ata.to_account_info(),
        &a.config.to_account_info(),
        &[CONFIG_SEED, collection_key.as_ref(), &[a.config.bump]],
        amount,
    )
}