// Helper/rsa.rs
use rsa::{pkcs8::DecodePublicKey, Oaep, RsaPublicKey};
use sha2::Sha256;

pub fn wrap(data: &[u8], public_key_pem: &str) -> Result<Vec<u8>, String> {
    let pub_key = RsaPublicKey::from_public_key_pem(public_key_pem).map_err(|_| "invalid RSA public key".to_string())?;
    let mut rng = rsa::rand_core::OsRng;
    pub_key.encrypt(&mut rng, Oaep::new::<Sha256>(), data).map_err(|_| "RSA-OAEP wrap failed".to_string())
}