# 🔐 vault-keys-cli

> A dead-simple, encrypted secret manager for the command line — built in Rust.

---

## Why?

Password managers are bloated. `.env` files are plaintext. This is a minimal CLI vault that keeps your secrets encrypted on disk, protected by a master password, and accessible from anywhere in your terminal.

No cloud. No accounts. No bullshit.

---

## Features

- **AES-256-GCM** encryption — authenticated, tamper-proof
- **PBKDF2** key derivation (600k iterations) — slow for attackers, instant for you
- Per-secret encryption with unique salt and nonce
- Double-layer: vault file + individual secrets are both encrypted
- Tag-based organization
- Change master password without losing any data
- Zero external services — everything stays on your machine

---

## Installation

```bash
git clone https://github.com/seu-usuario/vault-keys-cli
cd vault-keys-cli
cargo build --release
```

Optionally add to your PATH:

```bash
cp target/release/vault ~/.local/bin/vault
```

---

## Usage

### Add a secret

```bash
vault add github --content "mypassword123" --tags "work,git"
```

Or interactively (content won't appear in shell history):

```bash
vault add github --tags "work,git"
# Enter secret content: (prompt)
```

### Get a secret

```bash
vault get github
```

### List all secrets

```bash
vault list
```

Filter by tag:

```bash
vault list --tag work
```

### Remove a secret

```bash
vault remove github
```

### Change master password

```bash
vault set-password
```

All secrets are automatically re-encrypted with the new password.

---

## Security

| Layer          | Algorithm          | Details                           |
| -------------- | ------------------ | --------------------------------- |
| Key derivation | PBKDF2-HMAC-SHA256 | 600,000 iterations per OWASP 2024 |
| Encryption     | AES-256-GCM        | Authenticated encryption          |
| Salt           | Random 16 bytes    | Unique per secret                 |
| Nonce          | Random 12 bytes    | Unique per encryption operation   |
| Storage        | JSON (encrypted)   | `~/.vault/vault.json`             |

The vault file is encrypted as a whole, and each secret's content is individually encrypted. Even if someone extracts the JSON, they cannot read any secret without the master password.

---

## Vault location

```
~/.vault/vault.json
```

---

## Dependencies

```toml
aes-gcm      # AES-256-GCM encryption
pbkdf2       # Key derivation
rand_core    # Cryptographically secure RNG
base64       # Encoding
serde_json   # Serialization
clap         # CLI
rpassword    # Silent password input
```

---

## Caveats

- This is a personal project — use it at your own risk
- No backup mechanism yet — if you lose `~/.vault/vault.json`, your secrets are gone
- No brute-force protection beyond PBKDF2 cost
- Master password is never stored — if you forget it, there's no recovery

---

## License

MIT
