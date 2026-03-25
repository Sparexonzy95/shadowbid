use anchor_lang::prelude::*;

#[account]
pub struct PlatformConfig {
    pub authority: Pubkey,
    pub treasury: Pubkey,
    pub mxe_program_id: Pubkey,
    pub winner_comp_def: Pubkey,
    pub bump: u8,
}

impl PlatformConfig {
    pub const SPACE: usize = 8  // discriminator
        + 32 // authority
        + 32 // treasury
        + 32 // mxe_program_id
        + 32 // winner_comp_def
        + 1; // bump
}

#[account]
pub struct Auction {
    pub seller: Pubkey,
    pub asset_mint: Pubkey,
    pub asset_token_account: Pubkey,
    pub escrow_authority: Pubkey,
    pub currency_mint: Pubkey,
    pub reserve_price: u64,
    pub min_bid_increment: u64,
    pub start_time: i64,
    pub end_time: i64,
    pub status: AuctionStatus,
    pub result_finalized: bool,
    pub settled: bool,
    pub winning_bidder: Pubkey,
    pub winning_amount: u64,
    pub computation_offset: u64,
    pub bid_count: u32,
    pub bump: u8,
}

impl Auction {
    pub const SPACE: usize = 8  // discriminator
        + 32 // seller
        + 32 // asset_mint
        + 32 // asset_token_account
        + 32 // escrow_authority
        + 32 // currency_mint
        + 8  // reserve_price
        + 8  // min_bid_increment
        + 8  // start_time
        + 8  // end_time
        + 1  // status
        + 1  // result_finalized
        + 1  // settled
        + 32 // winning_bidder
        + 8  // winning_amount
        + 8  // computation_offset
        + 4  // bid_count
        + 1; // bump
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum AuctionStatus {
    Draft,
    Active,
    ClosedPendingComputation,
    ResultFinalized,
    Settled,
    Cancelled,
}