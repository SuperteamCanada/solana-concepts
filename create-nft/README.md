# Create NFT Program

This Solana program creates an NFT (Non-Fungible Token) with on-chain metadata using Anchor and the Metaplex Token Metadata program.

## How NFTs Work on Solana

On Solana, an NFT is simply an SPL Token with specific properties:

1. **0 decimals** - The token is indivisible (you cannot own 0.5 of an NFT).
2. **Supply of 1** - Only one token is ever minted, making it unique.
3. **Metadata via Metaplex** - The Token Metadata program stores the NFT's name, symbol, and a URI pointing to off-chain JSON (which contains the image, attributes, description, etc.).

The mint account defines the token, and a metadata PDA (Program Derived Address) created by the Token Metadata program stores the human-readable information.

## Prerequisites

- [Rust](https://rustup.rs/)
- [Solana CLI](https://solana.com/docs/intro/installation)
- [Anchor 0.32.1](https://www.anchor-lang.com/)
- [Node.js](https://nodejs.org/)
- [Yarn](https://yarnpkg.com/)

## Installation

1. Navigate to the project directory:
```bash
cd create-nft
```

2. Install dependencies:
```bash
yarn install
```

3. Build the program:
```bash
anchor build
```

4. After building, update the program ID. Get your program ID with:
```bash
anchor keys list
```

Then update `declare_id!` in `programs/create-nft/src/lib.rs` and `Anchor.toml` with the output.

## Program Structure

The program contains a single instruction:

### `create_nft`

This instruction performs three operations in a single transaction:

1. **Initializes a mint** with 0 decimals (Anchor handles this via the `init` constraint).
2. **Mints 1 token** to the creator's associated token account via CPI to the SPL Token program.
3. **Creates metadata** by making a CPI call to the Metaplex Token Metadata program with the NFT's name, symbol, and URI.

#### Accounts Required

| Account | Description |
|---------|-------------|
| `payer` | Wallet that pays for creation and owns the NFT |
| `mint` | New mint account (keypair, 0 decimals) |
| `token_account` | Associated token account for the payer |
| `metadata_account` | PDA for Token Metadata program |
| `token_metadata_program` | Metaplex Token Metadata program |
| `system_program` | System program |
| `token_program` | SPL Token program |
| `associated_token_program` | Associated Token Account program |
| `rent` | Rent sysvar |

## Usage

### Run Tests

```bash
anchor test
```

This will start a local validator, deploy the program, and run the test suite. The test creates an NFT and verifies it has 0 decimals and a supply of 1.

### Deploy to Localnet

1. Start a local validator:
```bash
solana-test-validator
```

2. Deploy the program:
```bash
anchor deploy
```

### Deploy to Devnet

1. Configure Solana CLI for devnet:
```bash
solana config set --url devnet
```

2. Update `Anchor.toml`:
```toml
[provider]
cluster = "Devnet"
```

3. Airdrop SOL for deployment:
```bash
solana airdrop 2
```

4. Deploy:
```bash
anchor deploy
```

## Code Walkthrough

The key logic lives in `programs/create-nft/src/lib.rs`:

```rust
// 1. Anchor initializes the mint with 0 decimals via the #[account] constraint
// 2. We mint exactly 1 token to make it an NFT
mint_to(cpi_ctx, 1)?;

// 3. We create metadata via CPI to the Token Metadata program
CreateMetadataAccountV3Cpi::new(
    &ctx.accounts.token_metadata_program,
    CreateMetadataAccountV3CpiAccounts { ... },
    CreateMetadataAccountV3InstructionArgs {
        data: DataV2 { name, symbol, uri, ... },
        is_mutable: true,
        ...
    },
).invoke()?;
```

The metadata URI should point to a JSON file following the [Metaplex Token Standard](https://developers.metaplex.com/token-metadata/token-standard), which includes the image URL, description, and attributes.

## Tests

The test in `tests/create-nft.ts` verifies:

- The NFT is created without errors
- The mint has exactly 0 decimals
- The total supply is exactly 1

## License

This project is licensed under the [MIT](LICENSE) license.
