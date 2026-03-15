use anchor_lang::prelude::*;

declare_id!("3TTcv28paq43s4vgKHLCVZeqKUdxvtCggEQajJ3wjxVd");

#[program]
pub mod counter {
    use super::*;

    // Initialize a new counter to zero
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.count = 0;
        msg!("Counter initialized with value: {}", counter.count);
        Ok(())
    }

    // Increment the counter by 1
    pub fn increment(ctx: Context<Update>) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.count = counter.count.checked_add(1).unwrap();
        msg!("Counter incremented to: {}", counter.count);
        Ok(())
    }

    // Decrement the counter by 1
    pub fn decrement(ctx: Context<Update>) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.count = counter.count.checked_sub(1).unwrap();
        msg!("Counter decremented to: {}", counter.count);
        Ok(())
    }
}

// Account initialization structure
#[derive(Accounts)]
pub struct Initialize<'info> {
    // The counter account to initialize
    #[account(init, payer = user, space = 8 + Counter::INIT_SPACE)]
    pub counter: Account<'info, Counter>,
    // The user who pays for account creation
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

// Counter update structure
#[derive(Accounts)]
pub struct Update<'info> {
    // The counter account to modify
    #[account(mut)]
    pub counter: Account<'info, Counter>,
}

// Counter data structure
#[account]
#[derive(InitSpace)]
pub struct Counter {
    pub count: i64,
}
