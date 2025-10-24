use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};

use crate::{
    constants::{FUNDRAISER_SEED, VAULT_SEED},
    error::FundraiserErrors,
    Fundraiser,
};

#[derive(Accounts)]
pub struct ClaimFunds<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,

    #[account(
        mut,
        close = creator,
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

impl<'info> ClaimFunds<'info> {
    pub fn claim(&mut self) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;

        require!(
            now >= self.fundraiser.deadline,
            FundraiserErrors::DeadlineNotElapsed
        );

        require!(
            self.fundraiser.amount_raised >= self.fundraiser.goal_amount,
            FundraiserErrors::GoalAmountNotRaised
        );

        let claim_amount = self.vault.lamports();

        let cpi_program = self.system_program.to_account_info();

        let cpi_accounts = Transfer {
            from: self.vault.to_account_info(),
            to: self.creator.to_account_info(),
        };

        let fundraiser_binding = self.fundraiser.key();

        let seeds = &[
            VAULT_SEED.as_bytes(),
            fundraiser_binding.as_ref(),
            &[self.fundraiser.vault_bump],
        ];

        let signer_seeds = &[&seeds[..]];

        let ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer_seeds);

        transfer(ctx, claim_amount)?;

        Ok(())
    }
}
