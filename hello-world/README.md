# Hello World -- Your First Solana Program

This is the simplest possible Anchor program. It deploys to the Solana blockchain and logs a greeting. That's it. If you can build and test this, your environment is set up and you're ready to go.

## What the Code Does

Open `programs/hello-world/src/lib.rs`. Here's what each piece means:

### `declare_id!("98bq...")`

Every Solana program has a unique address (a public key). `declare_id!` hardcodes that address into your program so the runtime can verify it was deployed to the right place. Anchor generates this for you when you run `anchor keys list`.

### `#[program]`

This attribute marks the module that contains your program's instruction handlers -- the functions clients can call. Think of it as your program's public API.

### `pub fn initialize(ctx: Context<Initialize>) -> Result<()>`

This is an instruction handler. Every handler receives a `Context<T>` where `T` is an accounts struct that defines which accounts the instruction expects. Here, `Initialize` is empty because this instruction doesn't read or write any account data.

### `msg!("Greetings from: {:?}", ctx.program_id)`

`msg!` logs a message to the program output. You'll see it in your terminal when running tests, and in transaction logs on-chain. It's the Solana equivalent of `console.log`.

### `#[derive(Accounts)] pub struct Initialize {}`

This struct declares the accounts your instruction needs. Anchor uses it to automatically validate and deserialize accounts passed by the client. An empty struct means no accounts are required -- the simplest case.

## Build and Test

Make sure you have [Anchor](https://www.anchor-lang.com/docs/installation), Solana CLI, and Node.js installed. Then:

```bash
anchor build        # Compile the program
anchor test         # Build, start a local validator, deploy, and run tests
anchor deploy       # Deploy to your configured cluster (optional)
```

## What to Expect

When you run `anchor test`, you should see output like:

```
hello-world
Your transaction signature 4Hk7...xyz
    ✓ Is initialized!

1 passing
```

That transaction signature is proof your program executed on the local validator. The `msg!` output will appear in the validator logs.

## Next Steps

This program doesn't store any data -- it just logs. Head to the [counter](../counter/) project to learn how to read and write on-chain account data with Anchor.
