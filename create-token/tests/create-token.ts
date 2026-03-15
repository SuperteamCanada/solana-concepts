// Import required dependencies
import * as anchor from "@coral-xyz/anchor";
import { Keypair, LAMPORTS_PER_SOL } from "@solana/web3.js";
import { getAssociatedTokenAddress } from "@solana/spl-token";

// Import the program type
import { CreateToken } from "../target/types/create_token";

describe("create-token", () => {
  // Configure the Anchor provider from the environment
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  // Initialize the program and generate required keypairs
  const program = anchor.workspace.CreateToken as anchor.Program<CreateToken>;
  const mintKeypair = Keypair.generate();
  const mintAuthority = Keypair.generate();

  it("Creates a token mint and mints tokens", async () => {
    // Create a new mint with 6 decimals by default
    await program.methods
      .initializeMint(null)
      .accounts({
        mint: mintKeypair.publicKey,
        mintAuthority: mintAuthority.publicKey,
        payer: provider.wallet.publicKey,
      })
      .signers([mintKeypair, mintAuthority])
      .rpc();

    // Get the associated token account address
    const tokenAccount = await getAssociatedTokenAddress(
      mintKeypair.publicKey,
      provider.wallet.publicKey
    );

    // Mint 100 tokens and send them to the account
    await program.methods
      .mintToken(new anchor.BN(100 * LAMPORTS_PER_SOL))
      .accountsPartial({
        mint: mintKeypair.publicKey,
        tokenAccount: tokenAccount,
        tokenOwner: provider.wallet.publicKey,
        mintAuthority: mintAuthority.publicKey,
        payer: provider.wallet.publicKey,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
        associatedTokenProgram: anchor.utils.token.ASSOCIATED_PROGRAM_ID,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
      })
      .signers([mintAuthority])
      .rpc();

    // Display creation and minting information
    console.log("Mint created:", mintKeypair.publicKey.toString());
    console.log("Tokens sent to:", tokenAccount.toString());
  });
});
