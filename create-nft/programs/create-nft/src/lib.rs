// Import required dependencies
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{mint_to, Mint, MintTo, Token, TokenAccount},
};
use mpl_token_metadata::{
    instructions::{
        CreateMetadataAccountV3Cpi, CreateMetadataAccountV3CpiAccounts,
        CreateMetadataAccountV3InstructionArgs,
    },
    types::DataV2,
};

// Placeholder program ID - replace with your actual program ID after `anchor build`
declare_id!("11111111111111111111111111111111");

#[program]
pub mod create_nft {
    use super::*;

    /// Creates an NFT by:
    /// 1. Initializing a mint account with 0 decimals
    /// 2. Minting exactly 1 token to the creator's associated token account
    /// 3. Creating metadata for the NFT via Metaplex Token Metadata program
    pub fn create_nft(
        ctx: Context<CreateNFT>,
        name: String,
        symbol: String,
        uri: String,
    ) -> Result<()> {
        // -----------------------------------------------------------
        // Step 1: Mint exactly 1 token
        // -----------------------------------------------------------
        // The mint account was already initialized by Anchor's `init`
        // constraint with 0 decimals. Now we mint a single token to
        // the creator's associated token account.
        msg!("Minting 1 token to the creator's token account...");

        let cpi_accounts = MintTo {
            mint: ctx.accounts.mint.to_account_info(),
            to: ctx.accounts.token_account.to_account_info(),
            authority: ctx.accounts.payer.to_account_info(),
        };

        let cpi_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
        );

        // Mint exactly 1 token (amount = 1 because decimals = 0)
        mint_to(cpi_ctx, 1)?;

        msg!("Token minted successfully!");

        // -----------------------------------------------------------
        // Step 2: Create the NFT metadata via Metaplex
        // -----------------------------------------------------------
        // The Token Metadata program stores the NFT's name, symbol,
        // and URI (pointing to off-chain JSON with image, attributes, etc.)
        msg!("Creating metadata account...");

        // Build the CPI call to the Token Metadata program
        let metadata_cpi = CreateMetadataAccountV3Cpi::new(
            &ctx.accounts.token_metadata_program.to_account_info(),
            CreateMetadataAccountV3CpiAccounts {
                metadata: &ctx.accounts.metadata_account.to_account_info(),
                mint: &ctx.accounts.mint.to_account_info(),
                mint_authority: &ctx.accounts.payer.to_account_info(),
                payer: &ctx.accounts.payer.to_account_info(),
                update_authority: (&ctx.accounts.payer.to_account_info(), true),
                system_program: &ctx.accounts.system_program.to_account_info(),
                rent: Some(&ctx.accounts.rent.to_account_info()),
            },
            CreateMetadataAccountV3InstructionArgs {
                data: DataV2 {
                    name,
                    symbol,
                    uri,
                    // No seller fee or creators for this basic example
                    seller_fee_basis_points: 0,
                    creators: None,
                    collection: None,
                    uses: None,
                },
                // is_mutable: true allows future metadata updates
                is_mutable: true,
                collection_details: None,
            },
        );

        // Execute the CPI to create the metadata account
        metadata_cpi.invoke()?;

        msg!("NFT created successfully!");
        msg!("Mint: {}", ctx.accounts.mint.key());
        msg!("Metadata: {}", ctx.accounts.metadata_account.key());

        Ok(())
    }
}

// -----------------------------------------------------------
// Account validation for the create_nft instruction
// -----------------------------------------------------------
#[derive(Accounts)]
pub struct CreateNFT<'info> {
    /// The wallet that pays for account creation and becomes the NFT owner.
    #[account(mut)]
    pub payer: Signer<'info>,

    /// The mint account for the NFT.
    /// - 0 decimals: NFTs are indivisible
    /// - Authority set to payer so they can mint the token
    #[account(
        init,
        payer = payer,
        mint::decimals = 0,
        mint::authority = payer,
    )]
    pub mint: Account<'info, Mint>,

    /// The associated token account that will hold the NFT.
    /// Created automatically for the payer's wallet + this mint.
    #[account(
        init_if_needed,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = payer,
    )]
    pub token_account: Account<'info, TokenAccount>,

    /// The metadata account (PDA) derived by the Token Metadata program.
    /// We mark it as CHECK because it is created and validated by the
    /// Token Metadata program during the CPI call.
    /// CHECK: Validated by the Token Metadata program
    #[account(
        mut,
        seeds = [
            b"metadata",
            token_metadata_program.key().as_ref(),
            mint.key().as_ref(),
        ],
        bump,
        seeds::program = token_metadata_program.key(),
    )]
    pub metadata_account: UncheckedAccount<'info>,

    // Required programs
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub rent: Sysvar<'info, Rent>,

    /// The Metaplex Token Metadata program.
    /// CHECK: This is the Token Metadata program ID
    #[account(
        address = mpl_token_metadata::ID
    )]
    pub token_metadata_program: UncheckedAccount<'info>,
}
