# Escrow-SOL-Token

## 📌 Introduction

Escrow-SOL-Token is a Solana smart contract that secures a transaction between two users.
User **A** deposits SOL into the escrow, specifying the amount and the address of the token they want in exchange.
User **B** can then claim the SOL in exchange for the tokens.

## 📜 Design

![Architecture diagram](conception.png)

## 🛠 Installation and Setup

```sh
anchor init escrow-sol-token
```
```sh
anchor build
```
```sh
anchor deploy
```

### 4️⃣ Running the tests
```sh
anchor test --skip-deploy --skip-local-validator
```

## 🚀 Running Locally

### Start a local Solana validator
```sh
solana-test-validator
```

### Local Solana configuration
Display the current configuration:
```sh
solana config get
```
Set the local URL:
```sh
solana config set --url localhost
```
