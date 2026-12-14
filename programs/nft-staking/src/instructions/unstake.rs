use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};
use mpl_core::{
    accounts::{BaseAssetV1, BaseCollectionV1},
    instructions::{RemovePluginV1CpiBuilder, UpdatePluginV1CpiBuilder},
    types::{FreezeDelegate, Plugin, PluginType, UpdateAuthority},
};

use crate::{constants::*, error::StakingError, state::Config, utils::*};

#[derive(Accounts)]
pub struct Unstake<'info> {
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

pub fn unstake_handler(ctx: Context<Unstake>) -> Result<()> {
    let a = &ctx.accounts;
    let core = a.core_program.to_account_info();
    let asset = a.asset.to_account_info();
    let collection = a.collection.to_account_info();
    let owner = a.owner.to_account_info();
    let authority = a.update_authority.to_account_info();
    let system = a.system_program.to_account_info();

    let mut info = read_stake(&asset)?;
    let now = Clock::get()?.unix_timestamp;
    require!(
        full_days(info.staked_at, now)? >= a.config.freeze_period_days as u64,
        StakingError::FreezePeriodNotElapsed
    );
    let days = full_days(info.last_claimed_at, now)?;
    let amount = reward_amount(days, a.config.points_per_day, 0)?;

    let collection_key = a.collection.key();
    let authority_seeds: &[&[u8]] = &[
        AUTHORITY_SEED,
        collection_key.as_ref(),
        &[a.config.authority_bump],
    ];

    set_attribute(&mut info.list, STAKED_KEY, "false".to_string());
    set_attribute(&mut info.list, STAKED_AT_KEY, "0".to_string());
    set_attribute(&mut info.list, LAST_CLAIMED_KEY, "0".to_string());
    write_asset_attributes(
        &core, &asset, &collection, &owner, &authority, &system,
        authority_seeds, info.list,
    )?;

    // Thaw with the delegate PDA
    UpdatePluginV1CpiBuilder::new(&core)
        .asset(&asset)
        .collection(Some(&collection))
        .payer(&owner)
        .authority(Some(&authority))
        .system_program(&system)
        .plugin(Plugin::FreezeDelegate(FreezeDelegate { frozen: false }))
        .invoke_signed(&[authority_seeds])?;

    // Remove both delegates with the owner
    for plugin_type in [PluginType::FreezeDelegate, PluginType::BurnDelegate] {
        RemovePluginV1CpiBuilder::new(&core)
            .asset(&asset)
            .collection(Some(&collection))
            .payer(&owner)
            .authority(Some(&owner))
            .system_program(&system)
            .plugin_type(plugin_type)
            .invoke()?;
    }

    update_total_staked(
        &core, &collection, &owner, &authority, &system, authority_seeds, false,
    )?;

    if amount > 0 {
        mint_rewards(
            &a.token_program.to_account_info(),
            &a.rewards_mint.to_account_info(),
            &a.user_ata.to_account_info(),
            &a.config.to_account_info(),
            &[CONFIG_SEED, collection_key.as_ref(), &[a.config.bump]],
            amount,
        )?;
    }
    Ok(())
}