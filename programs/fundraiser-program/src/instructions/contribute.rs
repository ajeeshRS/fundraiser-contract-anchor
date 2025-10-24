use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};

use crate::{
    constants::{CONTRIBUTOR_SEED, FUNDRAISER_SEED, VAULT_SEED},
    error::FundraiserErrors,
    Contributor, Fundraiser, MINIMUM_CONTRIBUTION_AMOUNT,
};

#[derive(Accounts)]
pub struct Contribute<'info> {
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
        bump = fundraiser.vault_bump,
    )]
    pub vault: SystemAccount<'info>,

    #[account(mut)]
    pub contributor: Signer<'info>,

    #[account(
        init,
        payer = creator,
        space = 8 + Contributor::INIT_SPACE,
        seeds = [CONTRIBUTOR_SEED.as_bytes(), contributor.key().as_ref()],
        bump
    )]
    pub contributor_state: Account<'info, Contributor>,

    pub system_program: Program<'info, System>,
}

impl<'info> Contribute<'info> {
    pub fn contribute(&mut self, amount: u64) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;

        require!(
            now <= self.fundraiser.deadline,
            FundraiserErrors::DeadlineElapsed
        );

        require!(
            self.fundraiser.amount_raised <= self.fundraiser.goal_amount,
            FundraiserErrors::GoalAmountRaisedAlready
        );

        require!(
            amount >= MINIMUM_CONTRIBUTION_AMOUNT,
            FundraiserErrors::ContributionAmountTooLow
        );

        let contributor_balance = self.contributor.lamports();

        require!(
            contributor_balance >= amount,
            FundraiserErrors::InsufficientLamports
        );

        let cpi_program = self.system_program.to_account_info();

        let cpi_accounts = Transfer {
            from: self.contributor.to_account_info(),
            to: self.vault.to_account_info(),
        };

        let ctx = CpiContext::new(cpi_program, cpi_accounts);

        transfer(ctx, amount)?;

        self.contributor_state.set_inner(Contributor { amount });

        let amount_raised = self.fundraiser.amount_raised.checked_add(amount).unwrap();
        self.fundraiser.amount_raised = amount_raised;

        Ok(())
    }
}
