import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { DaoGovernance } from "../target/types/dao_governance";
import {
    createMint,
    createAccount,
    mintTo,
    getAccount,
    TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { expect } from "chai";
import { PublicKey, Keypair, LAMPORTS_PER_SOL } from "@solana/web3.js";

describe("dao-governance", () => {
    const provider = anchor.AnchorProvider.env();
    anchor.setProvider(provider);

    const program = anchor.workspace.DaoGovernance as Program<DaoGovernance>;
    const authority = provider.wallet as anchor.Wallet;

    let governanceTokenMint: PublicKey;
    let authorityTokenAccount: PublicKey;
    let voter1 = Keypair.generate();
    let voter1TokenAccount: PublicKey;
    let voter2 = Keypair.generate();
    let voter2TokenAccount: PublicKey;
    let nonAuthority = Keypair.generate();

    // PDAs
    let configPda: PublicKey;
    let configBump: number;
    let treasuryPda: PublicKey;
    let treasuryBump: number;
    let treasuryVaultPda: PublicKey;
    let treasuryVaultBump: number;

    const PROPOSAL_THRESHOLD = new anchor.BN(100);
    const QUORUM_VOTES = new anchor.BN(200);
    const VOTING_PERIOD = new anchor.BN(5); // 5 seconds for testing
    const TIMELOCK_DELAY = new anchor.BN(2); // 2 seconds for testing

    before(async () => {
        // Airdrop to voters
        for (const kp of [voter1, voter2, nonAuthority]) {
            const sig = await provider.connection.requestAirdrop(
                kp.publicKey,
                10 * LAMPORTS_PER_SOL
            );
            await provider.connection.confirmTransaction(sig);
        }

        // Create governance token mint
        governanceTokenMint = await createMint(
            provider.connection,
            (authority as any).payer,
            authority.publicKey,
            null,
            6
        );

        // Create token accounts and mint tokens
        authorityTokenAccount = await createAccount(
            provider.connection,
            (authority as any).payer,
            governanceTokenMint,
            authority.publicKey
        );
        await mintTo(
            provider.connection,
            (authority as any).payer,
            governanceTokenMint,
            authorityTokenAccount,
            authority.publicKey,
            1000_000_000 // 1000 tokens
        );

        voter1TokenAccount = await createAccount(
            provider.connection,
            (authority as any).payer,
            governanceTokenMint,
            voter1.publicKey
        );
        await mintTo(
            provider.connection,
            (authority as any).payer,
            governanceTokenMint,
            voter1TokenAccount,
            authority.publicKey,
            500_000_000 // 500 tokens
        );

        voter2TokenAccount = await createAccount(
            provider.connection,
            (authority as any).payer,
            governanceTokenMint,
            voter2.publicKey
        );
        await mintTo(
            provider.connection,
            (authority as any).payer,
            governanceTokenMint,
            voter2TokenAccount,
            authority.publicKey,
            300_000_000 // 300 tokens
        );

        // Derive PDAs
        [configPda, configBump] = PublicKey.findProgramAddressSync(
            [Buffer.from("governance")],
            program.programId
        );
        [treasuryPda, treasuryBump] = PublicKey.findProgramAddressSync(
            [Buffer.from("treasury")],
            program.programId
        );
        [treasuryVaultPda, treasuryVaultBump] = PublicKey.findProgramAddressSync(
            [Buffer.from("treasury-vault")],
            program.programId
        );
    });

    // ────────────────────────────────────────────────────────────
    // Initialize
    // ────────────────────────────────────────────────────────────

    describe("Initialize", () => {
        it("should initialize the governance protocol", async () => {
            await program.methods
                .initialize(
                    PROPOSAL_THRESHOLD,
                    QUORUM_VOTES,
                    VOTING_PERIOD,
                    TIMELOCK_DELAY,
                    [authority.publicKey],
                    1
                )
                .accounts({
                    authority: authority.publicKey,
                    governanceTokenMint,
                    config: configPda,
                    treasury: treasuryPda,
                    treasuryVault: treasuryVaultPda,
                    systemProgram: anchor.web3.SystemProgram.programId,
                })
                .rpc();

            const config = await program.account.governanceConfig.fetch(configPda);
            expect(config.authority.toBase58()).to.equal(authority.publicKey.toBase58());
            expect(config.proposalThreshold.toNumber()).to.equal(100);
            expect(config.quorumVotes.toNumber()).to.equal(200);
            expect(config.votingPeriod.toNumber()).to.equal(5);
            expect(config.timelockDelay.toNumber()).to.equal(2);
            expect(config.proposalCount.toNumber()).to.equal(0);
            expect(config.isPaused).to.equal(false);
        });

        it("should set up treasury config", async () => {
            const treasury = await program.account.treasuryConfig.fetch(treasuryPda);
            expect(treasury.signers.length).to.equal(1);
            expect(treasury.signers[0].toBase58()).to.equal(authority.publicKey.toBase58());
            expect(treasury.threshold).to.equal(1);
            expect(treasury.totalWithdrawn.toNumber()).to.equal(0);
        });
    });

    // ────────────────────────────────────────────────────────────
    // Create Proposal
    // ────────────────────────────────────────────────────────────

    describe("Create Proposal", () => {
        it("should create a proposal when threshold is met", async () => {
            const proposalId = new anchor.BN(0);
            const [proposalPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("proposal"), proposalId.toArrayLike(Buffer, "le", 8)],
                program.programId
            );

            await program.methods
                .createProposal("Increase quorum to 500 tokens")
                .accounts({
                    proposer: authority.publicKey,
                    config: configPda,
                    proposerTokenAccount: authorityTokenAccount,
                    proposal: proposalPda,
                    systemProgram: anchor.web3.SystemProgram.programId,
                })
                .rpc();

            const proposal = await program.account.proposal.fetch(proposalPda);
            expect(proposal.proposalId.toNumber()).to.equal(0);
            expect(proposal.proposer.toBase58()).to.equal(authority.publicKey.toBase58());
            expect(proposal.description).to.equal("Increase quorum to 500 tokens");
            expect(JSON.stringify(proposal.status)).to.equal(JSON.stringify({ active: {} }));
            expect(proposal.votesFor.toNumber()).to.equal(0);
            expect(proposal.votesAgainst.toNumber()).to.equal(0);
        });

        it("should reject proposal when below threshold", async () => {
            // Create a user with very few tokens
            const poorUser = Keypair.generate();
            const sig = await provider.connection.requestAirdrop(
                poorUser.publicKey,
                2 * LAMPORTS_PER_SOL
            );
            await provider.connection.confirmTransaction(sig);

            const poorTokenAccount = await createAccount(
                provider.connection,
                poorUser,
                governanceTokenMint,
                poorUser.publicKey
            );
            await mintTo(
                provider.connection,
                (authority as any).payer,
                governanceTokenMint,
                poorTokenAccount,
                authority.publicKey,
                10 // Only 10 tokens, below threshold
            );

            const proposalId = new anchor.BN(1);
            const [proposalPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("proposal"), proposalId.toArrayLike(Buffer, "le", 8)],
                program.programId
            );

            try {
                await program.methods
                    .createProposal("Should fail")
                    .accounts({
                        proposer: poorUser.publicKey,
                        config: configPda,
                        proposerTokenAccount: poorTokenAccount,
                        proposal: proposalPda,
                        systemProgram: anchor.web3.SystemProgram.programId,
                    })
                    .signers([poorUser])
                    .rpc();
                expect.fail("Should have thrown");
            } catch (e: any) {
                expect(e.error.errorCode.code).to.equal("BelowThreshold");
            }
        });

        it("should increment proposal count", async () => {
            const config = await program.account.governanceConfig.fetch(configPda);
            expect(config.proposalCount.toNumber()).to.equal(1);
        });
    });

    // ────────────────────────────────────────────────────────────
    // Cast Vote
    // ────────────────────────────────────────────────────────────

    describe("Cast Vote", () => {
        it("should cast a 'For' vote with token weight", async () => {
            const proposalId = new anchor.BN(0);
            const [proposalPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("proposal"), proposalId.toArrayLike(Buffer, "le", 8)],
                program.programId
            );
            const [voteRecordPda] = PublicKey.findProgramAddressSync(
                [
                    Buffer.from("vote"),
                    proposalId.toArrayLike(Buffer, "le", 8),
                    voter1.publicKey.toBuffer(),
                ],
                program.programId
            );

            await program.methods
                .castVote({ for: {} })
                .accounts({
                    voter: voter1.publicKey,
                    config: configPda,
                    proposal: proposalPda,
                    voterTokenAccount: voter1TokenAccount,
                    voteRecord: voteRecordPda,
                    systemProgram: anchor.web3.SystemProgram.programId,
                })
                .signers([voter1])
                .rpc();

            const voteRecord = await program.account.voteRecord.fetch(voteRecordPda);
            expect(voteRecord.voter.toBase58()).to.equal(voter1.publicKey.toBase58());
            expect(voteRecord.weight.toNumber()).to.equal(500_000_000);
            expect(JSON.stringify(voteRecord.choice)).to.equal(JSON.stringify({ for: {} }));

            const proposal = await program.account.proposal.fetch(proposalPda);
            expect(proposal.votesFor.toNumber()).to.equal(500_000_000);
        });

        it("should cast an 'Against' vote", async () => {
            const proposalId = new anchor.BN(0);
            const [proposalPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("proposal"), proposalId.toArrayLike(Buffer, "le", 8)],
                program.programId
            );
            const [voteRecordPda] = PublicKey.findProgramAddressSync(
                [
                    Buffer.from("vote"),
                    proposalId.toArrayLike(Buffer, "le", 8),
                    voter2.publicKey.toBuffer(),
                ],
                program.programId
            );

            await program.methods
                .castVote({ against: {} })
                .accounts({
                    voter: voter2.publicKey,
                    config: configPda,
                    proposal: proposalPda,
                    voterTokenAccount: voter2TokenAccount,
                    voteRecord: voteRecordPda,
                    systemProgram: anchor.web3.SystemProgram.programId,
                })
                .signers([voter2])
                .rpc();

            const proposal = await program.account.proposal.fetch(proposalPda);
            expect(proposal.votesAgainst.toNumber()).to.equal(300_000_000);
        });

        it("should reject double voting", async () => {
            const proposalId = new anchor.BN(0);
            const [proposalPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("proposal"), proposalId.toArrayLike(Buffer, "le", 8)],
                program.programId
            );
            const [voteRecordPda] = PublicKey.findProgramAddressSync(
                [
                    Buffer.from("vote"),
                    proposalId.toArrayLike(Buffer, "le", 8),
                    voter1.publicKey.toBuffer(),
                ],
                program.programId
            );

            try {
                await program.methods
                    .castVote({ for: {} })
                    .accounts({
                        voter: voter1.publicKey,
                        config: configPda,
                        proposal: proposalPda,
                        voterTokenAccount: voter1TokenAccount,
                        voteRecord: voteRecordPda,
                        systemProgram: anchor.web3.SystemProgram.programId,
                    })
                    .signers([voter1])
                    .rpc();
                expect.fail("Should have thrown");
            } catch (e: any) {
                // PDA already exists — Anchor will throw an error
                expect(e).to.exist;
            }
        });
    });

    // ────────────────────────────────────────────────────────────
    // Execute Proposal
    // ────────────────────────────────────────────────────────────

    describe("Execute Proposal", () => {
        it("should reject execution before voting ends", async () => {
            const proposalId = new anchor.BN(0);
            const [proposalPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("proposal"), proposalId.toArrayLike(Buffer, "le", 8)],
                program.programId
            );

            try {
                await program.methods
                    .executeProposal()
                    .accounts({
                        executor: authority.publicKey,
                        config: configPda,
                        proposal: proposalPda,
                    })
                    .rpc();
                expect.fail("Should have thrown");
            } catch (e: any) {
                expect(e.error.errorCode.code).to.equal("VotingNotEnded");
            }
        });

        it("should queue proposal after voting period ends", async () => {
            // Wait for voting period to end (5 seconds)
            await new Promise((resolve) => setTimeout(resolve, 6000));

            const proposalId = new anchor.BN(0);
            const [proposalPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("proposal"), proposalId.toArrayLike(Buffer, "le", 8)],
                program.programId
            );

            await program.methods
                .executeProposal()
                .accounts({
                    executor: authority.publicKey,
                    config: configPda,
                    proposal: proposalPda,
                })
                .rpc();

            const proposal = await program.account.proposal.fetch(proposalPda);
            // Should be Queued (timelock > 0) — waiting for timelock
            expect(JSON.stringify(proposal.status)).to.equal(JSON.stringify({ queued: {} }));
            expect(proposal.queuedAt.toNumber()).to.be.greaterThan(0);
        });

        it("should reject execution before timelock elapses", async () => {
            const proposalId = new anchor.BN(0);
            const [proposalPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("proposal"), proposalId.toArrayLike(Buffer, "le", 8)],
                program.programId
            );

            try {
                await program.methods
                    .executeProposal()
                    .accounts({
                        executor: authority.publicKey,
                        config: configPda,
                        proposal: proposalPda,
                    })
                    .rpc();
                expect.fail("Should have thrown");
            } catch (e: any) {
                expect(e.error.errorCode.code).to.equal("TimelockNotElapsed");
            }
        });

        it("should execute proposal after timelock elapses", async () => {
            // Wait for timelock (2 seconds)
            await new Promise((resolve) => setTimeout(resolve, 3000));

            const proposalId = new anchor.BN(0);
            const [proposalPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("proposal"), proposalId.toArrayLike(Buffer, "le", 8)],
                program.programId
            );

            await program.methods
                .executeProposal()
                .accounts({
                    executor: authority.publicKey,
                    config: configPda,
                    proposal: proposalPda,
                })
                .rpc();

            const proposal = await program.account.proposal.fetch(proposalPda);
            expect(JSON.stringify(proposal.status)).to.equal(JSON.stringify({ executed: {} }));
            expect(proposal.executedAt.toNumber()).to.be.greaterThan(0);

            const config = await program.account.governanceConfig.fetch(configPda);
            expect(config.totalExecuted.toNumber()).to.equal(1);
        });
    });

    // ────────────────────────────────────────────────────────────
    // Cancel Proposal
    // ────────────────────────────────────────────────────────────

    describe("Cancel Proposal", () => {
        let cancelProposalPda: PublicKey;

        before(async () => {
            // Create a new proposal to cancel
            const config = await program.account.governanceConfig.fetch(configPda);
            const proposalId = config.proposalCount;
            [cancelProposalPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("proposal"), proposalId.toArrayLike(Buffer, "le", 8)],
                program.programId
            );

            await program.methods
                .createProposal("Proposal to be cancelled")
                .accounts({
                    proposer: authority.publicKey,
                    config: configPda,
                    proposerTokenAccount: authorityTokenAccount,
                    proposal: cancelProposalPda,
                    systemProgram: anchor.web3.SystemProgram.programId,
                })
                .rpc();
        });

        it("should cancel a proposal by the proposer", async () => {
            await program.methods
                .cancelProposal()
                .accounts({
                    caller: authority.publicKey,
                    config: configPda,
                    proposal: cancelProposalPda,
                })
                .rpc();

            const proposal = await program.account.proposal.fetch(cancelProposalPda);
            expect(JSON.stringify(proposal.status)).to.equal(JSON.stringify({ cancelled: {} }));
        });

        it("should reject cancellation of already-cancelled proposal", async () => {
            try {
                await program.methods
                    .cancelProposal()
                    .accounts({
                        caller: authority.publicKey,
                        config: configPda,
                        proposal: cancelProposalPda,
                    })
                    .rpc();
                expect.fail("Should have thrown");
            } catch (e: any) {
                expect(e.error.errorCode.code).to.equal("ProposalNotCancellable");
            }
        });

        it("should reject cancellation by unauthorized user", async () => {
            // Create another proposal
            const config = await program.account.governanceConfig.fetch(configPda);
            const proposalId = config.proposalCount;
            const [newProposalPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("proposal"), proposalId.toArrayLike(Buffer, "le", 8)],
                program.programId
            );

            await program.methods
                .createProposal("Another proposal")
                .accounts({
                    proposer: authority.publicKey,
                    config: configPda,
                    proposerTokenAccount: authorityTokenAccount,
                    proposal: newProposalPda,
                    systemProgram: anchor.web3.SystemProgram.programId,
                })
                .rpc();

            try {
                await program.methods
                    .cancelProposal()
                    .accounts({
                        caller: nonAuthority.publicKey,
                        config: configPda,
                        proposal: newProposalPda,
                    })
                    .signers([nonAuthority])
                    .rpc();
                expect.fail("Should have thrown");
            } catch (e: any) {
                expect(e.error.errorCode.code).to.equal("Unauthorized");
            }
        });
    });

    // ────────────────────────────────────────────────────────────
    // Delegation
    // ────────────────────────────────────────────────────────────

    describe("Delegation", () => {
        it("should delegate voting power", async () => {
            const [delegationPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("delegation"), voter1.publicKey.toBuffer()],
                program.programId
            );

            await program.methods
                .delegate()
                .accounts({
                    delegator: voter1.publicKey,
                    delegate: voter2.publicKey,
                    config: configPda,
                    delegatorTokenAccount: voter1TokenAccount,
                    delegationRecord: delegationPda,
                    systemProgram: anchor.web3.SystemProgram.programId,
                })
                .signers([voter1])
                .rpc();

            const delegation = await program.account.delegationRecord.fetch(delegationPda);
            expect(delegation.delegator.toBase58()).to.equal(voter1.publicKey.toBase58());
            expect(delegation.delegate.toBase58()).to.equal(voter2.publicKey.toBase58());
            expect(delegation.amount.toNumber()).to.equal(500_000_000);
        });

        it("should reject self-delegation", async () => {
            const [delegationPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("delegation"), voter2.publicKey.toBuffer()],
                program.programId
            );

            try {
                await program.methods
                    .delegate()
                    .accounts({
                        delegator: voter2.publicKey,
                        delegate: voter2.publicKey,
                        config: configPda,
                        delegatorTokenAccount: voter2TokenAccount,
                        delegationRecord: delegationPda,
                        systemProgram: anchor.web3.SystemProgram.programId,
                    })
                    .signers([voter2])
                    .rpc();
                expect.fail("Should have thrown");
            } catch (e: any) {
                expect(e.error.errorCode.code).to.equal("SelfDelegation");
            }
        });

        it("should undelegate and reclaim voting power", async () => {
            const [delegationPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("delegation"), voter1.publicKey.toBuffer()],
                program.programId
            );

            await program.methods
                .undelegate()
                .accounts({
                    delegator: voter1.publicKey,
                    delegationRecord: delegationPda,
                })
                .signers([voter1])
                .rpc();

            // DelegationRecord should be closed
            try {
                await program.account.delegationRecord.fetch(delegationPda);
                expect.fail("Account should be closed");
            } catch (e: any) {
                expect(e.message).to.include("Account does not exist");
            }
        });
    });

    // ────────────────────────────────────────────────────────────
    // Treasury
    // ────────────────────────────────────────────────────────────

    describe("Treasury", () => {
        before(async () => {
            // Fund the treasury vault
            const tx = new anchor.web3.Transaction().add(
                anchor.web3.SystemProgram.transfer({
                    fromPubkey: authority.publicKey,
                    toPubkey: treasuryVaultPda,
                    lamports: 2 * LAMPORTS_PER_SOL,
                })
            );
            await provider.sendAndConfirm(tx);
        });

        it("should withdraw from treasury with valid multi-sig", async () => {
            const recipient = Keypair.generate();

            const balanceBefore = await provider.connection.getBalance(recipient.publicKey);

            await program.methods
                .treasuryWithdraw(new anchor.BN(LAMPORTS_PER_SOL))
                .accounts({
                    config: configPda,
                    treasury: treasuryPda,
                    treasuryVault: treasuryVaultPda,
                    recipient: recipient.publicKey,
                    systemProgram: anchor.web3.SystemProgram.programId,
                })
                .remainingAccounts([
                    {
                        pubkey: authority.publicKey,
                        isSigner: true,
                        isWritable: false,
                    },
                ])
                .rpc();

            const balanceAfter = await provider.connection.getBalance(recipient.publicKey);
            expect(balanceAfter - balanceBefore).to.equal(LAMPORTS_PER_SOL);

            const treasury = await program.account.treasuryConfig.fetch(treasuryPda);
            expect(treasury.totalWithdrawn.toNumber()).to.equal(LAMPORTS_PER_SOL);
        });

        it("should reject withdrawal without enough signatures", async () => {
            const recipient = Keypair.generate();

            try {
                await program.methods
                    .treasuryWithdraw(new anchor.BN(LAMPORTS_PER_SOL))
                    .accounts({
                        config: configPda,
                        treasury: treasuryPda,
                        treasuryVault: treasuryVaultPda,
                        recipient: recipient.publicKey,
                        systemProgram: anchor.web3.SystemProgram.programId,
                    })
                    .remainingAccounts([]) // No signers
                    .rpc();
                expect.fail("Should have thrown");
            } catch (e: any) {
                expect(e.error.errorCode.code).to.equal("InsufficientSignatures");
            }
        });
    });

    // ────────────────────────────────────────────────────────────
    // Update Config
    // ────────────────────────────────────────────────────────────

    describe("Update Config", () => {
        it("should update proposal threshold", async () => {
            await program.methods
                .updateConfig(
                    new anchor.BN(200), // new proposal threshold
                    null,
                    null,
                    null
                )
                .accounts({
                    authority: authority.publicKey,
                    config: configPda,
                })
                .rpc();

            const config = await program.account.governanceConfig.fetch(configPda);
            expect(config.proposalThreshold.toNumber()).to.equal(200);
        });

        it("should update quorum votes", async () => {
            await program.methods
                .updateConfig(
                    null,
                    new anchor.BN(500), // new quorum
                    null,
                    null
                )
                .accounts({
                    authority: authority.publicKey,
                    config: configPda,
                })
                .rpc();

            const config = await program.account.governanceConfig.fetch(configPda);
            expect(config.quorumVotes.toNumber()).to.equal(500);
        });

        it("should reject update from non-authority", async () => {
            try {
                await program.methods
                    .updateConfig(new anchor.BN(50), null, null, null)
                    .accounts({
                        authority: nonAuthority.publicKey,
                        config: configPda,
                    })
                    .signers([nonAuthority])
                    .rpc();
                expect.fail("Should have thrown");
            } catch (e: any) {
                expect(e.error.errorCode.code).to.equal("Unauthorized");
            }
        });
    });

    // ────────────────────────────────────────────────────────────
    // Emergency Pause
    // ────────────────────────────────────────────────────────────

    describe("Emergency Pause", () => {
        it("should pause the protocol", async () => {
            await program.methods
                .emergencyPause()
                .accounts({
                    authority: authority.publicKey,
                    config: configPda,
                })
                .rpc();

            const config = await program.account.governanceConfig.fetch(configPda);
            expect(config.isPaused).to.equal(true);
        });

        it("should reject proposal creation while paused", async () => {
            const config = await program.account.governanceConfig.fetch(configPda);
            const proposalId = config.proposalCount;
            const [proposalPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("proposal"), proposalId.toArrayLike(Buffer, "le", 8)],
                program.programId
            );

            try {
                await program.methods
                    .createProposal("Should fail while paused")
                    .accounts({
                        proposer: authority.publicKey,
                        config: configPda,
                        proposerTokenAccount: authorityTokenAccount,
                        proposal: proposalPda,
                        systemProgram: anchor.web3.SystemProgram.programId,
                    })
                    .rpc();
                expect.fail("Should have thrown");
            } catch (e: any) {
                expect(e.error.errorCode.code).to.equal("ProtocolPaused");
            }
        });

        it("should reject delegation while paused", async () => {
            const [delegationPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("delegation"), voter1.publicKey.toBuffer()],
                program.programId
            );

            try {
                await program.methods
                    .delegate()
                    .accounts({
                        delegator: voter1.publicKey,
                        delegate: voter2.publicKey,
                        config: configPda,
                        delegatorTokenAccount: voter1TokenAccount,
                        delegationRecord: delegationPda,
                        systemProgram: anchor.web3.SystemProgram.programId,
                    })
                    .signers([voter1])
                    .rpc();
                expect.fail("Should have thrown");
            } catch (e: any) {
                expect(e.error.errorCode.code).to.equal("ProtocolPaused");
            }
        });

        it("should unpause the protocol", async () => {
            await program.methods
                .emergencyPause()
                .accounts({
                    authority: authority.publicKey,
                    config: configPda,
                })
                .rpc();

            const config = await program.account.governanceConfig.fetch(configPda);
            expect(config.isPaused).to.equal(false);
        });

        it("should reject pause from non-authority", async () => {
            try {
                await program.methods
                    .emergencyPause()
                    .accounts({
                        authority: nonAuthority.publicKey,
                        config: configPda,
                    })
                    .signers([nonAuthority])
                    .rpc();
                expect.fail("Should have thrown");
            } catch (e: any) {
                expect(e.error.errorCode.code).to.equal("Unauthorized");
            }
        });
    });
});
