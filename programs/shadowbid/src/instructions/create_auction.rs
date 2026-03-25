use anchor_lang::prelude::*;

use crate::constants::{AUCTION_SEED, ESCROW_AUTHORITY_SEED};
use crate::events::AuctionCreated;
use crate::state::{Auction, AuctionStatus, PlatformConfig};
use crate::utils::validation::validate_auction_time_range;

#[derive(Accounts)]
pub struct CreateAuction<'info> {
    #[account(mut)]
    pub seller: Signer<'info>,

    #[account(
        seeds = [crate::constants::CONFIG_SEED],
        bump = config.bump
    )]
    pub config: Account<'info, PlatformConfig>,

    /// CHECK: NFT mint or asset id for the auctioned item
    pub asset_mint: UncheckedAccount<'info>,

    /// CHECK: Seller token account or asset holding account
    pub asset_token_account: UncheckedAccount<'info>,

    #[account(
        init,
        payer = seller,
        space = Auction::SPACE,
        seeds = [AUCTION_SEED, seller.key().as_ref(), asset_mint.key().as_ref()],
        bump
    )]
    pub auction: Account<'info, Auction>,

    /// CHECK: PDA authority for escrow custody
    #[account(
        seeds = [ESCROW_AUTHORITY_SEED, auction.key().as_ref()],
        bump
    )]
    pub escrow_authority: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<CreateAuction>,
    currency_mint: Pubkey,
    reserve_price: u64,
    min_bid_increment: u64,
    start_time: i64,
    end_time: i64,
) -> Result<()> {
    validate_auction_time_range(start_time, end_time)?;

    let auction = &mut ctx.accounts.auction;

    auction.seller = ctx.accounts.seller.key();
    auction.asset_mint = ctx.accounts.asset_mint.key();
    auction.asset_token_account = ctx.accounts.asset_token_account.key();
    auction.escrow_authority = ctx.accounts.escrow_authority.key();
    auction.currency_mint = currency_mint;
    auction.reserve_price = reserve_price;
    auction.min_bid_increment = min_bid_increment;
    auction.start_time = start_time;
    auction.end_time = end_time;
    auction.status = AuctionStatus::Draft;
    auction.result_finalized = false;
    auction.settled = false;
    auction.winning_bidder = Pubkey::default();
    auction.winning_amount = 0;
    auction.computation_offset = 0;
    auction.bid_count = 0;
    auction.bump = ctx.bumps.auction;

    emit!(AuctionCreated {
        auction: auction.key(),
        seller: auction.seller,
        asset_mint: auction.asset_mint,
        start_time,
        end_time,
    });

    Ok(())
}