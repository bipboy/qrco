#!/usr/bin/env bash
# =============================================================================
# build/run.sh - Entry point for the build pipeline
# =============================================================================
# Interactive menu with all build options.
#
# Usage:
#   ./build/run.sh           - interactive menu
#   ./build/run.sh <number>  - run an option directly
# =============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
BOLD='\033[1m'
DIM='\033[2m'
NC='\033[0m'

info()  { echo -e "${GREEN}▶${NC} $*"; }
error() { echo -e "${RED}✗${NC} $*"; }

# ---------------------------------------------------------------------------
# Menu
# ---------------------------------------------------------------------------
show_menu() {
    echo ""
    echo -e "${BOLD}╔══════════════════════════════════════════════════╗${NC}"
    echo -e "${BOLD}║          QRCO Build Pipeline                    ║${NC}"
    echo -e "${BOLD}╚══════════════════════════════════════════════════╝${NC}"
    echo ""
    echo -e "  ${CYAN}1${NC})  Tests - entire workspace"
    echo -e "  ${CYAN}2${NC})  Web build (WASM + Vite production)"
    echo ""
    echo -e "  ${CYAN}3${NC})  Full pipeline: tests + web"
    echo -e "  ${CYAN}4${NC})  Full pipeline without tests"
    echo ""
    echo -e "  ${DIM}0${NC})  Exit"
    echo ""
}

run_choice() {
    local choice="$1"

    case "${choice}" in
        1)
            info "Running tests (workspace)..."
            echo ""
            "${SCRIPT_DIR}/test.sh"
            ;;
        2)
            info "Building web (production)..."
            echo ""
            "${SCRIPT_DIR}/web.sh"
            ;;
        3)
            info "Full pipeline: tests + web"
            echo ""
            "${SCRIPT_DIR}/all.sh"
            ;;
        4)
            info "Full pipeline without tests"
            echo ""
            "${SCRIPT_DIR}/all.sh" --skip-tests
            ;;
        0)
            echo "Exit."
            exit 0
            ;;
        *)
            error "Unknown choice: ${choice}"
            return 1
            ;;
    esac
}

# ---------------------------------------------------------------------------
# Entry point
# ---------------------------------------------------------------------------

# If an argument is provided, run it directly
if [ $# -gt 0 ]; then
    run_choice "$1"
    exit $?
fi

# Interactive mode
show_menu
read -rp "Choice [0-4]: " CHOICE
echo ""
run_choice "${CHOICE}"
