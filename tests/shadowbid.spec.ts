import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import {
  PublicKey,
  SystemProgram,
  Keypair,
  LAMPORTS_PER_SOL,
} from "@solana/web3.js";
import { assert } from "chai";

describe("shadowbid state machine", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Shadowbid as Program;
  const accountClient = program.account as any;

  const authority = provider.wallet;
  const seller = provider.wallet;
  const bidder = Keypair.generate();

  const treasury = Keypair.generate().publicKey;
  const mxeProgramId = Keypair.generate().publicKey;
  const winnerCompDef = Keypair.generate().publicKey;

  const assetMint = Keypair.generate().publicKey;
  const assetTokenAccount = Keypair.generate().publicKey;
  const currencyMint = Keypair.generate().publicKey;
  const winningBidder = Keypair.generate().publicKey;

  let configPda: PublicKey;
  let auctionPda: PublicKey;
  let escrowAuthorityPda: PublicKey;
  let bidReceiptPda: PublicKey;

  const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

  before(async () => {
    [configPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("config")],
      program.programId
    );

    [auctionPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("auction"),
        seller.publicKey.toBuffer(),
        assetMint.toBuffer(),
      ],
      program.programId
    );

    [escrowAuthorityPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("escrow_authority"), auctionPda.toBuffer()],
      program.programId
    );

    [bidReceiptPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("bid_receipt"),
        auctionPda.toBuffer(),
        bidder.publicKey.toBuffer(),
      ],
      program.programId
    );

    const sig = await provider.connection.requestAirdrop(
      bidder.publicKey,
      2 * LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(sig, "confirmed");
  });

  it("initializes config", async () => {
    await program.methods
      .initConfig(treasury, mxeProgramId, winnerCompDef)
      .accounts({
        authority: authority.publicKey,
        config: configPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const config = await accountClient.platformConfig.fetch(configPda);

    assert.ok(config.authority.equals(authority.publicKey));
    assert.ok(config.treasury.equals(treasury));
    assert.ok(config.mxeProgramId.equals(mxeProgramId));
    assert.ok(config.winnerCompDef.equals(winnerCompDef));
  });

  it("creates auction", async () => {
    const now = Math.floor(Date.now() / 1000);
    const startTime = new anchor.BN(now - 10);
    const endTime = new anchor.BN(now + 3);

    await program.methods
      .createAuction(
        currencyMint,
        new anchor.BN(1_000_000),
        new anchor.BN(100_000),
        startTime,
        endTime
      )
      .accounts({
        seller: seller.publicKey,
        config: configPda,
        assetMint,
        assetTokenAccount,
        auction: auctionPda,
        escrowAuthority: escrowAuthorityPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const auction = await accountClient.auction.fetch(auctionPda);

    assert.ok(auction.seller.equals(seller.publicKey));
    assert.ok(auction.assetMint.equals(assetMint));
    assert.equal(Object.keys(auction.status)[0], "draft");
    assert.equal(auction.bidCount, 0);
    assert.equal(auction.resultFinalized, false);
    assert.equal(auction.settled, false);
  });

  it("activates auction by depositing nft to escrow", async () => {
    await program.methods
      .depositNftToEscrow()
      .accounts({
        seller: seller.publicKey,
        auction: auctionPda,
      })
      .rpc();

    const auction = await accountClient.auction.fetch(auctionPda);
    assert.equal(Object.keys(auction.status)[0], "active");
  });

  it("submits encrypted bid reference with escrowed amount", async () => {
    await program.methods
      .submitBidReference(
        new anchor.BN(2_000_000),
        Array.from({ length: 32 }, () => 1),
        32,
        Array.from({ length: 16 }, () => 2),
        Array.from({ length: 32 }, () => 3)
      )
      .accounts({
        bidder: bidder.publicKey,
        auction: auctionPda,
        escrowPaymentAccount: bidder.publicKey,
        bidReceipt: bidReceiptPda,
        systemProgram: SystemProgram.programId,
      })
      .signers([bidder])
      .rpc();

    const bidReceipt = await accountClient.bidReceipt.fetch(bidReceiptPda);

    assert.ok(bidReceipt.auction.equals(auctionPda));
    assert.ok(bidReceipt.bidder.equals(bidder.publicKey));
    assert.equal(bidReceipt.escrowedAmount.toString(), "2000000");
    assert.equal(Object.keys(bidReceipt.status)[0], "active");

    const auction = await accountClient.auction.fetch(auctionPda);
    assert.equal(auction.bidCount, 1);
  });

  it("closes auction after end time", async () => {
    await sleep(4000);

    await program.methods
      .closeAuction()
      .accounts({
        seller: seller.publicKey,
        auction: auctionPda,
      })
      .rpc();

    const auction = await accountClient.auction.fetch(auctionPda);
    assert.equal(Object.keys(auction.status)[0], "closedPendingComputation");
  });

  it("finalizes callback result", async () => {
    await program.methods
      .finalizeWinnerCallback(
        winningBidder,
        new anchor.BN(2_000_000),
        new anchor.BN(7)
      )
      .accounts({
        callbackAuthority: authority.publicKey,
        config: configPda,
        auction: auctionPda,
      })
      .rpc();

    const auction = await accountClient.auction.fetch(auctionPda);

    assert.equal(Object.keys(auction.status)[0], "resultFinalized");
    assert.equal(auction.resultFinalized, true);
    assert.ok(auction.winningBidder.equals(winningBidder));
    assert.equal(auction.winningAmount.toString(), "2000000");
  });

  it("marks bidder receipt outcome", async () => {
    await program.methods
      .markBidReceiptOutcome()
      .accounts({
        authority: seller.publicKey,
        auction: auctionPda,
        bidder: bidder.publicKey,
        bidReceipt: bidReceiptPda,
      })
      .rpc();

    const bidReceipt = await accountClient.bidReceipt.fetch(bidReceiptPda);
    assert.equal(Object.keys(bidReceipt.status)[0], "losing");
  });

  it("allows losing bidder to withdraw", async () => {
    await program.methods
      .withdrawLosingBid()
      .accounts({
        bidder: bidder.publicKey,
        auction: auctionPda,
        bidReceipt: bidReceiptPda,
      })
      .signers([bidder])
      .rpc();

    const bidReceipt = await accountClient.bidReceipt.fetch(bidReceiptPda);
    assert.equal(Object.keys(bidReceipt.status)[0], "withdrawn");
  });

  it("settles finalized auction when allowed", async () => {
    await program.methods
      .settleAuction()
      .accounts({
        seller: seller.publicKey,
        auction: auctionPda,
      })
      .rpc();

    const auctionAfter = await accountClient.auction.fetch(auctionPda);
    assert.equal(Object.keys(auctionAfter.status)[0], "settled");
    assert.equal(auctionAfter.settled, true);
  });
});