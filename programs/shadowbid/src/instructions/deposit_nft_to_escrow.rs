use anchor_lang::prelude::*;

use crate::constants::AUCTION_SEED;
use crate::errors::ShadowBidError;
use crate::events::NftDepositedToEscrow;
use crate::state::{Auction, AuctionStatus};
use crate::utils::validation::require_auction_draft;

#[derive(Accounts)]
pub struct DepositNftToEscrow<'info> {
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

pub fn handler(ctx: Context<DepositNftToEscrow>) -> Result<()> {
    let auction = &mut ctx.accounts.auction;

    require_auction_draft(auction.status)?;

    auction.status = AuctionStatus::Active;

    emit!(NftDepositedToEscrow {
        auction: auction.key(),
        asset_mint: auction.asset_mint,
        escrow_authority: auction.escrow_authority,
    });

    Ok(())
}