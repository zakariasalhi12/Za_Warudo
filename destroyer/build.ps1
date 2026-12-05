$ErrorActionPreference = "Stop"

$env:RUSTFLAGS = "-C target-feature=+crt-static"

cargo clean
cargo build --release --target x86_64-pc-windows-msvc
