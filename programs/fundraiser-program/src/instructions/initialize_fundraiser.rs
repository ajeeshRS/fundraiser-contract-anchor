use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};

use crate::{
    constants::{FUNDRAISER_SEED, MINIMUM_GOAL_AMOUNT, VAULT_SEED},
    error::FundraiserErrors,
    Fundraiser,
};

#[derive(Accounts)]
pub struct InitializeFundraiser<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,

    #[account(
        init,
        payer = creator,
        space = 8 + Fundraiser::INIT_SPACE,
        seeds = [FUNDRAISER_SEED.as_bytes(), creator.key().as_ref()],
        bump
    )]
    pub fundraiser: Account<'info, Fundraiser>,

    #[account(
        mut,
        seeds = [VAULT_SEED.as_bytes(), fundraiser.key().as_ref()],
        bump,
    )]
    pub vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

impl<'info> InitializeFundraiser<'info> {
    pub fn initialize(
        &mut self,
        goal_amount: u64,
        duration_in_days: i64,
        bumps: InitializeFundraiserBumps,
    ) -> Result<()> {
        require!(
            goal_amount >= MINIMUM_GOAL_AMOUNT,
            FundraiserErrors::InvalidGoalAmount
        );
        require!(duration_in_days > 0, FundraiserErrors::InvalidDeadline);

        let rent_exempt = Rent::get()?.minimum_balance(self.vault.to_account_info().data_len());

        let creator_balance = self.creator.lamports();

        require_gte!(
            creator_balance,
            rent_exempt,
            FundraiserErrors::InsufficientCreatorBalance
        );

        let cpi_program = self.system_program.to_account_info();

        let cpi_accounts = Transfer {
            from: self.creator.to_account_info(),
            to: self.vault.to_account_info(),
        };

        let ctx = CpiContext::new(cpi_program, cpi_accounts);

        transfer(ctx, rent_exempt)?; //this will create the vault SystemAccount which can hold SOL

        self.fundraiser.set_inner(Fundraiser {
            creator: self.creator.key(),
            goal_amount: goal_amount,
            amount_raised: 0,
            deadline: Clock::get()?.unix_timestamp + duration_in_days * 24 * 60 * 60, //5 days
            created_at: Clock::get()?.unix_timestamp,
            state_bump: bumps.fundraiser,
            vault_bump: bumps.vault,
        });

        Ok(())
    }
}
