use anchor_lang::prelude::*;
use mpl_core::{
    accounts::{BaseAssetV1, BaseCollectionV1},
    fetch_plugin,
    instructions::{AddPluginV1CpiBuilder, UpdatePluginV1CpiBuilder},
    types::{
        Attribute, Attributes, BurnDelegate, FreezeDelegate, Plugin, PluginAuthority,
        PluginType, UpdateAuthority,
    },
};

use crate::{
    constants::{AUTHORITY_SEED, CONFIG_SEED, LAST_CLAIMED_KEY, STAKED_AT_KEY, STAKED_KEY},
    error::StakingError,
    state::Config,
    utils::update_total_staked,
};

#[derive(Accounts)]
pub struct Stake<'info> {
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

    #[account(
        seeds = [CONFIG_SEED, collection.key().as_ref()],
        bump = config.bump,
    )]
    pub config: Account<'info, Config>,

    /// CHECK: PDA verified by seeds, only signs CPIs
    #[account(
        seeds = [AUTHORITY_SEED, collection.key().as_ref()],
        bump = config.authority_bump,
    )]
    pub update_authority: UncheckedAccount<'info>,

    /// CHECK: address is pinned to Metaplex Core
    #[account(address = mpl_core::ID)]
    pub core_program: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn stake_handler(ctx: Context<Stake>) -> Result<()> {
    let core = ctx.accounts.core_program.to_account_info();
    let asset = ctx.accounts.asset.to_account_info();
    let collection = ctx.accounts.collection.to_account_info();
    let owner = ctx.accounts.owner.to_account_info();
    let authority = ctx.accounts.update_authority.to_account_info();
    let system = ctx.accounts.system_program.to_account_info();

    let collection_key = ctx.accounts.collection.key();
    let signer_seeds: &[&[u8]] = &[
        AUTHORITY_SEED,
        collection_key.as_ref(),
        &[ctx.accounts.config.authority_bump],
    ];

    // Read existing attributes so unrelated ones are preserved
    let existing = fetch_plugin::<BaseAssetV1, Attributes>(&asset, PluginType::Attributes)
        .ok()
        .map(|(_, attributes, _)| attributes.attribute_list);
    let has_attributes = existing.is_some();
    let mut list = existing.unwrap_or_default();

    require!(
        !list.iter().any(|a| a.key == STAKED_KEY && a.value == "true"),
        StakingError::AlreadyStaked
    );

    let now = Clock::get()?.unix_timestamp.to_string();
    list.retain(|a| {
        a.key != STAKED_KEY && a.key != STAKED_AT_KEY && a.key != LAST_CLAIMED_KEY
    });
    for (key, value) in [
        (STAKED_KEY, "true".to_string()),
        (STAKED_AT_KEY, now.clone()),
        (LAST_CLAIMED_KEY, now),
    ] {
        list.push(Attribute {
            key: key.to_string(),
            value,
        });
    }

    let plugin = Plugin::Attributes(Attributes { attribute_list: list });

    if has_attributes {
        UpdatePluginV1CpiBuilder::new(&core)
            .asset(&asset)
            .collection(Some(&collection))
            .payer(&owner)
            .authority(Some(&authority))
            .system_program(&system)
            .plugin(plugin)
            .invoke_signed(&[signer_seeds])?;
    } else {
        AddPluginV1CpiBuilder::new(&core)
            .asset(&asset)
            .collection(Some(&collection))
            .payer(&owner)
            .authority(Some(&authority))
            .system_program(&system)
            .plugin(plugin)
            .init_authority(PluginAuthority::UpdateAuthority)
            .invoke_signed(&[signer_seeds])?;
    }

    // Owner-managed plugins: the owner signs, the PDA becomes the delegate
    for plugin in [
        Plugin::BurnDelegate(BurnDelegate {}),
        Plugin::FreezeDelegate(FreezeDelegate { frozen: true }),
    ] {
        AddPluginV1CpiBuilder::new(&core)
            .asset(&asset)
            .collection(Some(&collection))
            .payer(&owner)
            .authority(Some(&owner))
            .system_program(&system)
            .plugin(plugin)
            .init_authority(PluginAuthority::Address {
                address: ctx.accounts.update_authority.key(),
            })
            .invoke()?;
    }

    update_total_staked(
        &core,
        &collection,
        &owner,
        &authority,
        &system,
        signer_seeds,
        true,
    )
}