#!/usr/bin/env bash
# =============================================================================
# build/web.sh - Production build for the web client (Ember + WASM)
# =============================================================================
# Builds the QR code WASM module and frontend (Vite build).
# Output: editor/web/dist/
#
# Usage:
#   ./build/web.sh
#
# Requirements:
#   - Node.js >= 26
#   - wasm-pack (cargo install wasm-pack)
#   - Rust toolchain with target wasm32-unknown-unknown
# =============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
WEB_DIR="${PROJECT_ROOT}/editor/web"

cd "${WEB_DIR}"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

info()  { echo -e "${GREEN}[web]${NC} $*"; }
warn()  { echo -e "${YELLOW}[web]${NC} $*"; }
error() { echo -e "${RED}[web]${NC} $*"; }

# ---------------------------------------------------------------------------
# Dependency checks
# ---------------------------------------------------------------------------
if ! command -v node &>/dev/null; then
    error "node is not installed (>= 26 required)"
    exit 1
fi

if ! command -v wasm-pack &>/dev/null; then
    error "wasm-pack is not installed"
    error "Install: cargo install wasm-pack"
    exit 1
fi

if ! rustup target list --installed 2>/dev/null | grep -q wasm32-unknown-unknown; then
    warn "Adding target wasm32-unknown-unknown..."
    rustup target add wasm32-unknown-unknown
fi

# ---------------------------------------------------------------------------
# Install npm dependencies
# ---------------------------------------------------------------------------
info "Installing npm dependencies..."
npm ci

# ---------------------------------------------------------------------------
# Build WASM modules (release)
# ---------------------------------------------------------------------------
info "Building wasm-qrcode (release)..."
npm run build:qrco:wasm

# ---------------------------------------------------------------------------
# Build frontend (Vite production build)
# ---------------------------------------------------------------------------
info "Vite production build..."
npx vite build

# ---------------------------------------------------------------------------
# Result
# ---------------------------------------------------------------------------
if [ ! -d "${WEB_DIR}/dist" ]; then
    error "dist/ was not created - build failed"
    exit 1
fi

DIST_SIZE=$(du -sh "${WEB_DIR}/dist" | cut -f1)
info "✓ Web production build ready: editor/web/dist/ (${DIST_SIZE})"
