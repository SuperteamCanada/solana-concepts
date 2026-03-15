// Import required dependencies
import * as anchor from "@coral-xyz/anchor";
import { Keypair, PublicKey } from "@solana/web3.js";
import { getAssociatedTokenAddress, getMint } from "@solana/spl-token";
import { assert } from "chai";

// Import the program type
import { CreateNft } from "../target/types/create_nft";

// The Token Metadata program ID from Metaplex
const TOKEN_METADATA_PROGRAM_ID = new PublicKey(
  "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"
);

describe("create-nft", () => {
  // Configure the Anchor provider from the environment
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  // Initialize the program and generate a keypair for the NFT mint
  const program = anchor.workspace.CreateNft as anchor.Program<CreateNft>;
  const mintKeypair = Keypair.generate();

  // NFT metadata values
  const nftName = "Solana Bootcamp NFT";
  const nftSymbol = "BOOT";
  const nftUri =
    "https://raw.githubusercontent.com/solana-developers/program-examples/main/tokens/tokens/.assets/nft.json";

  it("Creates an NFT with metadata", async () => {
    // Derive the metadata account PDA using the same seeds as the program
    const [metadataAccount] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("metadata"),
        TOKEN_METADATA_PROGRAM_ID.toBuffer(),
        mintKeypair.publicKey.toBuffer(),
      ],
      TOKEN_METADATA_PROGRAM_ID
    );

    // Derive the associated token account for the payer
    const tokenAccount = await getAssociatedTokenAddress(
      mintKeypair.publicKey,
      provider.wallet.publicKey
    );

    // Call the create_nft instruction
    const tx = await program.methods
      .createNft(nftName, nftSymbol, nftUri)
      .accountsPartial({
        payer: provider.wallet.publicKey,
        mint: mintKeypair.publicKey,
        tokenAccount: tokenAccount,
        metadataAccount: metadataAccount,
        tokenMetadataProgram: TOKEN_METADATA_PROGRAM_ID,
      })
      .signers([mintKeypair])
      .rpc();

    console.log("Transaction signature:", tx);
    console.log("Mint address:", mintKeypair.publicKey.toString());
    console.log("Metadata account:", metadataAccount.toString());
    console.log("Token account:", tokenAccount.toString());

    // Fetch the mint account and verify its properties
    const mintInfo = await getMint(
      provider.connection,
      mintKeypair.publicKey
    );

    // NFTs must have 0 decimals (they are indivisible)
    assert.equal(mintInfo.decimals, 0, "Decimals should be 0 for an NFT");

    // NFTs must have a supply of exactly 1
    assert.equal(
      mintInfo.supply.toString(),
      "1",
      "Supply should be 1 for an NFT"
    );

    console.log("NFT created successfully!");
    console.log(`  Name: ${nftName}`);
    console.log(`  Symbol: ${nftSymbol}`);
    console.log(`  Decimals: ${mintInfo.decimals}`);
    console.log(`  Supply: ${mintInfo.supply.toString()}`);
  });
});
