# Za_Warudo

![Za_Warudo](resources/image.png)

A JoJo's Bizarre Adventure–themed ransomware proof-of-concept for Windows, written in Rust. It demonstrates the complete encryption → exfiltration → extortion loop: files are encrypted in place with per-file ChaCha20 keys derived from a machine-bound master secret, a locally stored RSA-wrapped recovery blob is written before any damage occurs, an optional Discord webhook reports the hit, and a fullscreen extortion GUI collects the contact address.

The project is **offline-first**. The webhook is a beacon, not a key escrow. Recovery material never leaves the machine unless the operator retrieves it.

> **Authorized use only.** This is destructive software. Run it only on machines and data you own or are explicitly authorized to test. See [Disclaimer](#disclaimer).

---

## Table of contents

- [What it is](#what-it-is)
- [Features](#features)
- [Repository layout](#repository-layout)
- [Requirements](#requirements)
- [Build](#build)
- [Configuration](#configuration)
- [Usage](#usage)
  - [Operator flow](#operator-flow)
  - [What happens on the target](#what-happens-on-the-target)
  - [Recovery flow](#recovery-flow)
- [Architecture](#architecture)
  - [Component overview](#component-overview)
  - [Execution pipeline](#execution-pipeline)
  - [Cryptography](#cryptography)
  - [Key derivation](#key-derivation)
  - [Encryption modes](#encryption-modes)
  - [Recovery blob](#recovery-blob)
  - [Exfiltration / C2](#exfiltration--c2)
  - [GUI and payload assets](#gui-and-payload-assets)
  - [Concurrency and throttling](#concurrency-and-throttling)
  - [Build-time code generation](#build-time-code-generation)
- [Module reference](#module-reference)
- [Limitations](#limitations)
- [Testing safely](#testing-safely)
- [License](#license)
- [Disclaimer](#disclaimer)

---

## What it is

Za_Warudo is three binaries that together model a ransomware operation end to end:

| Binary | Role | Runs on |
| --- | --- | --- |
| `keygen` | Generates a 4096-bit RSA keypair and writes the PEM files the other two crates embed. | Operator workstation |
| `destroyer` | The payload. Walks every mounted volume, encrypts matching files, writes the local recovery blob, beacons out, and shows the extortion GUI. | Target machine |
| `rebuilder` | The decryptor. Reads the local recovery blob, unwraps it with the embedded private key, and restores `.dio` files. | Target machine (hardware-bound) |

The design is deliberately constrained: the key that decrypts a file is derived from the machine's hardware fingerprint, a random per-run secret, and the file's own path. That means the decryptor must run on the same machine, against the same paths, with the same recovery blob present. The private key alone is not enough. This is the core of the "offline-first" model — the loop closes locally.

The theme is cosmetic and pervasive: the `.dio` file suffix, the Dio wallpaper, the *Za Warudo* audio cue, the rank titles, and the taunting copy in the GUI.

---

## Features

- **Per-file ChaCha20 encryption** with a unique 256-bit key per file.
- **Machine-bound key derivation** — SHA-256 over `machine_identifier ‖ hardware_fingerprint ‖ nonce ‖ canonical_path`.
- **RSA-4096 / OAEP-SHA256 recovery blob**, written to `%APPDATA%\Microsoft\Windows\<NAME>.txt` *before* encryption starts.
- **Size-adaptive encryption modes** — full encryption for small files, sparse chunk encryption for large ones, with text/log/CSV files always fully encrypted.
- **Multi-volume traversal** across every mounted disk reported by `sysinfo`.
- **Parallel, bounded pipeline** — up to 4 volume walkers feeding up to 6 encryption workers through a 1024-slot channel.
- **Stealth-oriented pacing** — 1 ms throttle per directory and per file, below-normal thread priority, system directories excluded.
- **Idempotency guard** — refuses to run again if the recovery blob already exists.
- **Optional Discord webhook exfiltration** — validates the webhook, then posts machine ID and lock statistics with `@everyone`.
- **Offline fallback** — the local RSA blob is always written, even with no network.
- **Fullscreen extortion GUI** built on `eframe`/`egui` with a Dio wallpaper, scanline overlay, live stats, rank tiers, and contact address.
- **Embedded audio** — the *Za Warudo* clip plays on a background thread via `rodio`.
- **Release hardening** — LTO, `opt-level = "z"`, `panic = "abort"`, symbol stripping, single codegen unit.
- **String and key obfuscation** at build time via `rust_code_obfuscator`.
- **Secret hygiene** — `zeroize` on webhook URLs, machine identifiers, and payload buffers.

---

## Repository layout

```
Za_Warudo/
├── keygen/                     # RSA keypair generator
│   ├── Cargo.toml
│   └── src/main.rs
├── destroyer/                  # The payload
│   ├── .env.example
│   ├── Cargo.toml
│   ├── build.rs                # .env loader + RSA public key codegen
│   ├── assets/
│   │   ├── dio.png             # GUI wallpaper (embedded)
│   │   └── za-warudo.mp3       # Audio cue (embedded)
│   └── src/
│       ├── main.rs             # Orchestration, encryption, key derivation
│       ├── lib.rs
│       ├── Helper/
│       │   ├── files_io.rs     # Extension parsing, recovery-blob path
│       │   ├── finder.rs       # Win32 volume walker
│       │   ├── global_var.rs   # Compile-time config + target lists
│       │   ├── rand.rs         # Random hex identifiers
│       │   └── rsa.rs          # RSA-OAEP wrap
│       ├── c2/
│       │   ├── c2_manager.rs   # Channel trait, C2 fan-out, payload type
│       │   ├── discord.rs      # Discord webhook channel
│       │   └── fallback.rs     # Local RSA blob channel
│       └── gui/
│           ├── window.rs       # eframe application
│           └── radio.rs        # Audio playback
├── rebuilder/                  # The decryptor
│   ├── .env.example
│   ├── Cargo.toml
│   ├── build.rs                # .env loader + RSA private key codegen
│   └── src/
│       ├── main.rs             # Blob unwrap, key derivation, decryption, tests
│       ├── lib.rs
│       └── Helper/
│           ├── files_io.rs
│           ├── finder.rs
│           └── global.rs
├── resources/image.png         # README banner
├── LICENSE                     # MIT
└── README.md
```

`destroyer/assets/.gitkeep` is present so the directory exists before assets are added.

---

## Requirements

- **Windows 10/11 (x64).** Both the payload and the decryptor call Win32 APIs directly (`FindFirstFileExW`, `FindNextFileW`, `SetThreadPriority`) and use `std::os::windows`. The crates do not build on Linux or macOS as written.
- **Rust stable with edition 2024 support** (Rust 1.85 or newer).
- **MSVC toolchain** (`x86_64-pc-windows-msvc`) and the Visual Studio Build Tools with the Windows SDK.
- **A GPU with DirectX 12 support** for the `wgpu` backend used by `eframe`.
- **An audio output device** for the sound cue; playback failure is non-fatal.
- **Network access at build time** to fetch crates.
- **Network access at runtime only if** a Discord webhook is configured.

`destroyer` pulls a large dependency set (`eframe`, `egui_extras`, `wgpu`, `image`, `rodio`, `windows`, `rsa`). A clean release build takes a while and produces a large binary before stripping.

---

## Build

The three crates are independent Cargo packages; there is no root workspace manifest. Run each command from its own directory.

### 1. Generate the RSA keypair

```powershell
cd keygen
cargo run --release
```

This writes:

- `../rebuilder/rsa_private.pem`
- `../destroyer/rsa_public.pem`

`keygen` refuses to overwrite existing keys. Pass `--force` to rotate:

```powershell
cargo run --release -- --force
```

Rotating the keypair invalidates every previously written recovery blob. Existing `.dio` files encrypted under the old key become unrecoverable.

`keygen` uses the `rsa` 0.10 API (`PrivateKey` / `PublicKey`); `destroyer` and `rebuilder` use `rsa` 0.9. They interoperate through PKCS#8/PEM files, not shared types.

### 2. Configure the payload

```powershell
cd ..\destroyer
copy .env.example .env
notepad .env
```

Set `EMAIL`, optionally `DISCORD_WEBHOOK`, and `NAME`. See [Configuration](#configuration).

### 3. Configure the decryptor

```powershell
cd ..\rebuilder
copy .env.example .env
notepad .env
```

`NAME` **must match** the destroyer's `NAME`. It determines the recovery-blob filename.

### 4. Build both binaries

```powershell
cd ..\destroyer
cargo build --release

cd ..\rebuilder
cargo build --release
```

Outputs:

- `destroyer\target\release\destroyer.exe`
- `rebuilder\target\release\rebuilder.exe`

If `rsa_public.pem` / `rsa_private.pem` are missing at build time, `build.rs` emits a warning and embeds an empty key. The binaries will build but fail at runtime. Always run `keygen` first.

---

## Configuration

Configuration is compiled into the binaries at build time. `build.rs` in each crate reads `.env`, falling back to `.env.example`, then to process environment variables, then to defaults. Values are exposed through `cargo:rustc-env` and read with `option_env!`.

### `destroyer/.env`

| Key | Required | Default | Used for |
| --- | --- | --- | --- |
| `EMAIL` | Yes | `example@example.com` | Contact address displayed in the extortion GUI. |
| `DISCORD_WEBHOOK` | No | empty | Webhook URL for exfiltration. Empty disables the channel. Must start with `https://discord.com/api/webhooks/`. |
| `NAME` | Yes | `Bytes Destroyer` | GUI title, window title, and the recovery-blob filename (`%APPDATA%\Microsoft\Windows\<NAME>.txt`). |

### `rebuilder/.env`

| Key | Required | Default | Used for |
| --- | --- | --- | --- |
| `NAME` | Yes | `Savior` | Recovery-blob filename. Must match the destroyer's `NAME` exactly. |

Example:

```dotenv
# destroyer/.env
EMAIL="operator@example.com"
DISCORD_WEBHOOK="https://discord.com/api/webhooks/1234567890/abcdef"
NAME="Z4_W4r4du"
```

```dotenv
# rebuilder/.env
NAME="Z4_W4r4du"
```

Changing `NAME` after deployment breaks recovery: the decryptor will look for a blob that does not exist.

---

## Usage

### Operator flow

1. **Generate keys** — `cd keygen && cargo run --release`.
2. **Configure** — edit `destroyer/.env` and `rebuilder/.env`; keep `NAME` identical.
3. **Build** — `cargo build --release` in both crates.
4. **Deploy** — deliver `destroyer.exe` to the target and execute it. No arguments, no console window (`#![windows_subsystem = "windows"]`).
5. **Observe** — if a webhook is configured, the Discord channel validates itself with a probe embed, then posts the machine report.
6. **Recover** — after the exchange, run `rebuilder.exe` on the same machine.

The payload does not persist, escalate privileges, disable recovery services, or spread. It is a single-shot demonstration of the loop.

### What happens on the target

1. The process starts hidden (no console) and sets `WGPU_BACKEND=dx12`.
2. It generates a random 64-character machine identifier, reads the hardware fingerprint, and generates a random 12-byte nonce.
3. It checks for the recovery blob. If present, it exits silently — the machine has already been processed.
4. It writes the RSA-wrapped recovery blob to `%APPDATA%\Microsoft\Windows\<NAME>.txt`.
5. It enumerates every mounted volume and walks each one in parallel, streaming matching file paths to the encryption workers.
6. Workers encrypt each file in place and rename it to `<original>.<suffix>`, where the suffix is `.dio`.
7. Counters accumulate the number of files and original bytes processed.
8. It builds the C2 stack, sends the report if a webhook is configured, and zeroizes the URL.
9. If at least one file was encrypted, it launches the fullscreen extortion GUI and plays the audio cue.
10. After the GUI returns — or immediately if nothing was encrypted — the process sleeps for 5000 seconds before exiting.

Files that cannot be opened, are locked, are zero-length, or live under an excluded directory are skipped. There is no error dialog and no log file.

### Recovery flow

1. Run `rebuilder.exe` on the affected machine, as the same user that ran the payload (the blob lives in that user's `%APPDATA%`).
2. The decryptor reads `%APPDATA%\Microsoft\Windows\<NAME>.txt`, decrypts it with the embedded RSA private key, and recovers `machine_identifier:nonce_hex`.
3. It recomputes the hardware fingerprint locally. If the hardware has changed, the derived keys will not match and decryption will produce garbage.
4. It walks every volume for `*.dio` files.
5. For each file it:
   - strips the `.dio` suffix to recover the original path,
   - refuses to overwrite an existing original file,
   - copies the encrypted file to the original path,
   - derives the per-file key from the encrypted path,
   - decrypts the same chunk ranges that were encrypted,
   - flushes the output,
   - deletes the `.dio` source only after the recovered copy is complete.
6. On failure it removes the incomplete output and leaves the `.dio` source untouched.
7. It prints per-file results and a final `Recovered N file(s); M failed or skipped.` summary.

The decryptor is not a general-purpose tool. It only works with the blob, keypair, `NAME`, hardware, and paths that produced the encryption.

---

## Architecture

### Component overview

```
                       ┌──────────────────────┐
                       │        keygen        │
                       │  RSA-4096 keypair    │
                       └───────┬──────┬───────┘
                               │      │
                  rsa_private.pem     rsa_public.pem
                               │      │
                               ▼      ▼
┌─────────────────────────────────────────────────────────────┐
│                          destroyer                          │
│                                                             │
│  main.rs ──► Destroyer ──► finder (walk volumes)            │
│                  │              │                           │
│                  │              ▼                           │
│                  │        bounded channel (1024)            │
│                  │              │                           │
│                  │              ▼                           │
│                  │        N encryption workers              │
│                  │              │                           │
│                  │              ▼                           │
│                  │        ChaCha20 in place + rename .dio  │
│                  │                                          │
│                  ├──► fallback::Fallback ──► RSA blob       │
│                  │                                          │
│                  └──► c2::C2 ──► Discord webhook            │
│                                                             │
│  gui::GUI_window ◄── stats ────────────────────────────────┘
└─────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────┐
│                          rebuilder                          │
│                                                             │
│  read blob ──► RSA-OAEP unwrap ──► identifier + nonce       │
│       │                                                     │
│       ▼                                                     │
│  hardware fingerprint (must match)                          │
│       │                                                     │
│       ▼                                                     │
│  walk *.dio ──► derive key ──► ChaCha20 ──► restore + delete│
└─────────────────────────────────────────────────────────────┘
```

### Execution pipeline

`destroyer/src/main.rs` is the orchestrator:

1. `Destroyer::new()` seeds the run: random `machine_identifier` (32 bytes hex-encoded), `device_fingerprint::generate()` for the hardware ID, a random 12-byte nonce, and the extension lists from `Helper::global_var`.
2. `run_parallel()`:
   - `already_effected()` checks for the recovery blob and exits `0` if it exists.
   - The nonce is decoded from hex; failure exits `1`.
   - `fallback::Fallback::save_file()` writes the RSA-wrapped blob.
   - `finder::collect_roots()` returns every mounted volume.
   - `finder::walk_roots_parallel()` spawns walkers and returns a bounded receiver.
   - `worker_count = min(available_parallelism, 6).max(2)` encryption threads are spawned. Each sets `THREAD_PRIORITY_BELOW_NORMAL` and loops on the channel.
   - Workers are joined; the channel closes when all walkers drop their senders.
3. `send_to_c2()` snapshots the counters, builds the C2, sends, and zeroizes.
4. The GUI launches only if `files_locked >= 1`.
5. The process sleeps 5000 seconds.

The walker and the encryptor overlap: files begin encrypting while traversal is still running. The bounded channel provides backpressure so a slow encryptor stalls the walker instead of growing memory without limit.

### Cryptography

| Property | Value |
| --- | --- |
| File cipher | ChaCha20 (IETF, 96-bit nonce, 32-bit block counter) |
| File key | 256-bit, unique per file |
| Key derivation | SHA-256 over `machine_identifier ‖ hardware_id ‖ nonce ‖ lowercase(path)` |
| Nonce | 12 random bytes, one per payload execution, reused across files |
| Recovery wrapping | RSA-4096, OAEP with SHA-256 |
| Recovery plaintext | `machine_identifier:nonce_hex` |
| Authentication | None — ChaCha20 is a stream cipher, not an AEAD |

Per-file keys differ because the canonical path is part of the KDF, so reusing one nonce across the run does not produce identical keystreams for different files. The same file encrypted twice under different runs gets a different key because `machine_identifier` and the nonce change.

There is no MAC or signature. Ciphertext is malleable and corruption is not detected; a wrong key yields garbage rather than an error. The decryptor's only integrity check is that the file's chunk layout and path match.

### Key derivation

Encryption (`destroyer/src/main.rs`, `derive_file_key`):

```text
canonical = lowercase(file_path_without_trailing_.dio)
key       = SHA256(machine_identifier || hardware_id || nonce || canonical)
```

Decryption (`rebuilder/src/main.rs`, `derive_file_key`):

```text
suffix    = ".dio"
canonical = lowercase(encrypted_path_without_suffix)
key       = SHA256(machine_identifier || hardware_id || nonce || canonical)
```

The two must agree byte for byte after lowercasing. On Windows the filesystem is case-insensitive, but the KDF is not: the path string itself is lowercased, so differing directory case is tolerated, while differing drive letters, mount points, or directory names are not. Moving a `.dio` file to another directory, renaming a parent folder, or mounting the volume under a different letter changes the canonical path and breaks recovery.

The hardware ID is recomputed by the decryptor, not read from the blob. This binds recovery to the machine's current hardware profile.

### Encryption modes

`EncryptionMode::get(size)` chooses a layout from the file size in MiB:

| Size (integer MiB) | Mode | Ranges encrypted |
| --- | --- | --- |
| 0–2 (< 3 MiB) | `Full` | Entire file, `(0, size)` |
| 3–10 (3 MiB to < 11 MiB) | `PartialSmallChunks` | 32 KiB at offset `0`, `size/4`, `size/2` |
| 11+ (≥ 11 MiB) | `PartialLargeChunks` | 64 KiB at `0%`, `20%`, `40%`, `60%`, `80%` |

Files with extension `.txt`, `.log`, or `.csv` are forced to `Full` regardless of size.

Encryption seeks the ChaCha20 keystream to each absolute offset before applying it, so a chunk encrypted at offset `N` is decrypted by seeking to `N` again. The decryptor reproduces the identical chunk table from the encrypted file's size and original extension. Because `.dio` is appended rather than replacing the extension, the original extension is still available for the forced-full rule.

Sparse encryption is a speed/stealth tradeoff, not confidentiality: for large files, most bytes remain plaintext and the file is merely corrupted at the chunk boundaries. A large media file may still be substantially usable without the key.

### Recovery blob

`fallback::Fallback::save_file()`:

1. Resolves `%APPDATA%\Microsoft\Windows\<NAME>.txt`.
2. Creates the parent directories.
3. Formats `machine_identifier:nonce_hex`.
4. RSA-OAEP-SHA256 encrypts it with the embedded public key.
5. Writes the ciphertext.

The blob is written **before** the walk begins, so a crash mid-encryption still leaves a recoverable secret. The plaintext never touches disk. The public key is embedded at build time and obfuscated with `rust_code_obfuscator`.

The blob does not contain the hardware ID. The decryptor recomputes it, which is what enforces same-machine recovery.

### Exfiltration / C2

`c2::c2_manager` defines a `Channel` trait:

```rust
fn name(&self) -> &'static str;
fn send(&self, payload: &ExfilPayload) -> Result<(), ChannelError>;
fn validate(&self) -> Result<(), ChannelError>;
fn destroy(&mut self);
```

`C2` holds a list of channels and an optional fallback. `send()` iterates the channels, validates each, and returns on the first success. Two `Connection` failures abort the loop early. The fallback slot is populated in `send_to_c2()` but is not invoked by `C2::send`; the blob is written earlier by `run_parallel`, so recovery does not depend on the C2 path.

`DiscordChannel`:

- Rejects URLs that do not start with the obfuscated `https://discord.com/api/webhooks/` prefix.
- `validate()` posts a probe embed titled "Surprise" with `?wait=true`.
- `send()` posts an embed titled "Machine Information" containing the hardware ID, files locked, and bytes locked, with `@everyone` and `allowed_mentions.parse = ["everyone"]`.
- Uses a 10-second global timeout and maps HTTP/transport failures to `ChannelError`.
- Zeroizes the URL on drop and on `destroy()`.

The Discord report does **not** include `machine_identifier` or the nonce. It is a beacon and status channel, not a recovery channel. Remote recovery still requires the local blob from the target machine plus the decryptor running on that machine.

### GUI and payload assets

`gui::window` builds a fullscreen, non-resizable `eframe` application:

- Dio wallpaper embedded from `assets/dio.png` and painted to the full viewport.
- Scanline overlay drawn every 4 pixels.
- Gold-on-black theme derived from `Color32::from_rgb(255, 214, 34)`.
- Top HUD with files encrypted, data encrypted, and rank.
- Central card with the program name, taunting copy, stat cards, contact email, and footer lines.
- Rank tiers by file count: `VICTIM`, `SCRIPT KIDDIE`, `HACKERMAN`, `ELITE`, `LEGEND`, `WORLD ENDER`.
- `human_bytes` and `human_count` formatters for the stats.
- Repaint requested every 33 ms.

`gui::radio` embeds `assets/za-warudo.mp3` and plays it on a detached thread through `rodio`. If no output device or decoder is available, playback silently does nothing.

The GUI is cosmetic. It does not implement a payment flow, a key-entry field, or a countdown timer.

### Concurrency and throttling

| Knob | Value | Location |
| --- | --- | --- |
| `MAX_WALKERS` | 4 | `destroyer/src/Helper/finder.rs` |
| `WALK_THROTTLE_MS` | 1 ms per directory | `destroyer/src/Helper/finder.rs` |
| `MAX_ENCRYPT_WORKERS` | 6 | `destroyer/src/main.rs` |
| Minimum workers | 2 | `destroyer/src/main.rs` |
| `ENCRYPT_THROTTLE_MS` | 1 ms per file | `destroyer/src/main.rs` |
| `CHANNEL_CAPACITY` | 1024 paths | `destroyer/src/main.rs` |
| Worker priority | `THREAD_PRIORITY_BELOW_NORMAL` | `destroyer/src/main.rs` |

Walkers pull volumes from a shared `Mutex<Vec<PathBuf>>` and traverse breadth-first with a `VecDeque`. Directory enumeration uses `FindFirstFileExW` with `FindExInfoBasic` and `FindExSearchNameMatch`, filtering entries against the lowercase suffix list. Excluded directory names (case-insensitive, matched on any path component):

```
windows, program files, program files (x86), programdata,
$recycle.bin, system volume information, recovery, perflogs,
documents and settings
```

The walker is serial per volume but parallel across volumes. The encryptor is parallel across files. The channel bound keeps memory flat under load.

### Build-time code generation

Both `build.rs` files do the same two jobs:

1. **`.env` loading.** Read `.env`; if absent, copy `.env.example`; if that is absent, write a template. Parse `KEY=value`, strip quotes and trailing comments, and emit `cargo:rustc-env=KEY=value`. Missing keys fall back to process environment variables, then to compiled defaults.
2. **PEM embedding.** Read `rsa_public.pem` (destroyer) or `rsa_private.pem` (rebuilder), escape it, and generate a Rust source file in `OUT_DIR` exposing a `OnceLock<String>` initialized through `rust_code_obfuscator::obfuscate_string!`. The payload includes it with `include!(concat!(env!("OUT_DIR"), "/rsa_pub.rs"))`.

`cargo:rerun-if-changed` and `cargo:rerun-if-env-changed` directives keep the generated values in sync with configuration changes.

The release profile in `destroyer/Cargo.toml` strips symbols, aborts on panic, uses one codegen unit, enables full LTO, and optimizes for size. Dependencies are optimized at level 3.

---

## Module reference

| Path | Responsibility |
| --- | --- |
| `destroyer/src/main.rs` | Payload orchestration, encryption modes, per-file encryption, key derivation, C2 dispatch, GUI launch. |
| `destroyer/src/Helper/global_var.rs` | Compile-time `NAME`/`EMAIL`/webhook accessors; target extension whitelist; always-full extension list. |
| `destroyer/src/Helper/finder.rs` | Win32 volume enumeration, directory exclusion, parallel streaming walker. |
| `destroyer/src/Helper/files_io.rs` | Lowercase dotted extension extraction; recovery-blob path resolution. |
| `destroyer/src/Helper/rand.rs` | Random hex identifier generation. |
| `destroyer/src/Helper/rsa.rs` | RSA-OAEP-SHA256 public-key wrapping. |
| `destroyer/src/c2/c2_manager.rs` | `Channel` trait, `ChannelError`, `ExfilPayload`, `Counter`, C2 fan-out and teardown. |
| `destroyer/src/c2/discord.rs` | Webhook validation, probe, exfiltration embed, error mapping, URL zeroization. |
| `destroyer/src/c2/fallback.rs` | Local RSA blob writer and `Channel` implementation. |
| `destroyer/src/gui/window.rs` | Fullscreen egui application, theme, stats, rank tiers. |
| `destroyer/src/gui/radio.rs` | Embedded audio playback. |
| `rebuilder/src/main.rs` | Blob unwrap, hardware binding, `.dio` discovery, chunked decryption, cleanup, tests. |
| `rebuilder/src/Helper/finder.rs` | Serial Win32 volume walker for `*.dio`. |
| `rebuilder/src/Helper/files_io.rs` | Recovery-blob path resolution (must match destroyer). |
| `rebuilder/src/Helper/global.rs` | Compile-time `NAME` accessor. |
| `keygen/src/main.rs` | RSA-4096 keypair generation, PEM output, overwrite guard. |

---

## Limitations

These are properties of the current implementation, not bugs to discover later.

1. **Windows-only.** Direct Win32 calls, `std::os::windows`, `#![windows_subsystem = "windows"]`, and a case-insensitive `mod helper` → `Helper/` resolution all assume Windows. The crates do not build on Linux or macOS as written.
2. **Demonstration scope.** No persistence, privilege escalation, UAC bypass, shadow-copy deletion, backup inhibition, service or registry modification, lateral movement, or self-propagation. It runs with the invoking user's rights and skips protected system directories.
3. **Sparse encryption leaks plaintext.** Files above 2 MiB are only partially encrypted. Large files remain largely readable and may be partially recoverable without the key. This is a deliberate speed tradeoff, not strong confidentiality.
4. **Path-bound keys.** Recovery requires the same absolute path (after lowercasing), the same drive letters, and the same directory structure. Moving or renaming `.dio` files, or remounting a volume under a different letter, breaks decryption.
5. **Hardware-bound recovery.** The decryptor recomputes the hardware fingerprint. Changing hardware, running in a different VM, or running on another machine produces wrong keys and garbage output. The private key alone is insufficient.
6. **Single nonce per run.** One 12-byte nonce is reused for every file in a run. Per-file keys differ because the path is in the KDF, but the design relies on that separation. It is not a general-purpose nonce-management scheme.
7. **Re-run orphaning.** The only idempotency check is the existence of the recovery blob. If the blob is deleted and the payload runs again, it generates a new identifier and nonce and overwrites the blob. Previously encrypted `.dio` files are then unrecoverable. `.dio` itself is not in the target whitelist, so already-encrypted files are not re-encrypted.
8. **Local-only recovery material.** The Discord beacon carries the hardware ID and counters, not the recovery secret. Remote recovery requires retrieving the blob from the target and running the decryptor on that machine.
9. **Private key ships in the decryptor.** `rebuilder.exe` embeds the RSA private key. Anyone who obtains the binary and the blob can decrypt on that machine. The key is obfuscated, not protected by a password or TPM.
10. **Fallback channel is not used in the send path.** `send_to_c2()` registers the fallback, but `C2::send()` only iterates `channels`. The blob is written separately before encryption, so the loop still closes; the fallback `Channel` implementation is effectively a second, unused path.
11. **Silent skips.** Files that are locked, permission-denied, zero-length, or under excluded directories are skipped without logging. The GUI count reflects only successful encryptions.
12. **No authentication.** ChaCha20 without a MAC means tampering and corruption are undetectable. Wrong keys and damaged files produce garbage, not errors.
13. **Webhook probe is visible.** Validation posts a separate "Surprise" embed before the real report, so the channel receives two messages per run.
14. **Build fragility.** `keygen` writes to `../rebuilder` and `../destroyer`, so it must be run from `keygen/`. The crates are separate packages with different `rsa` major versions. A missing PEM produces a warning and an empty embedded key rather than a build failure.
15. **Heavy GUI stack.** `eframe`/`wgpu` requires DirectX 12 and a working GPU driver. On machines without one, the GUI fails and logs to stderr, which is invisible under the Windows subsystem.
16. **No anti-analysis.** Beyond release stripping and string obfuscation, there are no anti-debug, anti-VM, sandbox, or timing checks. Debug strings and symbol names remain in the source.
17. **Process linger.** After the GUI closes, the process sleeps 5000 seconds. It does not exit promptly, and it holds the encrypted file handles only transiently.
18. **32-bit allocation assumption.** `Full` mode allocates `file_size as usize`; on a 32-bit build this can overflow. The target is 64-bit Windows.
19. **No key rotation or per-victim keys.** One keypair serves every deployment. Rotating it invalidates all outstanding blobs.
20. **No uninstall or cleanup.** The payload leaves the blob, the GUI binary, and any dropped assets in place. Removal is manual.

---

## Testing safely

Use an isolated Windows VM with a snapshot, a throwaway user profile, and a directory of disposable files. Do not point it at a real profile, a shared drive, or a machine with data you cannot restore. Keep the generated `rsa_private.pem` and the matching `NAME`; without them the test data is gone. Restore the snapshot after each run rather than trying to reverse the encryption by hand.

A minimal loop:

1. Snapshot the VM.
2. Create `C:\lab\` with a handful of `.txt`, `.pdf`, and `.jpg` files.
3. Run `destroyer.exe`.
4. Confirm the `.dio` renames, the blob in `%APPDATA%\Microsoft\Windows\`, and the GUI.
5. Run `rebuilder.exe`.
6. Confirm the originals are restored and the `.dio` files are gone.
7. Revert the snapshot.

---

## License

MIT. See [LICENSE](LICENSE). Copyright (c) 2026 Genechiro.

---

## Disclaimer

This software is a destructive security research artifact. It encrypts and renames files, writes a recovery blob into the user profile, and may transmit machine information to a configured webhook. It is provided for authorized testing, research, and educational use on systems and data you own or have explicit written permission to test.

Running it against systems you do not own or control may violate computer-misuse, privacy, and data-protection laws in your jurisdiction, and may cause irreversible data loss. The authors and contributors accept no liability for damage, data loss, legal consequences, or misuse arising from this software.

There is no warranty of any kind, express or implied, including merchantability, fitness for a particular purpose, or non-infringement. Use at your own risk. You are responsible for securing the generated private key, the recovery blobs, and any data the payload handles.

If you are unsure whether you have authorization, you do not.
