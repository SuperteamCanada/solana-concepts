# Frontend App

### Generate your project directory
```bash
npx create-solana-dapp@latest
```
- Choose a template (recommended: **Kit** category for new projects)
- Choose between Next.js and React Vite

## Key Libraries

### Program Interaction
- `@coral-xyz/anchor` — The Anchor framework for building and interacting with Solana programs
- `@solana/kit` — The current Solana client SDK (modular, tree-shakeable, replaces `@solana/web3.js` 1.x)
- `gill` — Convenience layer on top of `@solana/kit` with quality-of-life helpers
- `@solana/spl-token` — SPL library for managing tokens (minting, transferring, managing SPL tokens)

### Wallet Integration
- `@solana/react-hooks` — React hooks for Solana wallet integration (used with `@solana/kit`)

> **Note:** Older projects may use `@solana/wallet-adapter-react` and `@solana/wallet-adapter-react-ui`. These still work but new projects should prefer the Kit-based approach with `@solana/react-hooks`.

### Legacy Wallet Integration (still functional)
- `@solana/wallet-adapter-base` — Base utilities for building wallet adapters
- `@solana/wallet-adapter-react` — React hooks for integrating Solana wallets
- `@solana/wallet-adapter-react-ui` — Pre-built UI components for connecting and managing wallets

## Wallet Integration Code (Legacy Pattern)
*solana-provider.tsx*
```tsx
<ConnectionProvider endpoint={endpoint}>
    <WalletProvider wallets={[]} onError={onError} autoConnect={true}>
        <WalletModalProvider>{children}</WalletModalProvider>
    </WalletProvider>
</ConnectionProvider>
```

*layout.tsx*
```tsx
<ReactQueryProvider>
    <ClusterProvider>
        <SolanaProvider>
            <UiLayout links={links}>{children}</UiLayout>
        </SolanaProvider>
    </ClusterProvider>
</ReactQueryProvider>
```

## Interacting with the Solana Blockchain via RPC

An RPC allows you to interact with the Solana blockchain by sending requests to a remote node. There are both free and paid services such as Helius, Quicknode, and Triton.

📌 Full list of Solana RPC methods: [See the official documentation](https://solana.com/docs/rpc/http)

💡 Usage examples: All implementations of these methods are available in the `account-data-access.tsx` file of the counter-dapp project.

### Using `@solana/kit` (recommended for new projects)

#### Get a user's SOL balance
```tsx
import { createSolanaRpc, address, lamports } from '@solana/kit';

const rpc = createSolanaRpc("https://api.mainnet-beta.solana.com");
const publicKey = address("oQPnhXAbLbMuKHESaGrbXT17CyvWCpLyERSJA9HCYd7");

async function getBalance() {
  const balance = await rpc.getBalance(publicKey).send();
  console.log(`Balance: ${Number(balance.value) / 1e9} SOL`);
}
```

#### Using `gill` (convenience wrapper)
```tsx
import { createSolanaClient } from "gill";

const { rpc } = createSolanaClient({ urlOrMoniker: "mainnet" });

async function getBalance() {
  const balance = await rpc.getBalance(publicKey).send();
  console.log(`Balance: ${Number(balance.value) / 1e9} SOL`);
}
```

### Using `@solana/web3.js` 1.x (legacy, still works)

#### Get a user's SOL balance (getBalance)
```tsx
import { Connection, PublicKey, LAMPORTS_PER_SOL } from '@solana/web3.js';

const connection = new Connection("https://api.mainnet-beta.solana.com");
const publicKey = new PublicKey("oQPnhXAbLbMuKHESaGrbXT17CyvWCpLyERSJA9HCYd7");

async function getBalance() {
  const balance = await connection.getBalance(publicKey);
  console.log(`Balance: ${balance / LAMPORTS_PER_SOL} SOL`);
}
```

#### View a user's transaction history (getSignaturesForAddress)
```tsx
import { Connection, PublicKey } from '@solana/web3.js';

const connection = new Connection("https://api.mainnet-beta.solana.com");
const publicKey = new PublicKey("oQPnhXAbLbMuKHESaGrbXT17CyvWCpLyERSJA9HCYd7");

async function getTransactionHistory() {
  const transactions = await connection.getSignaturesForAddress(publicKey);
  console.log("Transaction history:", transactions);
}
```

#### View all SPL tokens held by a user (getParsedTokenAccountsByOwner)
```tsx
import { Connection, PublicKey } from '@solana/web3.js';
import { TOKEN_PROGRAM_ID } from '@solana/spl-token';

const connection = new Connection("https://api.mainnet-beta.solana.com");
const publicKey = new PublicKey("oQPnhXAbLbMuKHESaGrbXT17CyvWCpLyERSJA9HCYd7");

async function getTokenAccounts() {
  const tokenAccounts = await connection.getParsedTokenAccountsByOwner(publicKey, {
    programId: TOKEN_PROGRAM_ID,
  });

  tokenAccounts.value.forEach((account) => {
    console.log("Token:", account.account.data.parsed.info.mint);
    console.log("Balance:", account.account.data.parsed.info.tokenAmount.uiAmount);
  });
}
```

## IDL
Anchor generates an IDL file at `/target/idl/program_name.json`
This file describes the program's instructions, arguments, and accounts, making frontend integration via Anchor straightforward.

## Interacting with a Program

### 1️⃣ Initialize the program with the IDL
```tsx
import { AnchorProvider, Program, Idl } from "@coral-xyz/anchor";
import { Connection, PublicKey } from "@solana/web3.js";
import idl from "../target/idl/program_name.json";

const connection = new Connection("https://api.mainnet-beta.solana.com");
const wallet = useWallet();

const provider = new AnchorProvider(connection, wallet, {});
const program = new Program(idl as Idl, new PublicKey(idl.metadata.address), provider);
```

### 2️⃣ Call a program instruction (Initialize a counter)
```tsx
await program.methods
  .initialize()
  .accounts({
    counter: counterPubkey
  })
  .rpc();
```

### 3️⃣ Fetch data from a counter account
```tsx
await program.account.counter.fetch(counterPubkey)
```

### 4️⃣ Fetch all accounts of the counter type
```tsx
await program.account.counter.all()
```
