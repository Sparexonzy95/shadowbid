use anchor_lang::prelude::*;

#[event]
pub struct ConfigInitialized {
    pub authority: Pubkey,
    pub mxe_program_id: Pubkey,
    pub winner_comp_def: Pubkey,
}

#[event]
pub struct AuctionCreated {
    pub auction: Pubkey,
    pub seller: Pubkey,
    pub asset_mint: Pubkey,
    pub start_time: i64,
    pub end_time: i64,
}

#[event]
pub struct NftDepositedToEscrow {
    pub auction: Pubkey,
    pub asset_mint: Pubkey,
    pub escrow_authority: Pubkey,
}

#[event]
pub struct BidReferenceSubmitted {
    pub auction: Pubkey,
    pub bidder: Pubkey,
    pub submitted_at: i64,
    pub bid_count: u32,
    pub escrowed_amount: u64,
}

#[event]
pub struct AuctionClosed {
    pub auction: Pubkey,
    pub closed_at: i64,
}

#[event]
pub struct AuctionFinalized {
    pub auction: Pubkey,
    pub winner: Pubkey,
    pub amount: u64,
}

#[event]
pub struct LosingBidWithdrawn {
    pub auction: Pubkey,
    pub bidder: Pubkey,
    pub amount: u64,
}

#[event]
pub struct AuctionSettled {
    pub auction: Pubkey,
    pub winner: Pubkey,
    pub seller: Pubkey,
    pub amount: u64,
}