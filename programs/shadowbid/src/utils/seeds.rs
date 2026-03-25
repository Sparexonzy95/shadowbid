use anchor_lang::prelude::*;

use crate::constants::{
    AUCTION_SEED, BID_RECEIPT_SEED, CONFIG_SEED, ESCROW_AUTHORITY_SEED,
};

pub fn config_seeds() -> [&'static [u8]; 1] {
    [CONFIG_SEED]
}

pub fn auction_seeds<'a>(seller: &'a Pubkey, asset_mint: &'a Pubkey) -> [&'a [u8]; 3] {
    [AUCTION_SEED, seller.as_ref(), asset_mint.as_ref()]
}

pub fn bid_receipt_seeds<'a>(auction: &'a Pubkey, bidder: &'a Pubkey) -> [&'a [u8]; 3] {
    [BID_RECEIPT_SEED, auction.as_ref(), bidder.as_ref()]
}

pub fn escrow_authority_seeds<'a>(auction: &'a Pubkey) -> [&'a [u8]; 2] {
    [ESCROW_AUTHORITY_SEED, auction.as_ref()]
}