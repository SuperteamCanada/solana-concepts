# Solana Counter Program

A simple Solana program that implements a counter with increment and decrement functions using the [Anchor](https://www.anchor-lang.com/) framework.

## Features

The program allows you to:
- Initialize a new counter to 0
- Increment the counter (+1)
- Decrement the counter (-1)

## Program Structure

### Instructions

```rust
// Initialize a new counter
initialize(ctx: Context<Initialize>) -> Result<()>

// Increment the counter by 1
increment(ctx: Context<Update>) -> Result<()>

// Decrement the counter by 1
decrement(ctx: Context<Update>) -> Result<()>
```

### Accounts

```rust
// Counter account structure — uses InitSpace for automatic size calculation
#[account]
#[derive(InitSpace)]
pub struct Counter {
    pub count: i64,
}
```

## Tests

The program includes tests that verify:
- Initializing a new counter
- Incrementing the counter
- Decrementing the counter

To run the tests:

```bash
anchor test
```

## Usage

1. Build the program:
```bash
anchor build
```

2. Deploy the program:
```bash
anchor deploy
```

3. Interact with the program using the available instructions:
```typescript
// Initialization example
await program.methods
  .initialize()
  .accountsPartial({
    counter: counterKeypair.publicKey,
    user: provider.wallet.publicKey,
  })
  .signers([counterKeypair])
  .rpc();

// Increment example
await program.methods
  .increment()
  .accounts({
    counter: counterKeypair.publicKey,
  })
  .rpc();
```

## Prerequisites

- [Solana CLI & Anchor](https://solana.com/docs/intro/installation)
- Node.js (v18+) and pnpm
- Rust

## License

This project is licensed under the MIT license.
