use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};

use crate::{
    constants::{CONTRIBUTOR_SEED, FUNDRAISER_SEED, VAULT_SEED},
    error::FundraiserErrors,
    Contributor, Fundraiser,
};

#[derive(Accounts)]
pub struct Refund<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,

    #[account(
        mut,
        seeds = [FUNDRAISER_SEED.as_bytes(), creator.key().as_ref()],
        bump = fundraiser.state_bump
    )]
    pub fundraiser: Account<'info, Fundraiser>,

    #[account(
        mut,
        seeds = [VAULT_SEED.as_bytes(), fundraiser.key().as_ref()],
        bump = fundraiser.vault_bump
    )]
    pub vault: SystemAccount<'info>,

    /// CHECK: contributor
    #[account(mut)]
    pub contributor: UncheckedAccount<'info>,

    #[account(
        mut,
        close = creator,
        seeds = [CONTRIBUTOR_SEED.as_bytes(), contributor.key().as_ref()],
        bump
    )]
    pub contributor_state: Account<'info, Contributor>,

    pub system_program: Program<'info, System>,
}

impl<'info> Refund<'info> {
    pub fn refund(&mut self) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        require!(
            self.fundraiser.amount_raised < self.fundraiser.goal_amount,
            FundraiserErrors::AmountRaisedAlready
        );

        require!(
            now >= self.fundraiser.deadline,
            FundraiserErrors::DeadlineNotElapsed
        );

        let deposited_amount = self.contributor_state.amount;

        let cpi_program = self.system_program.to_account_info();

        let cpi_accounts = Transfer {
            from: self.vault.to_account_info(),
            to: self.contributor.to_account_info(),
        };

        let fundraiser_binding = self.fundraiser.key();

        let seeds = &[
            VAULT_SEED.as_bytes(),
            fundraiser_binding.as_ref(),
            &[self.fundraiser.vault_bump],
        ];
        let signer_seeds = &[&seeds[..]];

        let ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer_seeds);

        transfer(ctx, deposited_amount)?;

        // updating incase the close contraint does not work.
        self.contributor_state.set_inner(Contributor { amount: 0 });
        Ok(())
    }
}
