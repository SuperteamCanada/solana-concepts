# Create Token Program

This Solana program lets you create and manage custom tokens on the Solana blockchain.

## Features

- Create a new token (mint)
- Configurable number of decimals (default: 6)
- Mint new tokens
- Associated token account management

## Prerequisites

- [Rust](https://rustup.rs/)
- [Solana CLI](https://solana.com/docs/intro/installation)
- [Anchor](https://www.anchor-lang.com/)
- [Node.js](https://nodejs.org/)

## Installation

1. Clone the repository:
```bash
git clone <your-repo>
cd create-token
```

2. Install dependencies:
```bash
yarn install
```

3. Build the program:
```bash
anchor build
```

## Program Structure

The program contains two main instructions:

1. `initialize_mint`: Creates a new token with a configurable number of decimals
2. `mint_token`: Mints new tokens and sends them to a specified account

## Usage

### Deployment

1. Start a local Solana node:
```bash
solana-test-validator
```

2. Deploy the program:
```bash
anchor deploy
```

### Example Usage

```typescript
// Create a new token
const mintKeypair = Keypair.generate();
const mintAuthority = Keypair.generate();

// Initialize the mint
await program.methods
  .initializeMint(null) // null to use the default 6 decimals
  .accounts({
    mint: mintKeypair.publicKey,
    mintAuthority: mintAuthority.publicKey,
    payer: yourWallet.publicKey,
  })
  .signers([mintKeypair, mintAuthority])
  .rpc();

// Create the associated token account
const tokenAccount = await getAssociatedTokenAddress(
  mintKeypair.publicKey,
  recipientWallet.publicKey
);

// Mint tokens
await program.methods
  .mintToken(new anchor.BN(100 * LAMPORTS_PER_SOL))
  .accountsPartial({
    mint: mintKeypair.publicKey,
    tokenAccount: tokenAccount,
    tokenOwner: recipientWallet.publicKey,
    mintAuthority: mintAuthority.publicKey,
  });
```

## Tests

To run the tests:
```bash
anchor test
```

## Security

- Make sure to properly manage the mint authority keys
- Always verify permissions before performing mint operations
- Use associated token accounts for user security

## License

This project is licensed under the [MIT](LICENSE) license.
