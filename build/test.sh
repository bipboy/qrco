#!/usr/bin/env bash
# =============================================================================
# build/test.sh - Run tests for the entire workspace
# =============================================================================
# Runs cargo test for every workspace crate.
# Exits with code 1 on failure and stops the build.
#
# Usage:
#   ./build/test.sh              - all tests
# =============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

cd "${PROJECT_ROOT}"

# Output colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

info()  { echo -e "${GREEN}[test]${NC} $*"; }
warn()  { echo -e "${YELLOW}[test]${NC} $*"; }
error() { echo -e "${RED}[test]${NC} $*"; }

# ---------------------------------------------------------------------------
# Argument parsing
# ---------------------------------------------------------------------------
for arg in "$@"; do
    case "${arg}" in
        --help|-h)
            echo "Usage: ./build/test.sh"
            exit 0
            ;;
        *)
            error "Unknown argument: ${arg}"
            exit 1
            ;;
    esac
done

# ---------------------------------------------------------------------------
# Run tests
# ---------------------------------------------------------------------------
info "Running tests for the entire workspace..."
echo ""
cargo test --workspace --locked

echo ""
info "✓ All tests passed"
