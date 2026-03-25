use anchor_lang::prelude::*;

use crate::constants::{AUCTION_SEED, BID_RECEIPT_SEED};
use crate::errors::ShadowBidError;
use crate::events::LosingBidWithdrawn;
use crate::state::{Auction, BidReceipt, BidReceiptStatus};
use crate::utils::validation::{require_losing_receipt, require_ready_for_settlement};

#[derive(Accounts)]
pub struct WithdrawLosingBid<'info> {
    #[account(mut)]
    pub bidder: Signer<'info>,

    #[account(
        seeds = [AUCTION_SEED, auction.seller.as_ref(), auction.asset_mint.as_ref()],
        bump = auction.bump
    )]
    pub auction: Account<'info, Auction>,

    #[account(
        mut,
        seeds = [BID_RECEIPT_SEED, auction.key().as_ref(), bidder.key().as_ref()],
        bump = bid_receipt.bump,
        has_one = bidder @ ShadowBidError::Unauthorized
    )]
    pub bid_receipt: Account<'info, BidReceipt>,
}

pub fn handler(ctx: Context<WithdrawLosingBid>) -> Result<()> {
    let auction = &ctx.accounts.auction;
    let bid_receipt = &mut ctx.accounts.bid_receipt;

    require_ready_for_settlement(auction.status, auction.result_finalized, false)?;

    require_keys_neq!(
        bid_receipt.bidder,
        auction.winning_bidder,
        ShadowBidError::WinningBidCannotWithdraw
    );

    require_losing_receipt(bid_receipt.status)?;

    bid_receipt.status = BidReceiptStatus::Withdrawn;

    emit!(LosingBidWithdrawn {
        auction: auction.key(),
        bidder: bid_receipt.bidder,
        amount: bid_receipt.escrowed_amount,
    });

    Ok(())
}