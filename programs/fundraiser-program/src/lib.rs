pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;
pub mod tests;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("5v3LstVkbNNk89FZc5bScLqBLza1GhTkDzBCstyQyiwg");

#[program]
pub mod fundraiser_program {
    use super::*;

    pub fn initialize_fundraiser(
        ctx: Context<InitializeFundraiser>,
        goal_amount: u64,
        duration_in_days: i64,
    ) -> Result<()> {
        ctx.accounts
            .initialize(goal_amount, duration_in_days, ctx.bumps)
    }

    pub fn contribute(ctx: Context<Contribute>, amount: u64) -> Result<()> {
        ctx.accounts.contribute(amount)
    }

    pub fn refund(ctx: Context<Refund>) -> Result<()> {
        ctx.accounts.refund()
    }

    pub fn claim_funds(ctx: Context<ClaimFunds>) -> Result<()> {
        ctx.accounts.claim()
    }
}
