
use anchor_lang::prelude::*;
use anchor_lang::solana_program::pubkey;
use mpl_core::{
    instructions::CreateCollectionV2CpiBuilder,
    types::{
        Attribute,
        Attributes,
        Plugin,
        PluginAuthority,
        PluginAuthorityPair,
    },
};

// Metaplex Core program ID
pub const CORE_PROGRAM_ID: Pubkey =
    pubkey!("36sh6fAjsERSSdx89yv44M9CcLAPsHJoM3sYunNqBMAL");

#[derive(Accounts)]
pub struct CreateCollection<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(mut)]
    pub collection: Signer<'info>,

    #[account(
        seeds = [
            b"update_authority",
            collection.key().as_ref(),
        ],
        bump,
    )]
    pub update_authority: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,

    /// CHECK: Address constraint validates the Metaplex Core program
    #[account(address = CORE_PROGRAM_ID)]
    pub core_program: UncheckedAccount<'info>,
}

impl<'info> CreateCollection<'info> {
    
pub fn create_collection(
    ctx: Context<CreateCollection>,
    name: String,
    uri: String,
) -> Result<()> {

    // 1. Create the Attributes plugin
    let attribute_list = vec![
        Attribute {
            key: "total_staked".to_string(),
            value: "0".to_string(),
        },
    ];

    // 2. Assign the plugin to the collection
    let plugins = vec![
        PluginAuthorityPair {
            plugin: Plugin::Attributes(
                Attributes { attribute_list }
            ),
            authority: Some(PluginAuthority::UpdateAuthority),
        },
    ];

    // 3. Create the collection using Metaplex Core CPI
    CreateCollectionV2CpiBuilder::new(
        &ctx.accounts.core_program.to_account_info()
    )
    .collection(&ctx.accounts.collection.to_account_info())
    .update_authority(Some(
        &ctx.accounts.update_authority.to_account_info()
    ))
    .payer(&ctx.accounts.admin.to_account_info())
    .system_program(&ctx.accounts.system_program.to_account_info())
    .name(name)
    .uri(uri)
    .plugins(plugins)
    .invoke()?;

    Ok(())
}

}