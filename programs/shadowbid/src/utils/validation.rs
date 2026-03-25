use anchor_lang::prelude::*;

use crate::errors::ShadowBidError;
use crate::state::{AuctionStatus, BidReceiptStatus};

pub fn validate_auction_time_range(start_time: i64, end_time: i64) -> Result<()> {
    require!(end_time > start_time, ShadowBidError::InvalidAuctionTimeRange);
    Ok(())
}

pub fn require_auction_draft(status: AuctionStatus) -> Result<()> {
    require!(status == AuctionStatus::Draft, ShadowBidError::AuctionNotDraft);
    Ok(())
}

pub fn require_auction_active(status: AuctionStatus) -> Result<()> {
    require!(status == AuctionStatus::Active, ShadowBidError::AuctionNotActive);
    Ok(())
}

pub fn require_auction_bidding_window(
    status: AuctionStatus,
    now_ts: i64,
    start_time: i64,
    end_time: i64,
) -> Result<()> {
    require!(status == AuctionStatus::Active, ShadowBidError::AuctionNotActive);
    require!(now_ts >= start_time, ShadowBidError::AuctionNotStarted);
    require!(now_ts < end_time, ShadowBidError::AuctionEnded);
    Ok(())
}

pub fn require_can_close_auction(
    status: AuctionStatus,
    now_ts: i64,
    end_time: i64,
) -> Result<()> {
    require!(status == AuctionStatus::Active, ShadowBidError::AuctionNotActive);
    require!(now_ts >= end_time, ShadowBidError::AuctionCloseTooEarly);
    Ok(())
}

pub fn require_pending_finalization(status: AuctionStatus, result_finalized: bool) -> Result<()> {
    require!(
        status == AuctionStatus::ClosedPendingComputation,
        ShadowBidError::AuctionNotPendingFinalization
    );
    require!(!result_finalized, ShadowBidError::AuctionAlreadyFinalized);
    Ok(())
}

pub fn require_ready_for_settlement(
    status: AuctionStatus,
    result_finalized: bool,
    settled: bool,
) -> Result<()> {
    require!(
        status == AuctionStatus::ResultFinalized,
        ShadowBidError::AuctionNotReadyForSettlement
    );
    require!(result_finalized, ShadowBidError::AuctionNotReadyForSettlement);
    require!(!settled, ShadowBidError::AuctionAlreadyFinalized);
    Ok(())
}

pub fn require_losing_receipt(status: BidReceiptStatus) -> Result<()> {
    require!(status == BidReceiptStatus::Losing, ShadowBidError::BidReceiptNotLosing);
    Ok(())
}

pub fn require_active_receipt(status: BidReceiptStatus) -> Result<()> {
    require!(status == BidReceiptStatus::Active, ShadowBidError::BidReceiptNotActive);
    Ok(())
}