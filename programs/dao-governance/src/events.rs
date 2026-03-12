use anchor_lang::prelude::*;

// ────────────────────────────────────────────────────────────────
// Governance Events
// ────────────────────────────────────────────────────────────────

#[event]
pub struct ProposalCreated {
    pub proposal_id: u64,
    pub proposer: Pubkey,
    pub description: String,
    pub end_time: i64,
    pub timestamp: i64,
}

#[event]
pub struct VoteCast {
    pub proposal_id: u64,
    pub voter: Pubkey,
    pub choice: String,
    pub weight: u64,
    pub timestamp: i64,
}

#[event]
pub struct ProposalQueued {
    pub proposal_id: u64,
    pub queued_at: i64,
}

#[event]
pub struct ProposalExecuted {
    pub proposal_id: u64,
    pub executor: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct ProposalCancelled {
    pub proposal_id: u64,
    pub cancelled_by: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct VoteDelegated {
    pub delegator: Pubkey,
    pub delegate: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct DelegationRevoked {
    pub delegator: Pubkey,
    pub delegate: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct TreasuryWithdrawal {
    pub recipient: Pubkey,
    pub amount: u64,
    pub signers_count: u8,
    pub timestamp: i64,
}

#[event]
pub struct ConfigUpdated {
    pub authority: Pubkey,
    pub field: String,
    pub old_value: u64,
    pub new_value: u64,
    pub timestamp: i64,
}

#[event]
pub struct EmergencyPaused {
    pub authority: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct EmergencyUnpaused {
    pub authority: Pubkey,
    pub timestamp: i64,
}
