// Import required dependencies
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
};

// Declare the program ID
declare_id!("8HVZGqEij8joAH1h9SuzkcdKgtkpwc4cxKumm1GHERo");

#[program]
pub mod create_token {
    use super::*;

    // Initialize a new mint with a specified or default number of decimals
    pub fn initialize_mint(ctx: Context<InitializeMint>, decimals: Option<u8>) -> Result<()> {
        let decimals = decimals.unwrap_or(6);
        msg!(
            "Created mint with {} decimals: {:?}",
            decimals,
            ctx.accounts.mint.key()
        );
        Ok(())
    }

    // Mint new tokens and send them to a specified account
    pub fn mint_token(ctx: Context<MintToken>, amount: u64) -> Result<()> {
        // Prepare accounts for minting
        let mint_accounts = anchor_spl::token::MintTo {
            mint: ctx.accounts.mint.to_account_info(),
            to: ctx.accounts.token_account.to_account_info(),
            authority: ctx.accounts.mint_authority.to_account_info(),
        };

        // Create CPI context for the minting instruction
        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), mint_accounts);

        // Execute the minting instruction
        anchor_spl::token::mint_to(cpi_ctx, amount)?;

        msg!(
            "Minted {} tokens to {}",
            amount,
            ctx.accounts.token_account.key()
        );
        Ok(())
    }
}

// Account validation structure for mint initialization
#[derive(Accounts)]
#[instruction(decimals: Option<u8>)]
pub struct InitializeMint<'info> {
    // The mint account to initialize
    #[account(
        init,
        payer = payer,
        mint::decimals = decimals.unwrap_or(6),
        mint::authority = mint_authority,
    )]
    pub mint: Account<'info, Mint>,

    // Authority that can mint new tokens
    pub mint_authority: Signer<'info>,

    // Account that pays transaction fees
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}

// Account validation structure for token minting
#[derive(Accounts)]
pub struct MintToken<'info> {
    // Source mint account
    #[account(mut)]
    pub mint: Account<'info, Mint>,

    // Associated token account that will receive the tokens
    #[account(
        init_if_needed,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = token_owner,
    )]
    pub token_account: Account<'info, TokenAccount>,

    // Token account owner
    pub token_owner: SystemAccount<'info>,

    // Verify the mint authority is correct
    #[account(
        constraint = mint_authority.key() == mint.mint_authority.unwrap()
    )]
    pub mint_authority: Signer<'info>,

    // Account that pays transaction fees
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub rent: Sysvar<'info, Rent>,
}
