use anyhow::{Context, Result};
use bip39::{Language, Mnemonic};
use bitcoin::address::{Address, NetworkChecked, NetworkUnchecked};
use bitcoin::bip32::{DerivationPath, Xpriv};
use bitcoin::{Network, PublicKey};
use clap::{Parser, ValueEnum};
use itertools::Itertools;
use std::time::Instant;

#[derive(ValueEnum, Debug, Clone, Copy)]
#[clap(rename_all = "kebab-case")]
enum AddressType {
    Legacy,
    Segwit,
}

#[derive(Parser, Debug)]
#[command(about = "Try permutations of 12 BIP-39 words to match a BTC address", version)]
struct Args {
    /// Target Bitcoin address
    target_address: String,

    /// Exactly 12 words (unordered or partially ordered)
    words: Vec<String>,

    /// Maximum number of permutations to test (to avoid 12! by default)
    #[arg(long, default_value_t = 1_000_000)]
    max_permutations: usize,

    /// BIP-39 wordlist language (english, portuguese, spanish, french, italian, czech, korean, japanese, chinese-simplified, chinese-traditional)
    #[arg(long, short, default_value = "english")]
    language: String,

    /// Type of Bitcoin address to check for
    #[arg(long, value_enum, default_value_t = AddressType::Legacy)]
    address_type: AddressType,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.words.len() != 12 {
        anyhow::bail!("Expected exactly 12 words, got {}", args.words.len());
    }

    let target_address_unchecked = args
        .target_address
        .parse::<Address<NetworkUnchecked>>()
        .context("Invalid target Bitcoin address")?;

    let target_address: Address<NetworkChecked> = target_address_unchecked
        .require_network(Network::Bitcoin.into())
        .context("This tool currently only supports mainnet addresses")?;

    let start = Instant::now();
    let language = parse_language(&args.language)?;
    let found = search_permutations(
        &args.words,
        &target_address,
        args.max_permutations,
        language,
        args.address_type,
    )?;
    let elapsed = start.elapsed();

    if !found {
        println!(
            "No matching mnemonic found within the first {} permutations (elapsed: {:?})",
            format_number(args.max_permutations), elapsed
        );
    }

    Ok(())
}

fn format_number(n: usize) -> String {
    if n >= 1_000_000_000 {
        format!("{:.1}G", n as f64 / 1_000_000_000.0)
    } else if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn parse_language(lang: &str) -> Result<Language> {
    match lang.to_lowercase().as_str() {
        "english" => Ok(Language::English),
        "portuguese" => Ok(Language::Portuguese),
        "spanish" => Ok(Language::Spanish),
        "french" => Ok(Language::French),
        "italian" => Ok(Language::Italian),
        "czech" => Ok(Language::Czech),
        "korean" => Ok(Language::Korean),
        "japanese" => Ok(Language::Japanese),
        "chinese-simplified" => Ok(Language::SimplifiedChinese),
        "chinese-traditional" => Ok(Language::TraditionalChinese),
        _ => anyhow::bail!("Unknown language: {}. Supported: english, portuguese, spanish, french, italian, czech, korean, japanese, chinese-simplified, chinese-traditional", lang),
    }
}

fn search_permutations(
    words: &[String],
    target: &Address<NetworkChecked>,
    max_permutations: usize,
    language: Language,
    address_type: AddressType,
) -> Result<bool> {
    let derivation_path_str = match address_type {
        AddressType::Legacy => "m/44'/0'/0'/0/0",
        AddressType::Segwit => "m/84'/0'/0'/0/0",
    };
    let derivation_path: DerivationPath = derivation_path_str.parse()?;

    let secp = bitcoin::secp256k1::Secp256k1::new();

    for (i, perm) in words.iter().cloned().permutations(words.len()).take(max_permutations).enumerate() {
        if i % 100000 == 0 && i > 0 {
            println!("Checked {} permutations...", format_number(i));
        }

        let phrase = perm.join(" ");

        let mnemonic = match Mnemonic::parse_in_normalized(language, &phrase) {
            Ok(m) => m,
            Err(_) => continue, // skip invalid mnemonics
        };

        let seed = mnemonic.to_seed("");

        let master_xprv = Xpriv::new_master(Network::Bitcoin, &seed)
            .context("Failed to create master xprv")?;

        let child_xprv = master_xprv.derive_priv(&secp, &derivation_path)?;

        let child_priv = child_xprv.private_key;
        let secp_pubkey = child_priv.public_key(&secp);

        let addr = match address_type {
            AddressType::Legacy => Address::p2pkh(&PublicKey::new(secp_pubkey), Network::Bitcoin),
            AddressType::Segwit => {
                let compressed_pk = bitcoin::key::CompressedPublicKey(secp_pubkey);
                Address::p2wpkh(&compressed_pk, Network::Bitcoin)
            }
        };

        if &addr == target {
            println!("Found matching mnemonic: {}", phrase);
            println!("Permutation index (0-based within search): {}", i);
            println!("Derived address: {}", addr);
            return Ok(true);
        }
    }

    Ok(false)
}
