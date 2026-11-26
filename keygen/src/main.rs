use std::fs;
use std::path::Path;

use rand::rngs::SysRng;
use rsa::{
    pkcs8::{EncodePrivateKey, EncodePublicKey, LineEnding},
    RsaPrivateKey, RsaPublicKey,
};

const KEY_BITS: usize = 4096;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let private = RsaPrivateKey::new(&mut SysRng, KEY_BITS)?;
    let public = RsaPublicKey::from(&private);

    let priv_pem = private.to_pkcs8_pem(LineEnding::LF)?;
    let pub_pem = public.to_public_key_pem(LineEnding::LF)?;

    // refuse to overwrite existing keys unless --force.
    let force = std::env::args().any(|a| a == "--force");
    for path in ["../rebuilder/rsa_private.pem", "../destroyer/rsa_public.pem"] {
        if Path::new(path).exists() && !force {
            eprintln!("refusing to overwrite {} (pass --force to rotate)",path);
            std::process::exit(1);
        }
    }

    fs::write("../rebuilder/rsa_private.pem", priv_pem.as_bytes())?;
    fs::write("../destroyer/rsa_public.pem", pub_pem.as_bytes())?;

    println!("wrote ../rebuilder/rsa_private.pem ({} bytes)", priv_pem.len());
    println!("wrote ../destroyer/rsa_public.pem  ({} bytes)", pub_pem.len());
    Ok(())
}