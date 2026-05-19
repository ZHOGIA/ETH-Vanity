# ETH Vanity Address Generator

Generator **Ethereum vanity address** multi-threaded yang mencari address cantik sesuai pola yang kamu tentukan — prefix, suffix, maupun karakter di tengah address.

Tersedia dua versi:
- **Node.js** — mudah setup, cocok untuk VPS biasa
- **Rust** — 10–50× lebih cepat, direkomendasikan untuk pattern panjang

---

## Fitur

- Pencarian berdasarkan **prefix**, **suffix**, dan/atau **contains** (tengah)
- **Multi-threaded** — manfaatkan semua CPU core
- **Case-sensitive** matching (EIP-55 checksum address)
- Hasil otomatis disimpan ke `.env` dengan permission `600`
- ASCII output — kompatibel dengan semua terminal VPS
- Private key + mnemonic seed phrase (bisa dinonaktifkan)

---

## Struktur Proyek

```
ETH Vanity/
├── index.js          # Entry point Node.js
├── worker.js         # Worker thread Node.js
├── package.json
├── setup.sh          # One-command setup Ubuntu VPS (Node.js)
├── .env.example      # Contoh format output
├── .gitignore
├── cara-pakai.md     # Panduan lengkap bahasa Indonesia
└── rust-vanity/      # Versi Rust (lebih cepat)
    ├── Cargo.toml
    ├── src/
    │   └── main.rs
    └── setup-rust.sh # One-command setup Ubuntu VPS (Rust)
```

---

## Quick Start

### Ubuntu VPS — Node.js

```bash
sudo bash setup.sh
node index.js -p dead -t $(nproc)
```

### Ubuntu VPS — Rust

```bash
sudo bash rust-vanity/setup-rust.sh
eth-vanity -p dead -t $(nproc)
```

---

## Flags

| Flag | Singkat | Default | Keterangan |
|------|---------|---------|------------|
| `--prefix` | `-p` | — | Pola di **awal** address (setelah `0x`) |
| `--suffix` | `-s` | — | Pola di **akhir** address |
| `--contains` | `-m` | — | Pola di **mana saja** dalam address |
| `--threads` | `-t` | jumlah CPU | Jumlah thread paralel |
| `--case-sensitive` | `-c` | `false` | Cocokkan EIP-55 checksum |
| `--output` | `-o` | `.env` | Path file output |
| `--no-mnemonic` | — | `false` | Tanpa seed phrase (Node.js) |

> Pattern hanya boleh berisi karakter hex: `0-9` dan `a-f`. Prefix `0x` otomatis di-strip.

---

## Contoh Penggunaan

```bash
# Prefix
node index.js -p dead -t $(nproc)

# Suffix
node index.js -s cafe -t $(nproc)

# Contains (muncul di mana saja)
node index.js -m 1337 -t $(nproc)

# Kombinasi prefix + contains + suffix
node index.js -p 0000 -m 666 -s 0000 -t $(nproc)

# Case-sensitive (EIP-55)
node index.js -p DeAd -c -t $(nproc)

# Output ke file custom
node index.js -p dead -t 8 -o /root/wallet.env

# Rust — sama persis
eth-vanity -p 0000 -m 666 -s 0000 -t $(nproc)
```

---

## Format Output (.env)

```env
ETH_ADDRESS=0xDeAdBeEf...
ETH_PRIVATE_KEY=0xabc123...
ETH_MNEMONIC=word1 word2 word3 ... word12

ETH_PATTERN_PREFIX=dead
ETH_PATTERN_SUFFIX=cafe
ETH_GENERATED_AT=2026-05-19T10:30:00Z
ETH_TOTAL_ATTEMPTS=1234567
```

File `.env` otomatis di-set ke permission `600` (hanya owner yang bisa baca).

---

## Perbandingan Performa

| Versi | ~8 thread | ~70 thread |
|-------|-----------|------------|
| Node.js | ~4M addr/s | ~35M addr/s |
| **Rust** | **~40M addr/s** | **~200–500M addr/s** |

Estimasi waktu berdasarkan panjang pattern (Rust, 8 thread):

| Pattern | Rata-rata percobaan | Estimasi |
|---------|---------------------|----------|
| 4 char | ~65K | < 1 detik |
| 6 char | ~16M | ~1–3 detik |
| 8 char | ~4B | ~5–30 menit |
| 10 char | ~1T | ~10–50 jam |

---

## Keamanan

- **JANGAN** share private key atau mnemonic dengan siapa pun
- **JANGAN** commit `.env` ke git — sudah ada di `.gitignore`
- Generator berjalan **sepenuhnya offline** — tidak ada koneksi internet
- Key dihasilkan dengan CSPRNG (ChaCha20) yang aman secara kriptografis

---

## Dependencies

### Node.js
- [ethers](https://docs.ethers.org/) v6 — key & address generation
- [commander](https://github.com/tj/commander.js) v11 — CLI flags
- [chalk](https://github.com/chalk/chalk) v4 — terminal colors

### Rust
- [k256](https://docs.rs/k256) — secp256k1 (pure Rust)
- [sha3](https://docs.rs/sha3) — Keccak-256
- [rand](https://docs.rs/rand) + [rand_chacha](https://docs.rs/rand_chacha) — CSPRNG
- [clap](https://docs.rs/clap) v4 — CLI flags

---

## Lisensi

MIT — gunakan dengan bijak dan bertanggung jawab.
