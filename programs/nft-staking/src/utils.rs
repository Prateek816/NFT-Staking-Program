use anchor_lang::prelude::*;
use mpl_core::{
    accounts::BaseCollectionV1,
    fetch_plugin,
    instructions::{AddCollectionPluginV1CpiBuilder, UpdateCollectionPluginV1CpiBuilder},
    types::{Attribute, Attributes, Plugin, PluginType},
};

use crate::{constants::TOTAL_STAKED_KEY, error::StakingError};
use anchor_spl::token_interface::{mint_to, MintTo};
use mpl_core::{accounts::BaseAssetV1, instructions::UpdatePluginV1CpiBuilder};

use crate::constants::{
    LAST_CLAIMED_KEY, REWARD_DECIMALS, SECONDS_PER_DAY, STAKED_AT_KEY, STAKED_KEY,
};

pub struct StakeInfo {
    pub list: Vec<Attribute>,
    pub staked_at: i64,
    pub last_claimed_at: i64,
}

fn read_timestamp(list: &[Attribute], key: &str) -> Result<i64> {
    list.iter()
        .find(|a| a.key == key)
        .and_then(|a| a.value.parse::<i64>().ok())
        .ok_or(error!(StakingError::InvalidTimestamp))
}

/// Fails with NotStaked unless the asset is currently staked
pub fn read_stake(asset: &AccountInfo) -> Result<StakeInfo> {
    let (_, attributes, _) =
        fetch_plugin::<BaseAssetV1, Attributes>(asset, PluginType::Attributes)
            .map_err(|_| error!(StakingError::NotStaked))?;
    let list = attributes.attribute_list;

    require!(
        list.iter().any(|a| a.key == STAKED_KEY && a.value == "true"),
        StakingError::NotStaked
    );

    Ok(StakeInfo {
        staked_at: read_timestamp(&list, STAKED_AT_KEY)?,
        last_claimed_at: read_timestamp(&list, LAST_CLAIMED_KEY)?,
        list,
    })
}

pub fn set_attribute(list: &mut Vec<Attribute>, key: &str, value: String) {
    list.retain(|a| a.key != key);
    list.push(Attribute { key: key.to_string(), value });
}

pub fn full_days(from: i64, to: i64) -> Result<u64> {
    let elapsed = to.checked_sub(from).ok_or(StakingError::InvalidTimestamp)?;
    u64::try_from(elapsed / SECONDS_PER_DAY)
        .map_err(|_| error!(StakingError::InvalidTimestamp))
}

/// days * points_per_day + bonus, scaled to base units
pub fn reward_amount(days: u64, points_per_day: u64, bonus: u64) -> Result<u64> {
    days.checked_mul(points_per_day)
        .and_then(|v| v.checked_add(bonus))
        .and_then(|v| v.checked_mul(10u64.pow(REWARD_DECIMALS as u32)))
        .ok_or(error!(StakingError::MathOverflow))
}

pub fn write_asset_attributes<'info>(
    core: &AccountInfo<'info>,
    asset: &AccountInfo<'info>,
    collection: &AccountInfo<'info>,
    payer: &AccountInfo<'info>,
    authority: &AccountInfo<'info>,
    system: &AccountInfo<'info>,
    signer_seeds: &[&[u8]],
    list: Vec<Attribute>,
) -> Result<()> {
    UpdatePluginV1CpiBuilder::new(core)
        .asset(asset)
        .collection(Some(collection))
        .payer(payer)
        .authority(Some(authority))
        .system_program(system)
        .plugin(Plugin::Attributes(Attributes { attribute_list: list }))
        .invoke_signed(&[signer_seeds])?;
    Ok(())
}

pub fn mint_rewards<'info>(
    token_program: &AccountInfo<'info>,
    mint: &AccountInfo<'info>,
    to: &AccountInfo<'info>,
    config: &AccountInfo<'info>,
    config_seeds: &[&[u8]],
    amount: u64,
) -> Result<()> {
    mint_to(
        CpiContext::new_with_signer(
            token_program.clone(),
            MintTo {
                mint: mint.clone(),
                to: to.clone(),
                authority: config.clone(),
            },
            &[config_seeds],
        ),
        amount,
    )
}
pub fn update_total_staked<'info>(
    core: &AccountInfo<'info>,
    collection: &AccountInfo<'info>,
    payer: &AccountInfo<'info>,
    authority: &AccountInfo<'info>,
    system: &AccountInfo<'info>,
    signer_seeds: &[&[u8]],
    increment: bool,
) -> Result<()> {
    let existing =
        fetch_plugin::<BaseCollectionV1, Attributes>(collection, PluginType::Attributes)
            .ok()
            .map(|(_, attributes, _)| attributes.attribute_list);
    let has_attributes = existing.is_some();
    let mut list = existing.unwrap_or_default();

    let current = match list.iter().find(|a| a.key == TOTAL_STAKED_KEY) {
        Some(a) => a
            .value
            .parse::<u64>()
            .map_err(|_| error!(StakingError::InvalidAttribute))?,
        None => 0,
    };
    let next = if increment {
        current.checked_add(1)
    } else {
        current.checked_sub(1)
    }
    .ok_or(StakingError::MathOverflow)?;

    list.retain(|a| a.key != TOTAL_STAKED_KEY);
    list.push(Attribute {
        key: TOTAL_STAKED_KEY.to_string(),
        value: next.to_string(),
    });
    let plugin = Plugin::Attributes(Attributes { attribute_list: list });

    if has_attributes {
        UpdateCollectionPluginV1CpiBuilder::new(core)
            .collection(collection)
            .payer(payer)
            .authority(Some(authority))
            .system_program(system)
            .plugin(plugin)
            .invoke_signed(&[signer_seeds])?;
    } else {
        AddCollectionPluginV1CpiBuilder::new(core)
            .collection(collection)
            .payer(payer)
            .authority(Some(authority))
            .system_program(system)
            .plugin(plugin)
            .invoke_signed(&[signer_seeds])?;
    }
    Ok(())
}