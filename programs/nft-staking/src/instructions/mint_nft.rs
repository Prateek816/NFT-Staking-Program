use anchor_lang::prelude::*;
use mpl_core::{accounts::BaseCollectionV1, instructions::CreateV2CpiBuilder};

use crate::{
    constants::{AUTHORITY_SEED, CONFIG_SEED},
    error::StakingError,
    state::Config,
};

#[derive(Accounts)]
pub struct MintNft<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    /// CHECK: any wallet may receive the NFT
    pub owner: UncheckedAccount<'info>,

    #[account(mut)]
    pub asset: Signer<'info>,

    #[account(mut, address = config.collection @ StakingError::WrongCollection)]
    pub collection: Box<Account<'info, BaseCollectionV1>>,

    #[account(
        seeds = [CONFIG_SEED, collection.key().as_ref()],
        bump = config.bump,
        has_one = admin @ StakingError::Unauthorized,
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

pub fn mint_nft_handler(ctx: Context<MintNft>, name: String, uri: String) -> Result<()> {
    let collection_key = ctx.accounts.collection.key();
    let signer_seeds: &[&[u8]] = &[
        AUTHORITY_SEED,
        collection_key.as_ref(),
        &[ctx.accounts.config.authority_bump],
    ];

    CreateV2CpiBuilder::new(&ctx.accounts.core_program.to_account_info())
        .asset(&ctx.accounts.asset.to_account_info())
        .collection(Some(&ctx.accounts.collection.to_account_info()))
        .authority(Some(&ctx.accounts.update_authority.to_account_info()))
        .payer(&ctx.accounts.admin.to_account_info())
        .owner(Some(&ctx.accounts.owner.to_account_info()))
        .system_program(&ctx.accounts.system_program.to_account_info())
        .name(name)
        .uri(uri)
        .invoke_signed(&[signer_seeds])?;

    Ok(())
}