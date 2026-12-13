use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Config {
    /// Who may run admin instructions
    pub admin: Pubkey,
    /// The Core collection this config serves
    pub collection: Pubkey,
    /// Whole tokens earned per staked day
    pub points_per_day: u64,
    /// Minimum days staked before unstaking
    pub freeze_period_days: u16,
    /// One-time bonus for burning, in whole tokens
    pub burn_bonus: u64,
    /// Config PDA bump
    pub bump: u8,
    /// Reward mint PDA bump
    pub rewards_bump: u8,
    /// Update authority PDA bump
    pub authority_bump: u8,
}