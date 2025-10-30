use anchor_lang::prelude::*;

declare_id!("24qwa8hQwG1VWDqiUG6FpYXMnbn7MeX9hr7HjVhuVVox");

#[program]
pub mod anchor_escrow_contract {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
