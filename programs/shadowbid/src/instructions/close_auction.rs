use anchor_lang::prelude::*;

use crate::constants::AUCTION_SEED;
use crate::errors::ShadowBidError;
use crate::events::AuctionClosed;
use crate::state::{Auction, AuctionStatus};
use crate::utils::time::now_ts;
use crate::utils::validation::require_can_close_auction;

#[derive(Accounts)]
pub struct CloseAuction<'info> {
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

pub fn handler(ctx: Context<CloseAuction>) -> Result<()> {
    let now = now_ts()?;
    let auction = &mut ctx.accounts.auction;

    require_can_close_auction(auction.status, now, auction.end_time)?;

    auction.status = AuctionStatus::ClosedPendingComputation;
    auction.computation_offset = 0;

    emit!(AuctionClosed {
        auction: auction.key(),
        closed_at: now,
    });

    Ok(())
}