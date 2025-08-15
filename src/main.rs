use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    native_token::LAMPORTS_PER_SOL,
    program_pack::Pack,
    signature::{Keypair, Signer},
    system_instruction::create_account,
    transaction::Transaction,
};
use spl_token::{
    instruction::{initialize_mint2, mint_to},
    state::Mint,
    ID as TOKEN_PROGRAM_ID,
};
use spl_associated_token_account::instruction::create_associated_token_account;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // RPC connection to Devnet
    let rpc_url = "https://api.devnet.solana.com";
    let client = RpcClient::new_with_commitment(rpc_url.to_string(), CommitmentConfig::confirmed());

    // Generate authority and mint keypairs
    let authority = Keypair::new();
    let mint_account = Keypair::new();

    println!("Authority pubkey: {}", authority.pubkey());
    println!("Mint pubkey: {}", mint_account.pubkey());

    // Fund authority for fees
    let sig = client.request_airdrop(&authority.pubkey(), 2 * LAMPORTS_PER_SOL).await?;
    client.confirm_transaction(&sig).await?;
    println!("Airdropped 2 SOL to authority");

    // Rent-exempt balance for mint account
    let mint_rent = client
        .get_minimum_balance_for_rent_exemption(Mint::LEN)
        .await?;

    // Create mint account
    let create_mint_account_ix = create_account(
        &authority.pubkey(),
        &mint_account.pubkey(),
        mint_rent,
        Mint::LEN as u64,
        &TOKEN_PROGRAM_ID,
    );

    // Initialize mint (9 decimals)
    let decimals = 9;
    let initialize_mint_ix = initialize_mint2(
        &TOKEN_PROGRAM_ID,
        &mint_account.pubkey(),
        &authority.pubkey(),
        Some(&authority.pubkey()),
        decimals,
    )?;

    // Create associated token account for authority
    let create_ata_ix = create_associated_token_account(
        &authority.pubkey(),
        &authority.pubkey(),
        &mint_account.pubkey(),
        &spl_token::ID,
    );

    // Mint 1000 tokens into ATA
    let ata_address = spl_associated_token_account::get_associated_token_address(
        &authority.pubkey(),
        &mint_account.pubkey(),
    );
    let amount = 1_000_000_000_000u64; // 1000 tokens with 9 decimals
    let mint_to_ix = mint_to(
        &TOKEN_PROGRAM_ID,
        &mint_account.pubkey(),
        &ata_address,
        &authority.pubkey(),
        &[],
        amount,
    )?;

    // Bundle instructions into a transaction
    let mut transaction = Transaction::new_with_payer(
        &[create_mint_account_ix, initialize_mint_ix, create_ata_ix, mint_to_ix],
        Some(&authority.pubkey()),
    );

    // Sign with authority and mint
    let recent_blockhash = client.get_latest_blockhash().await?;
    transaction.sign(&[&authority, &mint_account], recent_blockhash);

    // Send transaction
    let tx_sig = client.send_and_confirm_transaction(&transaction).await?;
    println!("✅ Token created and minted!");
    println!("Transaction: https://explorer.solana.com/tx/{}?cluster=devnet", tx_sig);
    println!("Mint Address: {}", mint_account.pubkey());
    println!("Token Account: {}", ata_address);

    Ok(())
}
