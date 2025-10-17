# Crowdfunding (Solana + Anchor)

Project: Crowdfunding program built with Anchor for Solana.

This repository contains a Solana program (Anchor framework) implementing a crowdfunding example. The README below explains prerequisites, local setup, and step-by-step instructions to deploy the program to Solana Devnet.

## Smart Contract Functions

The crowdfunding program provides three main functions:

### `create(name: String, description: String)`
Creates a new crowdfunding campaign.
- **Parameters**: Campaign name and description
- **Purpose**: Initializes a new campaign account with the caller as admin
- **Initial state**: Sets amount_donated to 0 and assigns ownership to the creator
- **Account creation**: Uses PDA (Program Derived Address) with seed "campaign"

### `donate(amount: u64)`
Allows users to donate SOL to an existing campaign.
- **Parameters**: Amount in lamports to donate
- **Purpose**: Transfers SOL from donor's wallet to the campaign account
- **Updates**: Increments the campaign's amount_donated counter
- **Transfer mechanism**: Uses system program transfer instruction

### `withdraw(amount: u64)`
Allows campaign admin to withdraw donated funds.
- **Parameters**: Amount in lamports to withdraw
- **Purpose**: Transfers SOL from campaign account to admin's wallet
- **Security**: Only campaign admin can withdraw funds
- **Protection**: Ensures minimum rent balance remains in campaign account
- **Validation**: Checks sufficient funds before withdrawal

### Campaign Data Structure
```rust
pub struct Campaign {
    pub admin: Pubkey,           // Campaign owner/creator
    pub name: String,            // Campaign title
    pub description: String,     // Campaign description
    pub amount_donated: u64,     // Total donated amount in lamports
}
```

## Prerequisites
- Rust and Cargo installed
- Solana CLI installed (solana-cli)
- Anchor installed (anchor-cli)
- Node.js & yarn/npm if front-end or client scripts exist
- A terminal at the repository root (this README assumes project root is /home/emmanuel/crowdfunding)

## Quick setup
1. Install dependencies:
   - Rust: https://www.rust-lang.org/tools/install
   - Solana CLI: https://docs.solana.com/cli/install-solana-cli-tools
   - Anchor: https://book.anchor-lang.com/chapter_2/installation.html
2. From the project root:
   - anchor build

## Deploying to Devnet — step-by-step
Follow these steps to deploy the Anchor program to Solana Devnet.

1) Update anchor.toml
- Open `Anchor.toml` and change the cluster and wallet entries:
  - cluster = "devnet"
  - wallet = "./id.json"

2) Create a new keypair (wallet) for deployment
- Generate a wallet keypair file at the project root:
  - solana-keygen new -o id.json
- Keep this file private (see Security notes).

3) Fund the deployer account on Devnet
- Get the public key:
  - solana-keygen pubkey id.json
- Airdrop SOL to that address on devnet:
  - solana airdrop 2 <PUBKEY> --url https://api.devnet.solana.com
  (increase amount if needed)

4) Build the program
- Build the Anchor program:
  - anchor build

5) Obtain the program keypair / program ID
- Anchor usually writes the program keypair into target/de/ or target/deploy/ after build. If you need to create or regenerate a program keypair:
  - solana-keygen new -o ./target/de/crowdfunding-keypair.json
- To read the program Id (public address) from that keypair:
  - solana address -k ./target/de/crowdfunding-keypair.json
- If Anchor already created the program keypair, use the produced file (adjust path if different, e.g., `target/deploy/<name>-keypair.json`).

6) Deploy to Devnet
- With `anchor.toml` set to devnet and your id.json in project root:
  - anchor build
  - anchor deploy
- Anchor will use `cluster = "devnet"` and the `wallet` file specified in anchor.toml.

7) Verify on Solana Explorer
- Copy the program Id from step 5 and open:
  - https://explorer.solana.com/address/<PROGRAM_ID>?cluster=devnet
- Confirm program accounts and transactions.

## Example full command sequence
(Executed from project root)
- Edit Anchor.toml -> set cluster = "devnet", wallet = "./id.json"
- solana-keygen new -o id.json
- PUBKEY=$(solana-keygen pubkey id.json)
- solana airdrop 2 $PUBKEY --url https://api.devnet.solana.com
- anchor build
- solana-keygen new -o ./target/de/crowdfunding-keypair.json         # if needed
- PROGRAM_ID=$(solana address -k ./target/de/crowdfunding-keypair.json)
- anchor build
- anchor deploy
- open: https://explorer.solana.com/address/$PROGRAM_ID?cluster=devnet

## Troubleshooting
- "Insufficient funds": ensure the airdrop succeeded and you used the devnet URL.
- Anchor deploy failures: run `anchor build` again, check Anchor.toml and wallet path.
- Wrong program keypair path: search `target/` for `<program>-keypair.json`.

## Security & Best Practices
- Never commit `id.json` or any private key files to version control.
- Use environment-specific wallets and limit funds on devnet.
- Rotate keys and don't use test keys for production.

## Notes
- Paths and filenames for the compiled program keypair may vary by Anchor version. If you don't find `target/de/crowdfunding-keypair.json`, look in `target/deploy/` for `<program>-keypair.json`.
- Replace `crowdfunding` with your actual program name if different.

## License
Specify license for the project as needed.

