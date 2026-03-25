use anchor_lang::prelude::*;

use crate::constants::{AUCTION_SEED, BID_RECEIPT_SEED};
use crate::events::BidReferenceSubmitted;
use crate::state::{Auction, BidReceipt, BidReceiptStatus};
use crate::utils::time::now_ts;
use crate::utils::validation::require_auction_bidding_window;

#[derive(Accounts)]
pub struct SubmitBidReference<'info> {
    #[account(mut)]
    pub bidder: Signer<'info>,

    #[account(
        mut,
        seeds = [AUCTION_SEED, auction.seller.as_ref(), auction.asset_mint.as_ref()],
        bump = auction.bump
    )]
    pub auction: Account<'info, Auction>,

    /// CHECK: placeholder escrow payment account for bidder funds
    pub escrow_payment_account: UncheckedAccount<'info>,

    #[account(
        init,
        payer = bidder,
        space = BidReceipt::SPACE,
        seeds = [BID_RECEIPT_SEED, auction.key().as_ref(), bidder.key().as_ref()],
        bump
    )]
    pub bid_receipt: Account<'info, BidReceipt>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<SubmitBidReference>,
    escrowed_amount: u64,
    ciphertext_hash: [u8; 32],
    ciphertext_len: u16,
    nonce: [u8; 16],
    ephemeral_pubkey: [u8; 32],
) -> Result<()> {
    let now = now_ts()?;
    let auction = &mut ctx.accounts.auction;

    require_auction_bidding_window(
        auction.status,
        now,
        auction.start_time,
        auction.end_time,
    )?;

    let bid_receipt = &mut ctx.accounts.bid_receipt;

    bid_receipt.auction = auction.key();
    bid_receipt.bidder = ctx.accounts.bidder.key();
    bid_receipt.escrow_payment_account = ctx.accounts.escrow_payment_account.key();
    bid_receipt.escrowed_amount = escrowed_amount;
    bid_receipt.ciphertext_hash = ciphertext_hash;
    bid_receipt.ciphertext_len = ciphertext_len;
    bid_receipt.nonce = nonce;
    bid_receipt.ephemeral_pubkey = ephemeral_pubkey;
    bid_receipt.submitted_at = now;
    bid_receipt.status = BidReceiptStatus::Active;
    bid_receipt.bump = ctx.bumps.bid_receipt;

    auction.bid_count = auction.bid_count.checked_add(1).unwrap();

    emit!(BidReferenceSubmitted {
        auction: auction.key(),
        bidder: ctx.accounts.bidder.key(),
        submitted_at: now,
        bid_count: auction.bid_count,
        escrowed_amount,
    });

    Ok(())
}