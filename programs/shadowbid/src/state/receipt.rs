use anchor_lang::prelude::*;

#[account]
pub struct BidReceipt {
    pub auction: Pubkey,
    pub bidder: Pubkey,
    pub escrow_payment_account: Pubkey,
    pub escrowed_amount: u64,
    pub ciphertext_hash: [u8; 32],
    pub ciphertext_len: u16,
    pub nonce: [u8; 16],
    pub ephemeral_pubkey: [u8; 32],
    pub submitted_at: i64,
    pub status: BidReceiptStatus,
    pub bump: u8,
}

impl BidReceipt {
    pub const SPACE: usize = 8
        + 32
        + 32
        + 32
        + 8
        + 32
        + 2
        + 16
        + 32
        + 8
        + 1
        + 1;
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum BidReceiptStatus {
    Active,
    Winning,
    Losing,
    Withdrawn,
}