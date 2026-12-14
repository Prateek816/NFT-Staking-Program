use anchor_lang::prelude::*;
use mpl_core::{
    accounts::BaseCollectionV1,
    fetch_plugin,
    instructions::{AddCollectionPluginV1CpiBuilder, UpdateCollectionPluginV1CpiBuilder},
    types::{Attribute, Attributes, Plugin, PluginType},
};

use crate::{constants::TOTAL_STAKED_KEY, error::StakingError};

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