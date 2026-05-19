#!/usr/bin/env bash
# =============================================================
#  ETH Vanity Address Generator (Rust) -- Ubuntu VPS Setup
#  Jalankan sekali di VPS: sudo bash setup-rust.sh
# =============================================================
set -euo pipefail

GREEN='\033[0;32m'; YELLOW='\033[1;33m'; CYAN='\033[0;36m'; RED='\033[0;31m'; NC='\033[0m'
info()  { echo -e "${GREEN}[OK]${NC} $*"; }
step()  { echo -e "${CYAN}[->]${NC} $*"; }
warn()  { echo -e "${YELLOW}[!]${NC}  $*"; }
error() { echo -e "${RED}[!!]${NC} $*"; exit 1; }

echo ""
echo "  +---------------------------------------------------+"
echo "  |   ETH Vanity Generator (Rust) -- VPS Setup        |"
echo "  +---------------------------------------------------+"
echo ""

# ── 1. Root check ─────────────────────────────────────────────────────────────
if [ "$EUID" -ne 0 ]; then
  error "Jalankan dengan root atau sudo: sudo bash setup-rust.sh"
fi

# ── 2. apt update + tools dasar ───────────────────────────────────────────────
step "apt update & upgrade..."
apt-get update -y
apt-get upgrade -y
apt-get install -y curl git build-essential pkg-config libssl-dev ca-certificates
info "Tools dasar terinstall"

# ── 3. Install Rust toolchain via rustup ──────────────────────────────────────
if command -v rustc &>/dev/null; then
  info "Rust sudah terinstall: $(rustc --version)"
else
  step "Menginstall Rust toolchain (rustup)..."
  # Install sebagai current user (bukan root) agar lebih aman
  ACTUAL_USER="${SUDO_USER:-$USER}"
  su - "$ACTUAL_USER" -c 'curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal'
  # Source cargo env untuk sesi ini
  source "/home/${ACTUAL_USER}/.cargo/env" 2>/dev/null || \
    source "${HOME}/.cargo/env" 2>/dev/null || true
  info "Rust $(rustc --version) terinstall"
fi

# Pastikan cargo ada di PATH
export PATH="${HOME}/.cargo/bin:${PATH}"
ACTUAL_USER="${SUDO_USER:-$USER}"
export PATH="/home/${ACTUAL_USER}/.cargo/bin:${PATH}"

if ! command -v cargo &>/dev/null; then
  error "cargo tidak ditemukan. Coba logout & login lagi, lalu jalankan ulang."
fi
info "cargo: $(cargo --version)"

# ── 4. Build release binary ───────────────────────────────────────────────────
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"
info "Build directory: $SCRIPT_DIR"

step "Kompilasi release binary (ini bisa memakan waktu 1-3 menit)..."
cargo build --release
info "Build selesai!"

# ── 5. Pasang binary ke /usr/local/bin ────────────────────────────────────────
cp target/release/eth-vanity /usr/local/bin/eth-vanity
chmod +x /usr/local/bin/eth-vanity
info "Binary dipasang di /usr/local/bin/eth-vanity"

# ── 6. Protect .env jika sudah ada ───────────────────────────────────────────
if [ -f "${SCRIPT_DIR}/../.env" ]; then
  chmod 600 "${SCRIPT_DIR}/../.env"
  info ".env permissions di-set ke 600"
fi

echo ""
echo "  +---------------------------------------------------+"
echo "  |  Setup Rust selesai!                              |"
echo "  +---------------------------------------------------+"
echo ""
echo -e "${CYAN}  Contoh penggunaan:${NC}"
echo ""
echo "    eth-vanity -p dead -t \$(nproc)"
echo "    eth-vanity -s cafe -t 8"
echo "    eth-vanity -m 1337 -t \$(nproc)"
echo "    eth-vanity -p 0000 -s 0000 -t \$(nproc)"
echo "    eth-vanity -p dead -m beef -s cafe -t \$(nproc)"
echo "    eth-vanity --help"
echo ""
warn "KEAMANAN: File .env akan otomatis di-chmod 600 setelah address ditemukan."
warn "KEAMANAN: Jangan share private key dan jangan commit .env ke git!"
echo ""

# Performance tip
CORES=$(nproc)
echo -e "  CPU cores terdeteksi: ${GREEN}${CORES}${NC}"
echo -e "  Gunakan ${GREEN}-t ${CORES}${NC} untuk maksimalkan kecepatan"
echo ""
