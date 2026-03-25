use anchor_lang::prelude::*;

declare_id!("3wBHzm6uTCpaHN4ncvXKSPfCaqEMLff7ZNKcEemyMeuP");

pub mod instructions;
pub mod state;
pub mod constants;
pub mod errors;
pub mod events;
pub mod utils;

use instructions::*;

#[program]
pub mod shadowbid {
    use super::*;

    pub fn init_config(
        ctx: Context<InitConfig>,
        treasury: Pubkey,
        mxe_program_id: Pubkey,
        winner_comp_def: Pubkey,
    ) -> Result<()> {
        init_config::handler(ctx, treasury, mxe_program_id, winner_comp_def)
    }

    pub fn create_auction(
        ctx: Context<CreateAuction>,
        currency_mint: Pubkey,
        reserve_price: u64,
        min_bid_increment: u64,
        start_time: i64,
        end_time: i64,
    ) -> Result<()> {
        create_auction::handler(
            ctx,
            currency_mint,
            reserve_price,
            min_bid_increment,
            start_time,
            end_time,
        )
    }

    pub fn deposit_nft_to_escrow(ctx: Context<DepositNftToEscrow>) -> Result<()> {
        deposit_nft_to_escrow::handler(ctx)
    }

    pub fn submit_bid_reference(
        ctx: Context<SubmitBidReference>,
        escrowed_amount: u64,
        ciphertext_hash: [u8; 32],
        ciphertext_len: u16,
        nonce: [u8; 16],
        ephemeral_pubkey: [u8; 32],
    ) -> Result<()> {
        submit_bid_reference::handler(
            ctx,
            escrowed_amount,
            ciphertext_hash,
            ciphertext_len,
            nonce,
            ephemeral_pubkey,
        )
    }

    pub fn close_auction(ctx: Context<CloseAuction>) -> Result<()> {
        close_auction::handler(ctx)
    }

    pub fn init_winner_comp_def(ctx: Context<InitWinnerCompDef>) -> Result<()> {
        init_winner_comp_def::handler(ctx)
    }

    pub fn finalize_winner_callback(
        ctx: Context<FinalizeWinnerCallback>,
        winning_bidder: Pubkey,
        winning_amount: u64,
        computation_offset: u64,
    ) -> Result<()> {
        finalize_winner_callback::handler(
            ctx,
            winning_bidder,
            winning_amount,
            computation_offset,
        )
    }

    pub fn mark_bid_receipt_outcome(ctx: Context<MarkBidReceiptOutcome>) -> Result<()> {
        mark_bid_receipt_outcome::handler(ctx)
    }

    pub fn settle_auction(ctx: Context<SettleAuction>) -> Result<()> {
        settle_auction::handler(ctx)
    }

    pub fn withdraw_losing_bid(ctx: Context<WithdrawLosingBid>) -> Result<()> {
        withdraw_losing_bid::handler(ctx)
    }
}