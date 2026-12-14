use anchor_lang::prelude::*;


#[error_code]
pub enum StakingError {
    #[msg("Collection does not match the program authority")]
    WrongCollection,
    #[msg("Invalid config value")]
    InvalidConfig,
    #[msg("Signer is not the admin")]
    Unauthorized,
    #[msg("Signer does not own this asset")]
    NotOwner,
    #[msg("Asset is already staked")]
    AlreadyStaked,
    #[msg("Invalid attribute value")]
    InvalidAttribute,
    #[msg("Math overflow")]
    MathOverflow,
    #[msg("Asset is not staked")]
    NotStaked,
    #[msg("Freeze period has not elapsed")]
    FreezePeriodNotElapsed,
    #[msg("Nothing to claim yet")]
    NothingToClaim,
    #[msg("Invalid timestamp")]
    InvalidTimestamp,
}

