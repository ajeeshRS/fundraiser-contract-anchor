use anchor_lang::prelude::*;

#[error_code]
pub enum FundraiserErrors {
    #[msg("Invalid deadline")]
    InvalidDeadline,

    #[msg("Goal amount is too low. Min: 5 SOL")]
    InvalidGoalAmount,

    #[msg("Insufficient creator balance")]
    InsufficientCreatorBalance,

    #[msg("Insufficient Lamports")]
    InsufficientLamports,

    #[msg("Goal amount has been already reached")]
    GoalAmountRaisedAlready,

    #[msg("Deadline elapsed")]
    DeadlineElapsed,

    #[msg("Contribution amount is too low min: .5 SOL")]
    ContributionAmountTooLow,

    #[msg("Deadline not elapsed")]
    DeadlineNotElapsed,

    #[msg("Amount has raised already")]
    AmountRaisedAlready,

    #[msg("Goal amount not raised")]
    GoalAmountNotRaised,
}
