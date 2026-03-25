use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct InitWinnerCompDef {}

pub fn handler(_ctx: Context<InitWinnerCompDef>) -> Result<()> {
    Ok(())
}