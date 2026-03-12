# DAO Governance Framework

A modular on-chain governance framework built in Rust on Solana — enabling token-weighted voting, proposal lifecycle management, timelocked execution, and multi-sig treasury control for decentralized organizations.

## Architecture

```mermaid
graph TB
    User["👤 Token Holder"] -->|"create_proposal"| Gov
    User -->|"cast_vote"| Gov
    User -->|"delegate / undelegate"| Gov
    Executor["⚡ Executor"] -->|"execute_proposal"| Gov
    Admin["🔑 Authority"] -->|"update_config"| Gov
    Admin -->|"emergency_pause"| Gov

    subgraph program ["DAO Governance Program (Solana / Anchor)"]
        Gov["🏛️ Governor<br/><i>Proposals · Voting · Execution</i>"]
        Del["🤝 Delegation<br/><i>Vote power transfer</i>"]
        Treas["💰 Treasury<br/><i>Multi-sig withdrawals</i>"]
        Emerg["🚨 Emergency<br/><i>Pause / Unpause</i>"]
    end

    subgraph accounts ["PDA Accounts"]
        Config["📋 GovernanceConfig<br/><i>PDA: [governance]</i>"]
        Prop["📜 Proposal<br/><i>PDA: [proposal, id]</i>"]
        Vote["🗳️ VoteRecord<br/><i>PDA: [vote, id, voter]</i>"]
        DelegRec["🤝 DelegationRecord<br/><i>PDA: [delegation, delegator]</i>"]
        TreasCfg["💰 TreasuryConfig<br/><i>PDA: [treasury]</i>"]
        Vault["🔒 TreasuryVault<br/><i>PDA: [treasury-vault]</i>"]
    end

    Gov --> Config
    Gov --> Prop
    Gov --> Vote
    Del --> DelegRec
    Treas --> TreasCfg
    Treas --> Vault

    SPL["🪙 SPL Governance Token"] --> Gov

    style program fill:#1e1b4b,stroke:#6366f1,color:#c7d2fe
    style accounts fill:#162c1e,stroke:#22c55e,color:#bbf7d0
    style Config fill:#0f766e,stroke:#2dd4bf,color:#fff
    style Prop fill:#7c3aed,stroke:#a78bfa,color:#fff
    style Vote fill:#1e40af,stroke:#3b82f6,color:#fff
    style TreasCfg fill:#92400e,stroke:#fbbf24,color:#fff
    style Vault fill:#92400e,stroke:#fbbf24,color:#fff
```

## Proposal Lifecycle Workflow

```mermaid
sequenceDiagram
    participant Proposer
    participant Program as DAO Governance Program
    participant Config as GovernanceConfig (PDA)
    participant Proposal as Proposal (PDA)
    participant Voters

    rect rgb(30, 27, 75)
    Note over Proposer,Proposal: 1 — Create Proposal
    Proposer->>Program: create_proposal(description)
    Program->>Config: Check token balance ≥ threshold
    Program->>Proposal: Create PDA [proposal, id]
    Proposal->>Proposal: Status = Active
    end

    rect rgb(30, 58, 38)
    Note over Voters,Proposal: 2 — Voting Period
    Voters->>Program: cast_vote(For / Against / Abstain)
    Program->>Program: Weight = voter token balance
    Program->>Proposal: Accumulate votes
    Note over Proposal: VoteRecord PDA prevents double-voting
    end

    rect rgb(55, 48, 20)
    Note over Program,Proposal: 3 — Finalize & Queue
    Program->>Proposal: Voting period ends
    Program->>Config: Check quorum reached
    alt Quorum + Passing
        Proposal->>Proposal: Status = Queued
        Note over Proposal: Timelock countdown begins
    else Quorum not met or Defeated
        Proposal->>Proposal: Status = Defeated
    end
    end

    rect rgb(20, 50, 60)
    Note over Program,Proposal: 4 — Execute
    Program->>Proposal: Check timelock elapsed
    Proposal->>Proposal: Status = Executed
    Config->>Config: total_executed += 1
    end
```

## Features

| Feature | Instruction | Description |
|---------|------------|-------------|
| Initialize | `initialize` | Set up governance config, treasury, and authorized signers |
| Create Proposal | `create_proposal` | Submit a proposal (requires token threshold) |
| Cast Vote | `cast_vote` | Token-weighted For/Against/Abstain vote |
| Execute Proposal | `execute_proposal` | Finalize voting → queue → execute after timelock |
| Cancel Proposal | `cancel_proposal` | Proposer or authority cancels Active/Queued proposals |
| Delegate | `delegate` | Transfer voting power to another address |
| Undelegate | `undelegate` | Reclaim delegated voting power |
| Treasury Withdraw | `treasury_withdraw` | Multi-sig controlled SOL withdrawal |
| Update Config | `update_config` | Authority updates governance parameters |
| Emergency Pause | `emergency_pause` | Authority pauses/unpauses all operations |

## Technical Stack

| Component | Technology |
|---|---|
| Language | Rust |
| Platform | Solana |
| Framework | Anchor 0.29 |
| Token Standard | SPL Token |
| Serialization | Borsh |

## Governance Parameters

| Parameter | Description |
|-----------|-------------|
| Proposal Threshold | Minimum tokens to create a proposal |
| Quorum Votes | Minimum total votes for a proposal to pass |
| Voting Period | Duration of the voting window (seconds) |
| Timelock Delay | Wait time after approval before execution (seconds) |
| Treasury Threshold | Number of multi-sig signatures required for withdrawals |

## Setup

### Prerequisites

- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools) v1.18+
- [Anchor CLI](https://www.anchor-lang.com/docs/installation) v0.29+
- [Rust](https://rustup.rs/) with `rustc 1.75+`
- Node.js v18+ / Yarn

### Build

```bash
anchor build
```

### Test

```bash
COPYFILE_DISABLE=1 anchor test
```

> **Note**: `COPYFILE_DISABLE=1` is required on macOS to prevent `._` metadata files from interfering with the Solana test validator's genesis archive.

### Deploy (Localnet)

```bash
solana-test-validator &
anchor deploy
```

### Deploy (Devnet)

```bash
solana config set --url devnet
anchor deploy --provider.cluster devnet
```

## Project Structure

```
dao-governance/
├── programs/dao-governance/src/
│   ├── lib.rs                    # Program entry point (10 instructions)
│   ├── state.rs                  # Account structs & enums
│   ├── errors.rs                 # 18 custom errors
│   ├── events.rs                 # 10 event types
│   └── instructions/
│       ├── mod.rs                # Module exports
│       ├── initialize.rs         # Protocol setup (2 PDAs)
│       ├── create_proposal.rs    # Proposal creation with threshold check
│       ├── cast_vote.rs          # Token-weighted voting
│       ├── execute_proposal.rs   # Finalize, queue, and execute
│       ├── cancel_proposal.rs    # Cancel by proposer/authority
│       ├── delegate.rs           # Vote delegation
│       ├── undelegate.rs         # Remove delegation
│       ├── treasury_withdraw.rs  # Multi-sig treasury withdrawal
│       ├── update_config.rs      # Governance parameter updates
│       └── emergency.rs          # Emergency pause/unpause
├── tests/
│   └── dao_governance.ts         # 25 integration tests
├── migrations/
│   └── deploy.ts                 # Deployment script
├── Anchor.toml
├── Cargo.toml
└── package.json
```

## State Accounts

### GovernanceConfig (PDA: `["governance"]`)
Authority, governance token mint, proposal threshold, quorum, voting period, timelock delay, counters, and pause state.

### Proposal (PDA: `["proposal", proposal_id]`)
Proposer, description, vote tallies (for/against/abstain), status enum, and lifecycle timestamps.

### VoteRecord (PDA: `["vote", proposal_id, voter]`)
Voter, choice, weight, and timestamp. One per voter per proposal — prevents double-voting.

### DelegationRecord (PDA: `["delegation", delegator]`)
Delegator, delegate, amount, and timestamp. Closed on undelegate.

### TreasuryConfig (PDA: `["treasury"]`)
Multi-sig signer list (max 5), signature threshold, and withdrawal totals.

## Test Coverage

| Category | Tests | Coverage |
|----------|-------|---------|
| Initialize | 2 | Config + treasury setup |
| Create Proposal | 3 | Success, below threshold, counter increment |
| Cast Vote | 3 | For vote, against vote, double-vote rejection |
| Execute Proposal | 4 | Pre-voting rejection, queue, timelock, execution |
| Cancel Proposal | 3 | By proposer, already cancelled, unauthorized |
| Delegation | 3 | Delegate, self-delegation rejection, undelegate |
| Treasury | 2 | Withdraw success, insufficient signatures |
| Update Config | 3 | Threshold update, quorum update, unauthorized |
| Emergency | 5 | Pause, blocked creation, blocked delegation, unpause, unauthorized |
| **Total** | **28** | **All instructions + error paths** |

## Dependencies

- [Anchor](https://www.anchor-lang.com/) v0.29 — Solana development framework
- [SPL Token](https://spl.solana.com/token) — Governance token integration

## License

MIT
