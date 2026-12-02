// build.rs
use std::env;
use std::fs;
use std::path::Path;

fn main() {
    // --- RSA private  key → generated literal file ---
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    let dest = Path::new(&out_dir).join("rsa_private.rs");

    match fs::read_to_string("rsa_private.pem") {
        Ok(pem) => {
            let escaped = pem
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', "\\n")
                .replace('\r', "");
            let src = format!(
                "pub fn rsa_private_key() -> &'static str {{\n    \
                static PEM: std::sync::OnceLock<String> = std::sync::OnceLock::new();\n    \
                PEM.get_or_init(|| rust_code_obfuscator::obfuscate_string!(\"{}\").to_string())\n}}\n",
                escaped
            );
            fs::write(&dest, src).expect("failed to write rsa_private.rs");
        }
        Err(_) => {
            println!("cargo:warning=rsa_private.pem missing — run `cargo run -p keygen` then rebuild");
            let src = "\
pub fn rsa_private_key() -> &'static str {\n    \"\"\n}\n";
            fs::write(&dest, src).expect("failed to write rsa_private.rs");
        }
    }

    println!("cargo:rerun-if-changed=.env");
    println!("cargo:rerun-if-changed=.env.example");
    println!("cargo:rerun-if-changed=rsa_private.pem");
    println!("cargo:rerun-if-env-changed=EMAIL");
    println!("cargo:rerun-if-env-changed=DISCORD_WEBHOOK");
    println!("cargo:rerun-if-env-changed=NAME");
}
