use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace, Debug)]
pub struct Fundraiser {
    pub creator: Pubkey,
    pub goal_amount: u64,
    pub amount_raised: u64,
    pub deadline: i64,
    pub created_at: i64,
    pub state_bump: u8,
    pub vault_bump: u8, //pda which holds SOL
}
