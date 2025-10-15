use anchor_lang::prelude::*;

declare_id!("AB2QojhHf1sYqwi67sk9QQhDvGhCtWnyutoP8UqQ5U6y");

// #[program]
pub mod escrowsolana {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
