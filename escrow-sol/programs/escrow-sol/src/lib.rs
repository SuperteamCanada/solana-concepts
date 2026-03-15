use anchor_lang::prelude::*;
use anchor_lang::system_program;

declare_id!("ZGaUJiLT5MbBTmyEDvNZQiBy7VUnBeCa6oX8jB8fLvk");

#[program]
pub mod escrow_sol {
    use super::*;

    pub fn initialize_escrow(ctx: Context<InitializeEscrow>, amount: u64) -> Result<()> {
        let escrow_account = &mut ctx.accounts.escrow_account;
        escrow_account.amount = amount;
        escrow_account.maker = *ctx.accounts.maker.key;

        // Transfer SOL from the maker to the escrow account
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.maker.to_account_info(),
                    to: ctx.accounts.escrow_account.to_account_info(),
                },
            ),
            amount,
        )?;
        Ok(())
    }

    pub fn accept_escrow(ctx: Context<AcceptEscrow>) -> Result<()> {
        let escrow_account = &ctx.accounts.escrow_account;

        // Transfer SOL from the escrow account to the taker
        **ctx
            .accounts
            .escrow_account
            .to_account_info()
            .try_borrow_mut_lamports()? -= escrow_account.amount;

        **ctx
        .accounts
        .taker
        .to_account_info()
        .try_borrow_mut_lamports()? += escrow_account.amount;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeEscrow<'info> {
    #[account(mut)]
    pub maker: Signer<'info>,

    #[account(
        init,
        payer = maker,
        space = 8 + EscrowAccount::INIT_SPACE,
        seeds = [b"escrow", maker.key().as_ref()],
        bump
    )]
    pub escrow_account: Account<'info, EscrowAccount>,

    pub system_program: Program<'info, System>
}

#[derive(Accounts)]
pub struct AcceptEscrow<'info> {
       /// CHECK: Verify that the address matches the maker in the escrow
       #[account(
        mut,
        address = escrow_account.maker
        )]
       pub maker: AccountInfo<'info>,

       #[account(
           mut,
           seeds = [b"escrow", escrow_account.maker.as_ref()],
           bump,
           close = maker
       )]
       pub escrow_account: Account<'info, EscrowAccount>,

       #[account(mut)]
       pub taker: Signer<'info>,

       pub system_program: Program<'info, System>
}

#[account]
#[derive(InitSpace)]
pub struct EscrowAccount {
    amount: u64,    // Amount in SOL lamports the maker will deposit
    maker: Pubkey,  // Maker's wallet
}
