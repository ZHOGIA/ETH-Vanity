# ETH Vanity Address Generator — Cara Pakai

Generator ini mencari Ethereum address yang "cantik" sesuai pola yang kamu tentukan.  
Tersedia dua versi: **Node.js** (mudah setup) dan **Rust** (10–50x lebih cepat).

---

## Daftar Isi

1. [Instalasi di Ubuntu VPS](#1-instalasi-di-ubuntu-vps)
2. [Penggunaan Node.js](#2-penggunaan-nodejs)
3. [Penggunaan Rust (lebih cepat)](#3-penggunaan-rust-lebih-cepat)
4. [Daftar Flags](#4-daftar-flags)
5. [Contoh Perintah](#5-contoh-perintah)
6. [Cara Baca Hasil (.env)](#6-cara-baca-hasil-env)
7. [Tips Kecepatan](#7-tips-kecepatan)
8. [Perbandingan Performa](#8-perbandingan-performa)
9. [Keamanan](#9-keamanan)

---

## 1. Instalasi di Ubuntu VPS

### Node.js (fresh install VPS)

```bash
# Upload file ke VPS terlebih dahulu, lalu:
sudo bash setup.sh
```

Script akan otomatis:
- Update apt & install Node.js 20 LTS
- Install semua npm dependencies
- Set permission `.env` ke 600 jika sudah ada

### Rust (performa lebih tinggi)

```bash
# Masuk ke folder rust-vanity, lalu:
sudo bash rust-vanity/setup-rust.sh
```

Script akan otomatis:
- Install Rust toolchain via rustup
- Kompilasi binary release (1–3 menit)
- Pasang binary ke `/usr/local/bin/eth-vanity`

---

## 2. Penggunaan Node.js

```bash
node index.js [flags]
```

### Contoh minimal

```bash
# Cari address yang dimulai dengan "dead"
node index.js -p dead

# Cari address yang diakhiri dengan "cafe"
node index.js -s cafe

# Cari address yang mengandung "1337" di mana saja
node index.js -m 1337
```

---

## 3. Penggunaan Rust (lebih cepat)

Setelah `setup-rust.sh` selesai, binary bisa langsung dipakai dari mana saja:

```bash
eth-vanity [flags]
```

Atau jika belum di-install ke `/usr/local/bin`:

```bash
./rust-vanity/target/release/eth-vanity [flags]
```

> Semua flag **sama persis** dengan versi Node.js.

---

## 4. Daftar Flags

| Flag | Singkat | Keterangan | Contoh |
|------|---------|------------|--------|
| `--prefix` | `-p` | Pola di **awal** address (setelah `0x`) | `-p dead` |
| `--suffix` | `-s` | Pola di **akhir** address | `-s cafe` |
| `--contains` | `-m` | Pola di **mana saja** dalam address | `-m 1337` |
| `--threads` | `-t` | Jumlah thread paralel | `-t 8` |
| `--case-sensitive` | `-c` | Cocokkan huruf besar/kecil (EIP-55) | `-c` |
| `--output` | `-o` | Path file output (default: `.env`) | `-o wallet.env` |
| `--no-mnemonic` | — | Tanpa seed phrase (Node.js saja) | `--no-mnemonic` |
| `--help` | `-h` | Tampilkan bantuan | `--help` |

> **Catatan:** Pattern hanya boleh berisi karakter hex: `0-9` dan `a-f`.  
> Prefix `0x` akan otomatis di-strip jika ditulis.

---

## 5. Contoh Perintah

### Pola tunggal

```bash
# Address dimulai dengan "0000" (4 nol)
node index.js -p 0000 -t $(nproc)

# Address diakhiri dengan "cafe"
node index.js -s cafe -t $(nproc)

# Address mengandung "dead" di mana saja
node index.js -m dead -t $(nproc)
```

### Kombinasi prefix + suffix

```bash
# Address dimulai "dead" DAN diakhiri "cafe"
node index.js -p dead -s cafe -t $(nproc)
```

### Kombinasi prefix + contains + suffix

```bash
# Address dimulai "0000", mengandung "666", diakhiri "0000"
node index.js -p 0000 -m 666 -s 0000 -t $(nproc)
```

### Case-sensitive (EIP-55 checksum)

```bash
# Address dengan huruf besar/kecil sesuai EIP-55
node index.js -p DeAd -c -t $(nproc)
```

### Output ke file custom

```bash
node index.js -p dead -t 8 -o /root/wallet-utama.env
```

### Tanpa mnemonic (Node.js)

```bash
node index.js -p dead -t 8 --no-mnemonic
```

### Menggunakan semua CPU

```bash
# $(nproc) otomatis mendeteksi jumlah CPU
node index.js -p dead -t $(nproc)
eth-vanity -p dead -t $(nproc)
```

---

## 6. Cara Baca Hasil (.env)

Setelah address ditemukan, hasil disimpan otomatis ke file `.env`:

```env
# ============================================================
#  ETH Vanity Address - Generated 2026-05-19T10:30:00Z
# ============================================================
#  prefix="dead"  contains=""  suffix="cafe"
#  Attempts 1,234,567  |  Speed ~2,500,000/s  |  Time 0.49s
# ============================================================
#  WARNING: Keep this file private. NEVER commit to git.
# ============================================================

ETH_ADDRESS=0xDeAd...cafe
ETH_PRIVATE_KEY=0xabc123...
ETH_MNEMONIC=word1 word2 word3 ... word12

ETH_PATTERN_PREFIX=dead
ETH_PATTERN_SUFFIX=cafe
ETH_GENERATED_AT=2026-05-19T10:30:00Z
ETH_TOTAL_ATTEMPTS=1234567
```

### Membaca nilai dari .env di aplikasi

**Node.js:**
```js
require('dotenv').config();
console.log(process.env.ETH_ADDRESS);
```

**Python:**
```python
from dotenv import load_dotenv
import os
load_dotenv()
print(os.getenv('ETH_ADDRESS'))
```

**Bash:**
```bash
source .env
echo $ETH_ADDRESS
```

---

## 7. Tips Kecepatan

### Gunakan maksimal threads

```bash
# Deteksi otomatis jumlah CPU
node index.js -p dead -t $(nproc)
```

### Pilih pola yang lebih pendek

Semakin panjang pattern, semakin lama waktu pencarian:

| Panjang | Rata-rata percobaan | Estimasi waktu (Rust, 8 thread) |
|---------|--------------------|---------------------------------|
| 4 char  | ~65,536            | < 1 detik |
| 6 char  | ~16,777,216        | ~1–3 detik |
| 8 char  | ~4,294,967,296     | ~5–30 menit |
| 10 char | ~1,099,511,627,776 | ~10–50 jam |

### Gunakan versi Rust untuk pattern panjang

Untuk pattern 8 karakter ke atas, sangat disarankan pakai versi Rust.

---

## 8. Perbandingan Performa

| Versi | Kecepatan (8 thread) | Kecepatan (70 thread) |
|-------|---------------------|----------------------|
| Node.js | ~4M addr/s | ~35M addr/s |
| **Rust** | **~40M addr/s** | **~200–500M addr/s** |
| GPU (profanity2)\* | ~500M addr/s | ~1B addr/s |

\* profanity2 adalah tool terpisah, open-source, khusus GPU OpenCL.  
Link: https://github.com/johguse/profanity2

---

## 9. Keamanan

- **JANGAN** share `private key` atau `mnemonic` dengan siapa pun.
- **JANGAN** commit file `.env` ke git — sudah ada di `.gitignore`.
- File `.env` otomatis di-set permission `600` (hanya owner yang bisa baca/tulis).
- Gunakan address ini hanya di wallet yang kamu kontrol penuh.
- Untuk keamanan ekstra, jalankan generator di VPS offline atau mesin terisolasi.

```bash
# Cek permission file .env
ls -la .env
# Harusnya: -rw------- (600)

# Set manual jika perlu
chmod 600 .env
```

---

> Generator ini bersifat **deterministik** dan **offline** — tidak ada koneksi internet saat generating.  
> Private key dihasilkan secara lokal menggunakan CSPRNG (ChaCha20) yang aman secara kriptografis.
