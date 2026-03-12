use anchor_lang::prelude::*;

/// Custom errors for the DAO Governance Framework.
#[error_code]
pub enum GovernanceError {
    #[msg("Proposer does not hold enough governance tokens to create a proposal")]
    BelowThreshold,

    #[msg("Proposal is not in Active status")]
    ProposalNotActive,

    #[msg("Voter has already cast a vote on this proposal")]
    AlreadyVoted,

    #[msg("Proposal did not reach the required quorum")]
    QuorumNotReached,

    #[msg("Timelock delay has not elapsed yet")]
    TimelockNotElapsed,

    #[msg("Proposal voting period has expired")]
    ProposalExpired,

    #[msg("Governance protocol is currently paused")]
    ProtocolPaused,

    #[msg("Caller is not authorized for this operation")]
    Unauthorized,

    #[msg("Invalid parameter value")]
    InvalidParameter,

    #[msg("Treasury has insufficient funds for this withdrawal")]
    TreasuryInsufficientFunds,

    #[msg("Delegator has already delegated their voting power")]
    AlreadyDelegated,

    #[msg("Cannot delegate voting power to yourself")]
    SelfDelegation,

    #[msg("Proposal has not reached Succeeded status")]
    ProposalNotSucceeded,

    #[msg("Proposal has already been executed")]
    ProposalAlreadyExecuted,

    #[msg("Insufficient multi-sig signatures for treasury operation")]
    InsufficientSignatures,

    #[msg("Voting period has not ended yet")]
    VotingNotEnded,

    #[msg("Proposal is not in a cancellable state")]
    ProposalNotCancellable,

    #[msg("Proposal did not pass (more votes against than for)")]
    ProposalDefeated,

    #[msg("Arithmetic overflow or underflow")]
    MathOverflow,

    #[msg("Signer is not an authorized treasury signer")]
    NotAuthorizedSigner,

    #[msg("Too many signers (maximum 5)")]
    TooManySigners,
}
