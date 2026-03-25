use anchor_lang::prelude::*;

use crate::constants::AUCTION_SEED;
use crate::errors::ShadowBidError;
use crate::events::AuctionSettled;
use crate::state::{Auction, AuctionStatus};
use crate::utils::validation::require_ready_for_settlement;

#[derive(Accounts)]
pub struct SettleAuction<'info> {
    #[account(mut)]
    pub seller: Signer<'info>,

    #[account(
        mut,
        seeds = [AUCTION_SEED, seller.key().as_ref(), auction.asset_mint.as_ref()],
        bump = auction.bump,
        has_one = seller @ ShadowBidError::Unauthorized
    )]
    pub auction: Account<'info, Auction>,
}

pub fn handler(ctx: Context<SettleAuction>) -> Result<()> {
    let auction = &mut ctx.accounts.auction;

    require_ready_for_settlement(
        auction.status,
        auction.result_finalized,
        auction.settled,
    )?;

    auction.settled = true;
    auction.status = AuctionStatus::Settled;

    emit!(AuctionSettled {
        auction: auction.key(),
        winner: auction.winning_bidder,
        seller: auction.seller,
        amount: auction.winning_amount,
    });

    Ok(())
}