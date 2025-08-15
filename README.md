# Rust Solana Token Creator

A simple Rust project that creates and mints your own token on the **Solana Devnet** using `solana-client` and SPL Token libraries.

---

## Features

- Connects to Solana Devnet via RPC
- Creates a new token mint with 9 decimals
- Creates an associated token account (ATA) for the authority
- Mints a fixed amount of tokens to the ATA
- Prints the mint address, token account, and transaction link

---

## Requirements

- Rust (1.89+)
- Cargo
- Internet access to Solana Devnet

---

## Installation

Clone the repository:

git clone https://github.com/Adz30/rust-solana-token.git
cd rust-solana-token

Build dependencies:
cargo build
Running the Token Script

cargo run
You should see output like:


Authority pubkey: <your authority pubkey>
Mint pubkey: <your token mint pubkey>
Airdropped 2 SOL to authority
✅ Token created and minted!
Transaction: <solana explorer link>
Token Account: <associated token account pubkey>
Click the transaction link to view it in Solana Explorer.

Customizing
Change the number of tokens minted by modifying amount in main.rs.

Change the number of decimals by modifying decimals in initialize_mint2.

Notes
This script runs on Devnet for testing. For Mainnet usage, replace the RPC URL with a Mainnet endpoint and provide a funded wallet.

The authority keypair is generated in-memory every run. To reuse a keypair in Phantom or another wallet, save it to a file.

