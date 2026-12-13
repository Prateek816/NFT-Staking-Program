pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("36sh6fAjsERSSdx89yv44M9CcLAPsHJoM3sYunNqBMAL");

#[program]
pub mod nft_staking {
    use super::*;
    
}
