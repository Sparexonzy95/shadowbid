use anchor_lang::prelude::*;

use crate::constants::{AUCTION_SEED, CONFIG_SEED};
use crate::errors::ShadowBidError;
use crate::events::AuctionFinalized;
use crate::state::{Auction, AuctionStatus, PlatformConfig};
use crate::utils::validation::require_pending_finalization;

#[derive(Accounts)]
pub struct FinalizeWinnerCallback<'info> {
    pub callback_authority: Signer<'info>,

    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump
    )]
    pub config: Account<'info, PlatformConfig>,

    #[account(
        mut,
        seeds = [AUCTION_SEED, auction.seller.as_ref(), auction.asset_mint.as_ref()],
        bump = auction.bump
    )]
    pub auction: Account<'info, Auction>,
}

pub fn handler(
    ctx: Context<FinalizeWinnerCallback>,
    winning_bidder: Pubkey,
    winning_amount: u64,
    computation_offset: u64,
) -> Result<()> {
    let config = &ctx.accounts.config;
    let auction = &mut ctx.accounts.auction;

    require_keys_eq!(
        ctx.accounts.callback_authority.key(),
        config.authority,
        ShadowBidError::InvalidCallbackAuthority
    );

    require_pending_finalization(auction.status, auction.result_finalized)?;

    auction.winning_bidder = winning_bidder;
    auction.winning_amount = winning_amount;
    auction.computation_offset = computation_offset;
    auction.result_finalized = true;
    auction.status = AuctionStatus::ResultFinalized;

    emit!(AuctionFinalized {
        auction: auction.key(),
        winner: winning_bidder,
        amount: winning_amount,
    });

    Ok(())
}