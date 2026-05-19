#!/usr/bin/env bash
# =============================================================
#  ETH Vanity Address Generator — Ubuntu VPS Setup Script
#  Cocok untuk Ubuntu kosong / fresh install
#  Usage:  bash setup.sh
# =============================================================
set -euo pipefail

GREEN='\033[0;32m'; YELLOW='\033[1;33m'; CYAN='\033[0;36m'; RED='\033[0;31m'; NC='\033[0m'

info()  { echo -e "${GREEN}[✔]${NC} $*"; }
step()  { echo -e "${CYAN}[→]${NC} $*"; }
warn()  { echo -e "${YELLOW}[!]${NC} $*"; }
error() { echo -e "${RED}[✗]${NC} $*"; exit 1; }

# Harus dijalankan sebagai root atau dengan sudo
if [ "$EUID" -ne 0 ]; then
  error "Jalankan script ini dengan root atau sudo: sudo bash setup.sh"
fi

echo ""
echo "  ╔══════════════════════════════════════════════════╗"
echo "  ║     ETH Vanity Generator — VPS Setup             ║"
echo "  ║     Ubuntu Fresh Install                         ║"
echo "  ╚══════════════════════════════════════════════════╝"
echo ""

# ── 1. Update package list ────────────────────────────────────────────────────
step "Mengupdate package list (apt update)..."
apt-get update -y
info "Package list updated"

# ── 2. Upgrade packages yang sudah ada ───────────────────────────────────────
step "Mengupgrade packages (apt upgrade)..."
apt-get upgrade -y
info "Packages upgraded"

# ── 3. Install tools dasar yang dibutuhkan ────────────────────────────────────
step "Menginstall tools dasar (curl, git, build-essential, ca-certificates)..."
apt-get install -y \
  curl \
  git \
  build-essential \
  ca-certificates \
  gnupg \
  unzip
info "Tools dasar terinstall"

# ── 4. Install Node.js 20 LTS via NodeSource ──────────────────────────────────
if command -v node &>/dev/null; then
  info "Node.js sudah terinstall: $(node -v)"
else
  step "Menginstall Node.js 20 LTS via NodeSource..."
  curl -fsSL https://deb.nodesource.com/setup_20.x | bash -
  apt-get install -y nodejs
  info "Node.js $(node -v) terinstall"
fi

# ── 5. Verifikasi npm ─────────────────────────────────────────────────────────
info "npm version: $(npm -v)"

# ── 6. Pindah ke direktori script ─────────────────────────────────────────────
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"
info "Working directory: $SCRIPT_DIR"

# ── 7. Install project dependencies ──────────────────────────────────────────
step "Menginstall npm dependencies..."
npm install --omit=dev
info "Dependencies terinstall"

# ── 8. Set permission executable ─────────────────────────────────────────────
chmod +x index.js
info "index.js sudah di-chmod +x"

# ── 9. Protect .env jika sudah ada ───────────────────────────────────────────
if [ -f ".env" ]; then
  chmod 600 .env
  info ".env permissions di-set ke 600"
fi

# ── Selesai ───────────────────────────────────────────────────────────────────
echo ""
echo "  ╔══════════════════════════════════════════════════╗"
echo "  ║  Setup selesai! Siap generate vanity address.   ║"
echo "  ╚══════════════════════════════════════════════════╝"
echo ""
echo -e "${CYAN}  Contoh penggunaan:${NC}"
echo ""
echo "    node index.js --prefix dead --threads \$(nproc)"
echo "    node index.js --suffix cafe --threads 8"
echo "    node index.js --prefix 1234 --suffix 5678 --threads 16"
echo "    node index.js --prefix aaa --no-mnemonic --threads \$(nproc)"
echo "    node index.js --help"
echo ""
warn "KEAMANAN: File .env akan otomatis di-chmod 600 setelah address ditemukan."
warn "KEAMANAN: Jangan share private key dan jangan commit .env ke git!"
echo ""
