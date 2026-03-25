use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq, Eq)]
pub struct EncryptedBidMeta {
    pub ciphertext_hash: [u8; 32],
    pub ciphertext_len: u16,
    pub nonce: [u8; 16],
    pub ephemeral_pubkey: [u8; 32],
}