# Escrow-SOL

## 📌 Introduction

Escrow-SOL is a Solana smart contract that secures a transaction between two users.
User **A** deposits SOL into the escrow, and user **B** can then withdraw those SOL under predefined conditions.

## 📜 Design

![Architecture diagram](conception.png)

## 🛠 Installation and Setup

```sh
anchor init escrow-sol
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


## 📜 Accounts & PDA Theory

![Slide1](slide1.PNG)
![Slide2](slide2.PNG)
![Slide3](slide3.PNG)
