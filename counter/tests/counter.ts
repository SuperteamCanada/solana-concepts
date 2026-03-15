import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Counter } from "../target/types/counter";
import { expect } from "chai";

describe("counter", () => {
  // Configure the client to use the local cluster
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.Counter as Program<Counter>;
  const provider = anchor.AnchorProvider.env();

  it("Creates and initializes a counter", async () => {
    // Generate a new keypair for the counter account
    const counterKeypair = anchor.web3.Keypair.generate();

    // Initialize the counter
    const tx = await program.methods
      .initialize()
      .accountsPartial({
        counter: counterKeypair.publicKey,
        user: provider.wallet.publicKey,
      })
      .signers([counterKeypair])
      .rpc();

    // Fetch account details
    const account = await program.account.counter.fetch(
      counterKeypair.publicKey
    );

    // Verify the counter is initialized to 0
    expect(account.count.toString()).to.equal("0");
  });

  it("Increments the counter", async () => {
    // Generate a new keypair for the counter account
    const counterKeypair = anchor.web3.Keypair.generate();

    // Initialize the counter
    await program.methods
      .initialize()
      .accountsPartial({
        counter: counterKeypair.publicKey,
        user: provider.wallet.publicKey,
      })
      .signers([counterKeypair])
      .rpc();

    // Increment the counter
    await program.methods
      .increment()
      .accounts({
        counter: counterKeypair.publicKey,
      })
      .rpc();

    // Fetch account details
    const account = await program.account.counter.fetch(
      counterKeypair.publicKey
    );

    // Verify the counter is at 1
    expect(account.count.toString()).to.equal("1");
  });

  it("Decrements the counter", async () => {
    // Generate a new keypair for the counter account
    const counterKeypair = anchor.web3.Keypair.generate();

    // Initialize the counter
    await program.methods
      .initialize()
      .accountsPartial({
        counter: counterKeypair.publicKey,
        user: provider.wallet.publicKey,
      })
      .signers([counterKeypair])
      .rpc();

    // Decrement the counter
    await program.methods
      .decrement()
      .accounts({
        counter: counterKeypair.publicKey,
      })
      .rpc();

    // Fetch account details
    const account = await program.account.counter.fetch(
      counterKeypair.publicKey
    );

    // Verify the counter is at -1
    expect(account.count.toString()).to.equal("-1");
  });
});
