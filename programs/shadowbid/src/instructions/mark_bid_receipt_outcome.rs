use anchor_lang::prelude::*;

use crate::constants::{AUCTION_SEED, BID_RECEIPT_SEED};
use crate::errors::ShadowBidError;
use crate::state::{Auction, AuctionStatus, BidReceipt, BidReceiptStatus};

#[derive(Accounts)]
pub struct MarkBidReceiptOutcome<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [AUCTION_SEED, auction.seller.as_ref(), auction.asset_mint.as_ref()],
        bump = auction.bump
    )]
    pub auction: Account<'info, Auction>,

    /// CHECK: bidder whose receipt is being marked
    pub bidder: UncheckedAccount<'info>,

    #[account(
        mut,
        seeds = [BID_RECEIPT_SEED, auction.key().as_ref(), bidder.key().as_ref()],
        bump = bid_receipt.bump
    )]
    pub bid_receipt: Account<'info, BidReceipt>,
}

pub fn handler(ctx: Context<MarkBidReceiptOutcome>) -> Result<()> {
    let auction = &ctx.accounts.auction;
    let bid_receipt = &mut ctx.accounts.bid_receipt;

    require_keys_eq!(
        ctx.accounts.authority.key(),
        auction.seller,
        ShadowBidError::Unauthorized
    );

    require!(
        auction.status == AuctionStatus::ResultFinalized,
        ShadowBidError::AuctionNotReadyForSettlement
    );

    require!(
        bid_receipt.status == BidReceiptStatus::Active,
        ShadowBidError::BidReceiptNotActive
    );

    if bid_receipt.bidder == auction.winning_bidder {
        bid_receipt.status = BidReceiptStatus::Winning;
    } else {
        bid_receipt.status = BidReceiptStatus::Losing;
    }

    Ok(())
}