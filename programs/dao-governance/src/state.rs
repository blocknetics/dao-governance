use anchor_lang::prelude::*;

// ────────────────────────────────────────────────────────────────
// Proposal Status
// ────────────────────────────────────────────────────────────────

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
pub enum ProposalStatus {
    Draft,
    Active,
    Succeeded,
    Defeated,
    Queued,
    Executed,
    Cancelled,
    Expired,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
pub enum VoteChoice {
    For,
    Against,
    Abstain,
}

// ────────────────────────────────────────────────────────────────
// Governance Configuration Account
// ────────────────────────────────────────────────────────────────

#[account]
#[derive(InitSpace)]
pub struct GovernanceConfig {
    /// The authority who can update config and trigger emergency actions
    pub authority: Pubkey,

    /// The SPL token mint used for governance voting power
    pub governance_token_mint: Pubkey,

    /// Minimum tokens required to create a proposal
    pub proposal_threshold: u64,

    /// Minimum total votes required for a proposal to pass (quorum)
    pub quorum_votes: u64,

    /// Duration of the voting period in seconds
    pub voting_period: i64,

    /// Timelock delay in seconds before an approved proposal can be executed
    pub timelock_delay: i64,

    /// Running counter for proposal IDs
    pub proposal_count: u64,

    /// Total proposals that have been executed
    pub total_executed: u64,

    /// Whether the protocol is paused
    pub is_paused: bool,

    /// Bump seed for the config PDA
    pub bump: u8,
}

// ────────────────────────────────────────────────────────────────
// Proposal Account
// ────────────────────────────────────────────────────────────────

#[account]
#[derive(InitSpace)]
pub struct Proposal {
    /// Sequential proposal ID
    pub proposal_id: u64,

    /// The proposer's public key
    pub proposer: Pubkey,

    /// Short description of the proposal (max 256 chars)
    #[max_len(256)]
    pub description: String,

    /// Current status of the proposal
    pub status: ProposalStatus,

    /// Total votes in favor
    pub votes_for: u64,

    /// Total votes against
    pub votes_against: u64,

    /// Total abstain votes
    pub votes_abstain: u64,

    /// Timestamp when the voting period starts
    pub start_time: i64,

    /// Timestamp when the voting period ends
    pub end_time: i64,

    /// Timestamp when the proposal was queued for execution (0 if not queued)
    pub queued_at: i64,

    /// Timestamp when the proposal was executed (0 if not executed)
    pub executed_at: i64,

    /// Bump seed for the proposal PDA
    pub bump: u8,
}

// ────────────────────────────────────────────────────────────────
// Vote Record Account
// ────────────────────────────────────────────────────────────────

#[account]
#[derive(InitSpace)]
pub struct VoteRecord {
    /// The proposal this vote is for
    pub proposal_id: u64,

    /// The voter's public key
    pub voter: Pubkey,

    /// The vote choice
    pub choice: VoteChoice,

    /// The voting weight (token amount at time of vote)
    pub weight: u64,

    /// Timestamp of the vote
    pub voted_at: i64,

    /// Bump seed for the vote record PDA
    pub bump: u8,
}

// ────────────────────────────────────────────────────────────────
// Delegation Record Account
// ────────────────────────────────────────────────────────────────

#[account]
#[derive(InitSpace)]
pub struct DelegationRecord {
    /// The delegator (person giving up voting power)
    pub delegator: Pubkey,

    /// The delegate (person receiving voting power)
    pub delegate: Pubkey,

    /// The amount of voting power delegated
    pub amount: u64,

    /// Timestamp when delegation was created
    pub delegated_at: i64,

    /// Bump seed for the delegation PDA
    pub bump: u8,
}

// ────────────────────────────────────────────────────────────────
// Treasury Configuration Account
// ────────────────────────────────────────────────────────────────

/// Maximum number of multi-sig signers for the treasury
pub const MAX_SIGNERS: usize = 5;

#[account]
#[derive(InitSpace)]
pub struct TreasuryConfig {
    /// List of authorized signer public keys (up to 5)
    #[max_len(5)]
    pub signers: Vec<Pubkey>,

    /// Number of signatures required for a treasury withdrawal
    pub threshold: u8,

    /// Total SOL withdrawn from the treasury
    pub total_withdrawn: u64,

    /// Bump seed for the treasury config PDA
    pub bump: u8,

    /// Bump seed for the treasury vault PDA
    pub vault_bump: u8,
}

// ────────────────────────────────────────────────────────────────
// Helpers
// ────────────────────────────────────────────────────────────────

impl Proposal {
    /// Check if the voting period has ended
    pub fn is_voting_ended(&self, current_time: i64) -> bool {
        current_time >= self.end_time
    }

    /// Check if the proposal reached quorum
    pub fn has_quorum(&self, quorum_votes: u64) -> bool {
        self.votes_for
            .checked_add(self.votes_against)
            .unwrap_or(0)
            .checked_add(self.votes_abstain)
            .unwrap_or(0)
            >= quorum_votes
    }

    /// Check if more votes are in favor than against
    pub fn is_passing(&self) -> bool {
        self.votes_for > self.votes_against
    }

    /// Check if the timelock delay has elapsed since queuing
    pub fn is_timelock_elapsed(&self, current_time: i64, timelock_delay: i64) -> bool {
        self.queued_at > 0 && current_time >= self.queued_at + timelock_delay
    }

    /// Total votes cast
    pub fn total_votes(&self) -> u64 {
        self.votes_for
            .checked_add(self.votes_against)
            .unwrap_or(0)
            .checked_add(self.votes_abstain)
            .unwrap_or(0)
    }
}
