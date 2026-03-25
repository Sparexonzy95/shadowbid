use anchor_lang::prelude::*;

#[error_code]
pub enum ShadowBidError {
    #[msg("Invalid auction time range")]
    InvalidAuctionTimeRange,

    #[msg("Auction has not started yet")]
    AuctionNotStarted,

    #[msg("Auction has already ended")]
    AuctionEnded,

    #[msg("Auction is not active")]
    AuctionNotActive,

    #[msg("Auction is not in draft state")]
    AuctionNotDraft,

    #[msg("Auction is already finalized")]
    AuctionAlreadyFinalized,

    #[msg("Auction cannot be closed before end time")]
    AuctionCloseTooEarly,

    #[msg("Auction is not ready for winner finalization")]
    AuctionNotPendingFinalization,

    #[msg("Auction is not ready for settlement")]
    AuctionNotReadyForSettlement,

    #[msg("Bid receipt is not active")]
    BidReceiptNotActive,

    #[msg("Bid receipt is not losing")]
    BidReceiptNotLosing,

    #[msg("Bid receipt is already withdrawn")]
    BidAlreadyWithdrawn,

    #[msg("Winning bidder cannot withdraw losing funds")]
    WinningBidCannotWithdraw,

    #[msg("Invalid callback authority")]
    InvalidCallbackAuthority,

    #[msg("Unauthorized action")]
    Unauthorized,

    #[msg("Bump not found")]
    BumpNotFound,
}